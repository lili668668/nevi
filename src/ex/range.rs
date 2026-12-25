//! The line range in front of an Ex command (`:h cmdline-ranges`).

use super::ExError;
use crate::vim_regex::split_at_delimiter;

/// Where an address starts counting from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Base {
    /// `.`
    Current,
    /// `$`
    Last,
    /// A line number.
    Line(usize),
    /// `'x`
    Mark(char),
    /// `/pat/`; an empty pattern is the last one searched for.
    Forward(String),
    /// `?pat?`
    Backward(String),
    /// `\/`
    PreviousForward,
    /// `\?`
    PreviousBackward,
    /// `\&`, the pattern of the last `:s`.
    PreviousSubstitute,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step {
    Base(Base),
    /// `+n` and `-n`.
    Offset(i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Item {
    /// Left out, which stands for the cursor line.
    Omitted,
    Address(Vec<Step>),
    /// `%`
    WholeFile,
    /// `*`, the last Visual area.
    Visual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) item: Item,
    /// Followed by `;`: the cursor goes there before the next address.
    pub(crate) moves_cursor: bool,
}

/// The addresses of a range. Empty when none was given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Range {
    pub(crate) parts: Vec<Part>,
}

impl Range {
    pub(crate) fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }
}

fn skip_blanks(text: &str) -> &str {
    text.trim_start_matches([' ', '\t'])
}

fn number(text: &str) -> (Option<i64>, &str) {
    let end = text
        .find(|ch: char| !ch.is_ascii_digit())
        .unwrap_or(text.len());
    if end == 0 {
        return (None, text);
    }
    (
        Some(text[..end].parse().unwrap_or(i64::MAX / 4)),
        &text[end..],
    )
}

/// One address with its offsets, and what follows it. `None` when `text` does
/// not start with one.
pub(crate) fn parse_address(text: &str) -> Result<(Option<Vec<Step>>, &str), ExError> {
    let mut steps = Vec::new();
    let mut rest = text;
    loop {
        rest = skip_blanks(rest);
        let mut chars = rest.chars();
        let base = match chars.next() {
            Some('.') => {
                rest = chars.as_str();
                Some(Base::Current)
            }
            Some('$') => {
                rest = chars.as_str();
                Some(Base::Last)
            }
            Some('\'') => {
                let Some(name) = chars.next() else {
                    return Err(ExError::new("E20: Mark not set"));
                };
                rest = chars.as_str();
                Some(Base::Mark(name))
            }
            Some(delimiter @ ('/' | '?')) => {
                let (pattern, after) = split_at_delimiter(chars.as_str(), delimiter);
                rest = after.unwrap_or("");
                Some(if delimiter == '/' {
                    Base::Forward(pattern)
                } else {
                    Base::Backward(pattern)
                })
            }
            Some('\\') => {
                let base = match chars.next() {
                    Some('/') => Base::PreviousForward,
                    Some('?') => Base::PreviousBackward,
                    Some('&') => Base::PreviousSubstitute,
                    _ => return Err(ExError::new("E10: \\ should be followed by /, ? or &")),
                };
                rest = chars.as_str();
                Some(base)
            }
            _ => {
                let (line, after) = number(rest);
                rest = after;
                line.map(|line| Base::Line(line as usize))
            }
        };
        if let Some(base) = base {
            steps.push(Step::Base(base));
        }
        loop {
            rest = skip_blanks(rest);
            let (sign, after) = match rest.chars().next() {
                Some('+') => (1, &rest[1..]),
                Some('-') => (-1, &rest[1..]),
                // `:5 2` is line 7.
                Some('0'..='9') if !steps.is_empty() => (1, rest),
                _ => break,
            };
            let (amount, after) = number(after);
            rest = after;
            steps.push(Step::Offset(sign * amount.unwrap_or(1)));
        }
        // `/a//b/` searches on from the first match.
        if steps.is_empty() || !rest.starts_with(['/', '?']) {
            break;
        }
    }
    Ok(((!steps.is_empty()).then_some(steps), rest))
}

/// Read the range at the start of a command line, and return what follows.
pub(crate) fn parse_range(line: &str) -> Result<(Range, &str), ExError> {
    let mut parts = Vec::new();
    let mut rest = line.trim_start_matches([' ', '\t', ':']);
    loop {
        rest = skip_blanks(rest);
        let (address, after) = parse_address(rest)?;
        rest = after;
        let item = match address {
            Some(steps) => Item::Address(steps),
            None => match rest.chars().next() {
                Some('%') => {
                    rest = &rest[1..];
                    Item::WholeFile
                }
                Some('*') => {
                    rest = &rest[1..];
                    Item::Visual
                }
                _ => Item::Omitted,
            },
        };
        rest = skip_blanks(rest);
        let separator = rest.chars().next().filter(|ch| matches!(ch, ',' | ';'));
        if separator.is_some() {
            rest = &rest[1..];
        }
        if separator.is_some() || item != Item::Omitted || !parts.is_empty() {
            parts.push(Part {
                item,
                moves_cursor: separator == Some(';'),
            });
        }
        if separator.is_none() {
            break;
        }
    }
    Ok((Range { parts }, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(line: &str) -> (Vec<Item>, &str) {
        let (range, rest) = parse_range(line).unwrap();
        (
            range.parts.into_iter().map(|part| part.item).collect(),
            rest,
        )
    }

    fn address(base: Base, offsets: &[i64]) -> Item {
        let mut steps = vec![Step::Base(base)];
        steps.extend(offsets.iter().map(|&offset| Step::Offset(offset)));
        Item::Address(steps)
    }

    #[test]
    fn addresses_take_offsets_and_blanks() {
        assert_eq!(parts("5d"), (vec![address(Base::Line(5), &[])], "d"));
        assert_eq!(
            parts(": .+3 , $-"),
            (
                vec![address(Base::Current, &[3]), address(Base::Last, &[-1]),],
                ""
            )
        );
        assert_eq!(parts("5 2"), (vec![address(Base::Line(5), &[2])], ""));
        assert_eq!(parts(".++"), (vec![address(Base::Current, &[1, 1])], ""));
        assert_eq!(
            parts("+2"),
            (vec![Item::Address(vec![Step::Offset(2)])], "")
        );
    }

    #[test]
    fn omitted_addresses_are_kept_around_separators() {
        assert_eq!(parts("d"), (vec![], "d"));
        assert_eq!(
            parts(",5p"),
            (vec![Item::Omitted, address(Base::Line(5), &[])], "p")
        );
        assert_eq!(
            parts("5,"),
            (vec![address(Base::Line(5), &[]), Item::Omitted], "")
        );
        assert_eq!(parts("%s/a/"), (vec![Item::WholeFile], "s/a/"));
        assert_eq!(parts("*d"), (vec![Item::Visual], "d"));
    }

    #[test]
    fn patterns_and_marks_are_addresses() {
        assert_eq!(
            parts(r"/a\/b/+1,?c?d"),
            (
                vec![
                    address(Base::Forward(r"a\/b".to_string()), &[1]),
                    address(Base::Backward("c".to_string()), &[]),
                ],
                "d"
            )
        );
        assert_eq!(
            parts(r"'a,\/"),
            (
                vec![
                    address(Base::Mark('a'), &[]),
                    address(Base::PreviousForward, &[]),
                ],
                ""
            )
        );
        assert_eq!(
            parts("/a/"),
            (vec![address(Base::Forward("a".to_string()), &[])], "")
        );
    }
}
