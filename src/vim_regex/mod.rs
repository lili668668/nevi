//! Vim's search patterns (`:help pattern`), run by `fancy-regex`.
//!
//! [`Pattern::compile`] reads the pattern, and a [`Matcher`] looks for it in
//! any [`SearchText`]. Positions are lines and byte columns.

mod composing;
mod matcher;
mod parser;
#[cfg(test)]
mod tests;
mod translate;

pub use matcher::{Found, Matcher};

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;

/// The text a pattern is searched in.
pub trait SearchText {
    fn line_count(&self) -> usize;
    /// Line `index` without its line break.
    fn line(&self, index: usize) -> Cow<'_, str>;
}

impl<T: AsRef<str>, const N: usize> SearchText for [T; N] {
    fn line_count(&self) -> usize {
        N
    }

    fn line(&self, index: usize) -> Cow<'_, str> {
        Cow::Borrowed(self[index].as_ref())
    }
}

/// Some lines of a text, so that a pattern across lines need not be searched
/// for in all of it.
pub struct Window<'a> {
    pub text: &'a dyn SearchText,
    pub first: usize,
    pub len: usize,
}

impl SearchText for Window<'_> {
    fn line_count(&self) -> usize {
        self.len
            .min(self.text.line_count().saturating_sub(self.first))
    }

    fn line(&self, index: usize) -> Cow<'_, str> {
        self.text.line(self.first + index)
    }
}

/// What the position atoms of a pattern refer to. Columns count characters.
#[derive(Debug, Clone, Default)]
pub struct MatchContext {
    pub cursor: (usize, usize),
    /// The text of the line the cursor is on, for `\%.c`.
    pub cursor_line: String,
    /// The Visual area of `\%V`.
    pub visual: Option<VisualArea>,
    pub marks: HashMap<char, (usize, usize)>,
    pub tab_width: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct VisualArea {
    pub first_line: usize,
    pub last_line: usize,
    pub kind: VisualKind,
}

#[derive(Debug, Clone, Copy)]
pub enum VisualKind {
    Lines,
    /// The character column on the first line and the one on the last line.
    Chars {
        start: usize,
        end: usize,
    },
    /// The screen columns of the block.
    Block {
        left: usize,
        right: usize,
    },
}

/// Why a pattern cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternError {
    message: String,
}

impl PatternError {
    pub fn new(message: impl Into<String>) -> Self {
        PatternError {
            message: message.into(),
        }
    }

    fn unsupported(what: &str) -> Self {
        Self::new(format!("Not supported in a search pattern: {what}"))
    }

    fn timed_out(pattern: &str) -> Self {
        Self::new(format!("Pattern took too long to match: {pattern}"))
    }
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PatternError {}

/// How a pattern treats case.
#[derive(Debug, Clone, Copy, Default)]
pub struct Case {
    /// `ignorecase`.
    pub ignore: bool,
    /// `smartcase`, for a pattern that was typed.
    pub smart: bool,
}

/// A pattern ready to be searched for.
#[derive(Debug)]
pub struct Pattern {
    source: String,
    engine: Engine,
}

#[derive(Debug)]
enum Engine {
    /// Text without atoms but `\<` and `\>`, the common case and the one that
    /// has to stay fast. `folded` matches it when case is ignored.
    Literal {
        text: String,
        word_start: bool,
        word_end: bool,
        folded: Option<fancy_regex::Regex>,
    },
    Regex {
        tree: parser::Alternatives,
        multiline: bool,
        positional: bool,
        ignore_case: bool,
        ignore_composing: bool,
        compiled: RefCell<HashMap<(bool, String), std::rc::Rc<matcher::Compiled>>>,
    },
}

impl Pattern {
    /// Read `source` as a Vim pattern. `last_substitute` is what `~` in it
    /// stands for.
    pub fn compile(
        source: &str,
        case: Case,
        last_substitute: Option<&str>,
    ) -> Result<Self, PatternError> {
        let parsed = parser::parse(source, last_substitute)?;
        let ignore_case = parsed
            .forced_case
            .unwrap_or_else(|| case.ignore && !(case.smart && has_uppercase(source)));
        let plain = plain_text(&parsed.tree)
            .filter(|(text, ..)| !parsed.ignore_composing && !text.chars().any(composing::is_mark));
        let engine = match plain {
            Some((text, word_start, word_end)) => {
                Engine::literal(text, word_start, word_end, ignore_case)?
            }
            None => {
                let multiline = translate::spans_lines(&parsed.tree);
                let positional = translate::is_positional(&parsed.tree);
                Engine::Regex {
                    tree: parsed.tree,
                    multiline,
                    positional,
                    ignore_case,
                    ignore_composing: parsed.ignore_composing,
                    compiled: RefCell::new(HashMap::new()),
                }
            }
        };
        let pattern = Pattern {
            source: source.to_string(),
            engine,
        };
        pattern.check()?;
        Ok(pattern)
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    /// How many line breaks a match and what it looks around at can cover,
    /// when the pattern sets a bound and means the same in a part of a text.
    pub fn max_line_breaks(&self) -> Option<usize> {
        match &self.engine {
            Engine::Regex {
                tree,
                multiline: true,
                ..
            } => translate::max_line_breaks(tree),
            _ => Some(0),
        }
    }

    /// Whether a match can hold a line break.
    pub fn spans_lines(&self) -> bool {
        matches!(
            self.engine,
            Engine::Regex {
                multiline: true,
                ..
            }
        )
    }
}

impl Engine {
    fn literal(
        text: String,
        word_start: bool,
        word_end: bool,
        ignore_case: bool,
    ) -> Result<Self, PatternError> {
        let cased = |ch: char| ch.to_lowercase().ne([ch]) || ch.to_uppercase().ne([ch]);
        let folded = if ignore_case && text.chars().any(cased) {
            let mut source = String::from("(?i)");
            text.chars()
                .for_each(|ch| translate::push_literal(&mut source, ch));
            Some(
                fancy_regex::Regex::new(&source)
                    .map_err(|_| PatternError::new("Pattern is too long"))?,
            )
        } else {
            None
        };
        Ok(Engine::Literal {
            text,
            word_start,
            word_end,
            folded,
        })
    }
}

/// The text of a pattern that is only characters, perhaps between `\<` and
/// `\>`.
fn plain_text(tree: &parser::Alternatives) -> Option<(String, bool, bool)> {
    use parser::Node;
    let [branch] = tree.0.as_slice() else {
        return None;
    };
    let [nodes] = branch.as_slice() else {
        return None;
    };
    let mut nodes = nodes.as_slice();
    let word_start = matches!(nodes.first(), Some(Node::WordStart));
    nodes = &nodes[usize::from(word_start)..];
    let word_end = matches!(nodes.last(), Some(Node::WordEnd));
    nodes = &nodes[..nodes.len() - usize::from(word_end)];
    let text: Option<String> = nodes
        .iter()
        .map(|node| match node {
            Node::Literal(ch) => Some(*ch),
            _ => None,
        })
        .collect();
    text.filter(|text| !text.is_empty())
        .map(|text| (text, word_start, word_end))
}

/// Whether the pattern has an uppercase letter that counts for `smartcase`.
/// The letter of an atom such as `\S` does not (Vim's `pat_has_uppercase`).
pub fn has_uppercase(pattern: &str) -> bool {
    let chars: Vec<char> = pattern.chars().collect();
    let mut very = false;
    let mut at = 0;
    while at < chars.len() {
        if chars[at] == '\\' {
            match chars.get(at + 1) {
                Some('v') => very = true,
                Some('V') => very = false,
                _ => {}
            }
            at += 1;
        }
        at += 1;
    }
    let mut at = 0;
    while at < chars.len() {
        let ch = chars[at];
        let left = chars.len() - at;
        if !ch.is_ascii() {
            if ch.is_uppercase() {
                return true;
            }
            at += 1;
        } else if ch == '\\' && !very {
            at += match chars.get(at + 1) {
                Some('_' | '%') if left > 2 => 3,
                Some(_) => 2,
                None => 1,
            };
        } else if (ch == '%' || ch == '_') && very {
            at += 2;
        } else if ch.is_ascii_uppercase() {
            return true;
        } else {
            at += 1;
        }
    }
    false
}

/// Split a typed command at the first `delimiter` that ends the pattern, as
/// Vim's `skip_regexp` does: one inside `[...]` or after a backslash is part
/// of the pattern. Returns the pattern and what follows the delimiter. In a
/// `?` search `\?` stands for `?`.
pub fn split_at_delimiter(typed: &str, delimiter: char) -> (String, Option<&str>) {
    let chars: Vec<(usize, char)> = typed.char_indices().collect();
    let plain: Vec<char> = chars.iter().map(|&(_, ch)| ch).collect();
    let mut pattern = String::new();
    let (mut at, mut very_no) = (0, false);
    while at < chars.len() {
        let (byte, ch) = chars[at];
        if ch == delimiter {
            return (pattern, Some(&typed[byte + ch.len_utf8()..]));
        }
        let next = plain.get(at + 1).copied();
        let opening = if ch == '[' && !very_no {
            Some(at + 1)
        } else if ch == '\\' && next == Some('[') && very_no {
            Some(at + 2)
        } else {
            None
        };
        if let Some(inside) = opening {
            let end = parser::skip_collection(&plain, inside);
            let stop = (end + 1).min(plain.len());
            pattern.extend(&plain[at..stop]);
            at = stop;
            continue;
        }
        match next {
            Some(next) if ch == '\\' => {
                if !(delimiter == '?' && next == '?') {
                    pattern.push('\\');
                }
                pattern.push(next);
                match next {
                    'v' => very_no = false,
                    'V' => very_no = true,
                    _ => {}
                }
                at += 2;
            }
            _ => {
                pattern.push(ch);
                at += 1;
            }
        }
    }
    (pattern, None)
}
