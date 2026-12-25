//! `:sort` (`:h :sort`).

use std::cmp::Ordering;
use std::time::Duration;

use super::ex_lines::Lines;
use super::{Editor, MarkEffect};
use crate::ex::ExError;
use crate::ex::command::{Sort, SortNumber};
use crate::vim_regex::{Matcher, SearchText};

const MATCH_TIME_LIMIT: Duration = Duration::from_secs(10);

/// What a line is compared by.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
enum Key {
    /// A line without the number asked for comes first.
    NoNumber,
    Number(i128),
    Float(f64),
    Text(String),
}

impl Key {
    fn compare(&self, other: &Key) -> Ordering {
        self.partial_cmp(other).unwrap_or(Ordering::Equal)
    }
}

/// The first number of base `radix` in `text`, with a `-` before it.
fn integer(text: &str, radix: u32) -> Key {
    let digit: fn(char) -> bool = match radix {
        16 => |ch| ch.is_ascii_hexdigit(),
        2 => |ch| matches!(ch, '0' | '1'),
        _ => |ch| ch.is_ascii_digit(),
    };
    let Some(at) = text.find(digit) else {
        return Key::NoNumber;
    };
    let negative = text[..at].ends_with('-');
    let mut digits = &text[at..];
    let prefix = match radix {
        16 => ["0x", "0X"],
        2 => ["0b", "0B"],
        _ => ["", ""],
    };
    for prefix in prefix.into_iter().filter(|prefix| !prefix.is_empty()) {
        if let Some(rest) = digits.strip_prefix(prefix)
            && rest.starts_with(|ch: char| ch.is_digit(radix))
        {
            digits = rest;
        }
    }
    let mut value: i128 = 0;
    for digit in digits.chars().map_while(|ch| ch.to_digit(radix)) {
        value = value
            .saturating_mul(i128::from(radix))
            .saturating_add(i128::from(digit));
    }
    Key::Number(if negative { -value } else { value })
}

/// The number `text` starts with, as `strtod()` reads it.
fn float(text: &str) -> Key {
    let text = text.trim_start();
    let text = text.strip_prefix('+').unwrap_or(text).trim_start();
    if text.is_empty() {
        return Key::Float(f64::MIN);
    }
    // `strtod` reads `0x1F` as well.
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    if let Some(digits) = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"))
    {
        let value = digits
            .chars()
            .map_while(|ch| ch.to_digit(16))
            .fold(0.0, |value, digit| value * 16.0 + f64::from(digit));
        let sign = if text.starts_with('-') { -1.0 } else { 1.0 };
        return Key::Float(sign * value);
    }
    let mut end = 0;
    let mut value = 0.0;
    let bytes = text.as_bytes();
    while end < bytes.len() && b"0123456789.+-eE".contains(&bytes[end]) {
        end += 1;
        if let Ok(number) = text[..end].parse::<f64>() {
            value = number;
        }
    }
    Key::Float(value)
}

impl Editor {
    /// Sort the lines of the range.
    pub(crate) fn sort_ex_lines(&mut self, lines: Lines, sort: &Sort) -> Result<(), ExError> {
        if self.reject_read_only_edit() {
            return Ok(());
        }
        let pattern = match &sort.pattern {
            Some(typed) => {
                let source = self.ex_pattern(Some(typed))?;
                Some(self.compile_ex_pattern(&source, None, None)?)
            }
            None => None,
        };
        let (first, last) = lines;
        let mut entries = Vec::with_capacity(last - first + 1);
        {
            let context = self.match_context();
            let buffer = self.buffer();
            let mut matcher = pattern
                .as_ref()
                .map(|pattern| Matcher::new(pattern, buffer, &context, MATCH_TIME_LIMIT));
            for line in first..=last {
                let text = SearchText::line(buffer, line);
                let mut compared = &text[..];
                if let Some(matcher) = &mut matcher {
                    let found = matcher
                        .match_from(line, 0)
                        .map_err(|error| ExError::new(error.to_string()))?;
                    compared = match found {
                        Some(found) => {
                            let end = if found.end.0 > line {
                                text.len()
                            } else {
                                found.end.1
                            };
                            match sort.on_match {
                                true => &text[found.start.1..end],
                                false => &text[end..],
                            }
                        }
                        None => "",
                    };
                }
                let key = match sort.number {
                    Some(SortNumber::Decimal) => integer(compared, 10),
                    Some(SortNumber::Hex) => integer(compared, 16),
                    Some(SortNumber::Octal) => integer(compared, 8),
                    Some(SortNumber::Binary) => integer(compared, 2),
                    Some(SortNumber::Float) => float(compared),
                    None if sort.ignore_case => Key::Text(compared.to_lowercase()),
                    None => Key::Text(compared.to_string()),
                };
                entries.push((key, self.raw_line(line)));
            }
        }
        let before: Vec<String> = entries.iter().map(|(_, line)| line.clone()).collect();
        entries.sort_by(|a, b| a.0.compare(&b.0));
        let mut sorted: Vec<String> = entries.into_iter().map(|(_, line)| line).collect();
        if sort.reverse {
            sorted.reverse();
        }
        if sort.unique {
            sorted.dedup_by(|a, b| match sort.ignore_case {
                true => a.to_lowercase() == b.to_lowercase(),
                false => a == b,
            });
        }

        let cursor = (self.cursor.line, self.cursor.col);
        // Undo far from the sorted lines aims for where the sort left off.
        let indent = sorted
            .first()
            .map_or(0, |line| line.len() - line.trim_start().len());
        let (line, col) = self.near_change((first, before.len()), cursor, indent);
        self.begin_ex_change(line, col);
        // Vim's sort leaves `'[` `']` where they were, on a buffer just read
        // its first and last line.
        let end = self.buffer().addressable_line_count().saturating_sub(1);
        let marks = self.undo_stack.op_marks().unwrap_or(((0, 0), (end, 0)));
        // Vim has changed the lines even when their order stays.
        self.splice_lines(first, before.len(), &sorted, MarkEffect::Linewise);
        self.cursor.line = first;
        self.cursor.col = self.find_first_non_blank(first);
        self.desired_col = None;
        self.clamp_cursor();
        self.scroll_to_cursor();
        self.undo_stack.set_op_marks(marks.0, marks.1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_the_first_of_their_base() {
        assert_eq!(integer("a-12b", 10), Key::Number(-12));
        assert_eq!(integer("Apple", 16), Key::Number(10));
        assert_eq!(integer("0x1F", 16), Key::Number(31));
        assert_eq!(integer("none", 2), Key::NoNumber);
        assert_eq!(float(" +1.5e2x"), Key::Float(150.0));
        assert_eq!(float("x"), Key::Float(0.0));
    }
}
