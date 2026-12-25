//! The replacement string of `:s` (`:h sub-replace-special`).

use super::ExError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Case {
    Upper,
    Lower,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Text(String),
    /// `&` is group 0.
    Group(usize),
    LineBreak,
    /// `\u` and `\l`.
    NextChar(Case),
    /// `\U` and `\L`.
    From(Case),
    /// `\e` and `\E`.
    End,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Replacement {
    pieces: Vec<Piece>,
}

/// Put the previous replacement in place of each `~`, as Vim does before it
/// remembers the new one.
pub(crate) fn expand_tilde(typed: &str, previous: &str) -> String {
    let mut expanded = String::new();
    let mut chars = typed.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '~' => expanded.push_str(previous),
            '\\' => {
                expanded.push('\\');
                expanded.extend(chars.next());
            }
            ch => expanded.push(ch),
        }
    }
    expanded
}

impl Replacement {
    pub(crate) fn compile(source: &str) -> Result<Self, ExError> {
        if source.starts_with("\\=") {
            return Err(ExError::new("E15: expressions are not supported"));
        }
        let mut pieces = Vec::new();
        let mut text = String::new();
        let mut chars = source.chars();
        while let Some(ch) = chars.next() {
            let piece = match ch {
                '&' => Piece::Group(0),
                // A carriage return typed with `CTRL-V` breaks the line.
                '\r' => Piece::LineBreak,
                '\n' => {
                    text.push('\0');
                    continue;
                }
                '\\' => match chars.next() {
                    Some(digit @ '0'..='9') => Piece::Group(digit as usize - '0' as usize),
                    Some('r') => Piece::LineBreak,
                    Some('u') => Piece::NextChar(Case::Upper),
                    Some('l') => Piece::NextChar(Case::Lower),
                    Some('U') => Piece::From(Case::Upper),
                    Some('L') => Piece::From(Case::Lower),
                    Some('e' | 'E') => Piece::End,
                    other => {
                        text.push(match other {
                            // `\n` is a NUL, not a line break.
                            Some('n') => '\0',
                            Some('t') => '\t',
                            Some('b') => '\u{8}',
                            Some(ch) => ch,
                            None => '\\',
                        });
                        continue;
                    }
                },
                ch => {
                    text.push(ch);
                    continue;
                }
            };
            if !text.is_empty() {
                pieces.push(Piece::Text(std::mem::take(&mut text)));
            }
            pieces.push(piece);
        }
        if !text.is_empty() {
            pieces.push(Piece::Text(text));
        }
        Ok(Replacement { pieces })
    }

    /// Whether it refers to `\1` to `\9`, which only a regex search can tell.
    pub(crate) fn needs_groups(&self) -> bool {
        self.pieces
            .iter()
            .any(|piece| matches!(piece, Piece::Group(1..)))
    }

    /// Append what replaces a match to `out`. `group` gives the text of the
    /// match (0) and of its `\(` `\)`.
    pub(crate) fn expand<'a>(&'a self, group: impl Fn(usize) -> &'a str, out: &mut String) {
        let mut next: Option<Case> = None;
        let mut run: Option<Case> = None;
        for piece in &self.pieces {
            let text = match piece {
                Piece::Text(text) => text.as_str(),
                Piece::Group(index) => group(*index),
                Piece::LineBreak => {
                    out.push('\n');
                    continue;
                }
                Piece::NextChar(case) => {
                    next = Some(*case);
                    continue;
                }
                Piece::From(case) => {
                    run = Some(*case);
                    continue;
                }
                Piece::End => {
                    run = None;
                    continue;
                }
            };
            if next.is_none() && run.is_none() {
                out.push_str(text);
                continue;
            }
            for ch in text.chars() {
                match next.take().or(run) {
                    Some(Case::Upper) => out.extend(ch.to_uppercase()),
                    Some(Case::Lower) => out.extend(ch.to_lowercase()),
                    None => out.push(ch),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expanded(source: &str) -> String {
        let groups = ["fOo bar", "fOo", "bar"];
        let mut out = String::new();
        Replacement::compile(source)
            .unwrap()
            .expand(|index| groups.get(index).copied().unwrap_or(""), &mut out);
        out
    }

    #[test]
    fn groups_and_special_characters() {
        assert_eq!(expanded(r"<&|\0|\2 \1\9>"), "<fOo bar|fOo bar|bar fOo>");
        assert_eq!(expanded(r"\&\\\~\t\r\n\q\|"), "&\\~\t\n\0q|");
    }

    #[test]
    fn case_changes_end_at_e() {
        assert_eq!(expanded(r"\u\L\1\e \1"), "Foo fOo");
        assert_eq!(expanded(r"\l\U\1"), "fOO");
        assert_eq!(expanded(r"\U\2\E-\2"), "BAR-bar");
    }

    #[test]
    fn a_tilde_is_the_previous_replacement() {
        assert_eq!(expand_tilde(r"<~\~>", "X"), r"<X\~>");
        assert_eq!(
            Replacement::compile(r"\=1").unwrap_err().0,
            "E15: expressions are not supported"
        );
    }
}
