//! The leaders of 'comments' (:h format-comments): finding one at the start of
//! a line, telling whether two lines continue each other, and building the
//! start of a line broken off a comment.

use super::is_blank;
use crate::indent::{indent_of_width, indent_width};
use crate::screen_column::char_width;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Every,
    /// `f`: only the first line has it.
    FirstOnly,
    Start,
    Middle,
    End,
}

#[derive(Debug, Clone, Copy)]
struct Part {
    role: Role,
    /// `n`: another nesting part may follow.
    nests: bool,
    /// `b`: white space or the line's end must follow.
    needs_blank: bool,
    /// The digits of a start part, added to the middle line's indent.
    offset: usize,
    text: &'static str,
}

impl Part {
    const fn new(role: Role, text: &'static str) -> Self {
        Self {
            role,
            nests: false,
            needs_blank: false,
            offset: 0,
            text,
        }
    }

    const fn blank(self) -> Self {
        Self {
            needs_blank: true,
            ..self
        }
    }
}

/// Neovim's default 'comments'.
const DEFAULT_PARTS: [Part; 10] = [
    Part {
        offset: 1,
        ..Part::new(Role::Start, "/*")
    },
    Part::new(Role::Middle, "*").blank(),
    Part::new(Role::End, "*/"),
    Part::new(Role::Every, "//"),
    Part::new(Role::Every, "#").blank(),
    Part::new(Role::Every, "%"),
    Part::new(Role::Every, "XCOMM"),
    Part {
        nests: true,
        ..Part::new(Role::Every, ">")
    },
    Part::new(Role::FirstOnly, "-").blank(),
    Part::new(Role::FirstOnly, "•").blank(),
];

/// The leader at the start of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Leader {
    /// The characters it takes, with the indent and the white space after it.
    pub(super) len: usize,
    part: usize,
}

#[derive(Debug)]
pub(super) struct Comments {
    parts: Vec<Part>,
}

impl Comments {
    /// The default parts, after the line comments of the file type which they
    /// lack, its documentation comments first, as its filetype plugin has them.
    /// A file without a `language` here goes by its extension.
    pub(super) fn for_file(language: Option<&str>, path: Option<&Path>) -> Self {
        let extension = path.and_then(Path::extension).and_then(|e| e.to_str());
        let language = language.or(extension);
        let own: &[&str] = match language {
            Some("rust") => &["///", "//!"],
            Some("c" | "cc" | "cpp" | "cxx" | "h" | "hpp" | "java" | "swift") => &["///"],
            Some("lua") => &["---"],
            Some("sql" | "hs") => &["--"],
            Some("lisp" | "el" | "clj" | "scm") => &[";"],
            _ => &[],
        };
        let line_comment = crate::syntax::get_comment_end(language)
            .is_none()
            .then(|| crate::syntax::get_comment_string(language).trim())
            .filter(|text| DEFAULT_PARTS.iter().all(|part| part.text != *text));
        let parts = own
            .iter()
            .copied()
            .chain(line_comment)
            .map(|text| Part::new(Role::Every, text))
            .chain(DEFAULT_PARTS)
            .collect();
        Self { parts }
    }

    /// Vim's `get_leader_len`: nested leaders are one, and a middle part gives
    /// way to a longer end part.
    pub(super) fn leader(&self, line: &[char]) -> Option<Leader> {
        let blanks = |from: usize| line[from..].iter().take_while(|c| is_blank(**c)).count();
        let mut at = blanks(0);
        let mut found: Option<Leader> = None;
        while at < line.len() {
            let mut middle: Option<(usize, usize)> = None;
            let mut matched: Option<(usize, usize)> = None;
            for (index, part) in self.parts.iter().enumerate() {
                if found.is_some() && !part.nests {
                    continue;
                }
                let mut rest = line[at..].iter();
                if !part.text.chars().all(|ch| rest.next() == Some(&ch)) {
                    continue;
                }
                let len = part.text.chars().count();
                if part.needs_blank && line.get(at + len).is_some_and(|c| !is_blank(*c)) {
                    continue;
                }
                if part.role == Role::Middle {
                    middle.get_or_insert((index, len));
                    continue;
                }
                middle = middle.filter(|&(_, middle_len)| len <= middle_len);
                matched = Some((index, len));
                break;
            }
            let nests = matched.is_some_and(|(index, _)| self.parts[index].nests);
            let Some((index, len)) = middle.or(matched) else {
                break;
            };
            at += len;
            at += blanks(at);
            found = Some(Leader {
                len: at,
                part: found.map_or(index, |leader| leader.part),
            });
            if !nests {
                break;
            }
        }
        found
    }

    pub(super) fn ends_comment(&self, leader: Leader) -> bool {
        self.parts[leader.part].role == Role::End
    }

    /// Whether `leader` is one of the `//` comments that may follow code.
    pub(super) fn is_slashes(&self, leader: Leader) -> bool {
        let part = self.parts[leader.part];
        part.role == Role::Every && part.text.starts_with("//")
    }

    /// Vim's `same_leader`: whether `next` goes on in the paragraph of `line`,
    /// whose first line had `leader`.
    pub(super) fn continues(
        &self,
        line: &[char],
        leader: Option<Leader>,
        next: &[char],
        next_leader: Option<Leader>,
    ) -> bool {
        let Some(leader) = leader else {
            return next_leader.is_none();
        };
        match self.parts[leader.part].role {
            Role::FirstOnly => return next_leader.is_none(),
            Role::End => return false,
            Role::Start => {
                return line.len() > leader.len
                    && next_leader.is_some_and(|next| self.parts[next.part].role == Role::Middle);
            }
            Role::Every | Role::Middle => {}
        }
        let next_len = next_leader.map_or(0, |next| next.len);
        let skip_blanks = |mut at: usize| {
            while line.get(at).is_some_and(|c| is_blank(*c)) {
                at += 1;
            }
            at
        };
        let mut at = skip_blanks(0);
        for &ch in &next[..next_len] {
            if is_blank(ch) {
                at = skip_blanks(at);
            } else if line.get(at) == Some(&ch) {
                at += 1;
            } else {
                return false;
            }
        }
        at == leader.len
    }

    /// What Vim's `open_line` puts before the text it moves to a line of its
    /// own, `line` being what stays. `comment_indent` finds the indent of the
    /// line that opened the comment whose end starts at the given column.
    pub(super) fn next_line_start(
        &self,
        line: &[char],
        leader: Option<Leader>,
        tab_width: usize,
        auto_indent: bool,
        comment_indent: impl FnOnce(usize) -> Option<usize>,
    ) -> Vec<char> {
        let blanks: String = line.iter().take_while(|c| is_blank(**c)).collect();
        let mut indent = if auto_indent {
            indent_width(&blanks, tab_width)
        } else {
            0
        };
        let mut start = Vec::new();
        if let Some(leader) = leader {
            let part = self.parts[leader.part];
            let mut replacement = None;
            let mut needs_space = false;
            let mut closed = None;
            match part.role {
                Role::Start | Role::Middle => {
                    let middle = if part.role == Role::Start {
                        self.parts[leader.part + 1]
                    } else {
                        part
                    };
                    let end = if middle.role == Role::Middle {
                        self.parts
                            .get(leader.part + 1 + usize::from(part.role == Role::Start))
                    } else {
                        None
                    };
                    let end: Vec<char> = end.map_or("*/", |end| end.text).chars().collect();
                    closed = line[leader.len..]
                        .windows(end.len())
                        .position(|window| window == end)
                        .map(|at| leader.len + at);
                    if part.role == Role::Start {
                        replacement = Some(middle.text);
                    }
                    needs_space = !is_blank(line[leader.len - 1]) && middle.needs_blank;
                }
                Role::End => closed = line.iter().position(|c| !is_blank(*c)),
                Role::FirstOnly => replacement = Some(""),
                Role::Every => {}
            }
            if let Some(end) = closed {
                if auto_indent && line[end..].starts_with(&['*', '/']) {
                    indent = comment_indent(end).unwrap_or(indent);
                }
            } else {
                start = line[..leader.len].to_vec();
                if let Some(replacement) = replacement {
                    replace_leader(&mut start, replacement, tab_width);
                    let blanks: String = start.iter().take_while(|c| is_blank(**c)).collect();
                    if auto_indent {
                        indent = indent_width(&blanks, tab_width);
                    }
                    let mut offset = part.offset;
                    indent += offset;
                    let shown = start.iter().position(|c| !is_blank(*c));
                    let has_tab = shown.is_some_and(|at| start[at..].contains(&'\t'));
                    while offset > 0 && start.last() == Some(&' ') && !has_tab {
                        start.pop();
                        offset -= 1;
                    }
                    needs_space &= start.last().is_none_or(|c| !is_blank(*c));
                }
                if needs_space {
                    start.push(' ');
                }
                if indent > 0 {
                    let blanks = start.iter().take_while(|c| is_blank(**c)).count();
                    start.drain(..blanks);
                }
            }
        }
        indent_of_width(&blanks, indent, tab_width)
            .chars()
            .chain(start)
            .collect()
    }
}

/// Put `replacement` at the left of the leader and blank out what else it shows,
/// so that the text stays in its column.
fn replace_leader(leader: &mut Vec<char>, replacement: &str, tab_width: usize) {
    let first = leader.iter().take_while(|c| is_blank(**c)).count();
    let width = replacement.chars().count();
    let mut covered = 0;
    let mut cells = 0;
    while first + covered < leader.len() {
        cells += char_width(leader[first + covered], 1, tab_width);
        if cells > width {
            break;
        }
        covered += 1;
    }
    leader.splice(first..first + covered, replacement.chars());
    let mut at = first + width;
    while at < leader.len() {
        let ch = leader[at];
        if !is_blank(ch) {
            if leader.get(at + 1) == Some(&'\t') {
                leader.remove(at);
                continue;
            }
            leader[at] = ' ';
            if char_width(ch, 1, tab_width) == 2 {
                at += 1;
                leader.insert(at, ' ');
            }
        }
        at += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leader_of(language: Option<&str>, line: &str) -> String {
        let line: Vec<char> = line.chars().collect();
        Comments::for_file(language, None)
            .leader(&line)
            .map_or_else(String::new, |leader| line[..leader.len].iter().collect())
    }

    #[test]
    fn finds_the_leaders_of_the_default_comments() {
        for (line, leader) in [
            ("  // a", "  // "),
            ("/*a", "/*"),
            (" * a", " * "),
            ("*a", ""),
            (" */", " */"),
            ("#include", ""),
            ("# a", "# "),
            (">> > a", ">> > "),
            ("> - a", "> "),
            ("- a", "- "),
            ("-a", ""),
            ("• a", "• "),
            ("-- a", ""),
        ] {
            assert_eq!(leader_of(None, line), leader, "{line:?}");
        }
    }

    #[test]
    fn a_language_adds_its_line_and_documentation_comments() {
        assert_eq!(leader_of(Some("lua"), "-- a"), "-- ");
        assert_eq!(leader_of(Some("lua"), "--- a"), "--- ");
        assert_eq!(leader_of(Some("rust"), "/// a"), "/// ");
        assert_eq!(leader_of(Some("rust"), "//! a"), "//! ");
        assert_eq!(leader_of(Some("python"), "#a"), "");
        assert_eq!(leader_of(Some("html"), "<!-- a"), "");
    }
}
