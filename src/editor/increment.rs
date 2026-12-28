//! `Ctrl-a` / `Ctrl-x`, and `g Ctrl-a` / `g Ctrl-x` in Visual mode: add to or
//! subtract from a number, following Neovim's default `nrformats=bin,hex`.
//!
//! Decimal numbers take a `-` directly before them as their sign, `0x` hex
//! and `0b` binary numbers never do. A number with leading zeros keeps its
//! width, hex digits follow the case of the letters already present, and
//! decimal results cross zero while hex and binary wrap as unsigned 64-bit.
//! The search for the number mirrors Vim's `do_addsub`: walk back over hex
//! and binary digits to catch a cursor sitting inside `0x..`, otherwise take
//! the first digit at or after the cursor and extend backwards. In Visual mode
//! only the characters inside the selection are read, a `-` included.

use crate::grapheme;
use std::ops::Range;

use super::{Change, Editor, Mode};

/// Vim's largest count.
const MAX_COUNT: i64 = 999_999_999;

/// The span of the old number (in chars) and the text that replaces it.
#[derive(Debug, PartialEq, Eq)]
pub struct NumberChange {
    pub start: usize,
    pub len: usize,
    pub text: String,
}

impl NumberChange {
    /// Vim leaves the cursor on the last char of the new number.
    pub fn cursor_col(&self) -> usize {
        self.start + self.text.chars().count() - 1
    }
}

pub fn add_to_number(chars: &[char], cursor: usize, delta: i64) -> Option<NumberChange> {
    let at = |i: usize| chars.get(i).copied().unwrap_or('\0');
    let is_digit = |c: char| c.is_ascii_digit();
    let is_xdigit = |c: char| c.is_ascii_hexdigit();
    let is_bdigit = |c: char| c == '0' || c == '1';
    let hex_prefix_at =
        |i: usize| i > 0 && matches!(at(i), 'x' | 'X') && at(i - 1) == '0' && is_xdigit(at(i + 1));
    let bin_prefix_at =
        |i: usize| i > 0 && matches!(at(i), 'b' | 'B') && at(i - 1) == '0' && is_bdigit(at(i + 1));

    // Normal mode never puts the cursor past the last char; clamp so any
    // caller gets Vim's answer instead of a decimal read of the tail.
    let cursor = cursor.min(chars.len().saturating_sub(1));
    let mut col = cursor;
    while col > 0 && is_bdigit(at(col)) {
        col -= 1;
    }
    while col > 0 && is_xdigit(at(col)) {
        col -= 1;
    }
    if !hex_prefix_at(col) {
        // Binary digits are also hex digits, so the walk above can overshoot
        // a plain decimal; rescan over decimal digits only.
        col = cursor;
        while col > 0 && is_digit(at(col)) {
            col -= 1;
        }
    }
    if hex_prefix_at(col) || bin_prefix_at(col) {
        col -= 1;
    } else {
        col = cursor;
        while col < chars.len() && !is_digit(at(col)) {
            col += 1;
        }
        while col > 0 && is_digit(at(col - 1)) {
            col -= 1;
        }
    }

    change_number(chars, col, 0..chars.len(), delta)
}

/// Add `delta` to the first number whose digits lie in `range`.
fn add_to_number_in(chars: &[char], range: Range<usize>, delta: i64) -> Option<NumberChange> {
    let end = range.end.min(chars.len());
    let col = (range.start..end).find(|&col| chars[col].is_ascii_digit())?;
    change_number(chars, col, range.start..end, delta)
}

/// Add `delta` to the number whose first digit is at `col`, reading nothing
/// outside `within`.
fn change_number(
    chars: &[char],
    col: usize,
    within: Range<usize>,
    delta: i64,
) -> Option<NumberChange> {
    let end = within.end;
    let at = |i: usize| if i < end { chars[i] } else { '\0' };
    let first_digit = at(col);
    if !first_digit.is_ascii_digit() {
        return None;
    }

    let radix = match (first_digit, at(col + 1)) {
        ('0', 'x' | 'X') if at(col + 2).is_ascii_hexdigit() => 16,
        ('0', 'b' | 'B') if matches!(at(col + 2), '0' | '1') => 2,
        _ => 10,
    };
    let digits_start = if radix == 10 { col } else { col + 2 };
    let mut digits_end = digits_start;
    while at(digits_end).is_digit(radix) {
        digits_end += 1;
    }
    let old_digits: String = chars[digits_start..digits_end].iter().collect();
    let parsed = u64::from_str_radix(&old_digits, radix);
    let delta = if parsed.is_ok() { delta } else { 0 };
    let n = parsed.unwrap_or(u64::MAX);

    let negative = radix == 10 && col > within.start && chars[col - 1] == '-';
    let (new_negative, new_n) = if radix == 10 {
        let signed = if negative { -(n as i128) } else { n as i128 } + i128::from(delta);
        match u64::try_from(signed.unsigned_abs()) {
            Ok(magnitude) => (signed < 0, magnitude),
            Err(_) => (
                signed > 0,
                u64::MAX - (signed.unsigned_abs() - (1 << 64)) as u64,
            ),
        }
    } else {
        (false, n.wrapping_add_signed(delta))
    };

    // The last letter in the old number decides the case, and the x/X of the
    // prefix counts as a letter, so `0X1` produces uppercase digits.
    let hex_upper = chars[col..digits_end]
        .iter()
        .filter(|c| c.is_ascii_alphabetic())
        .next_back()
        .is_some_and(|c| c.is_ascii_uppercase());
    let new_digits = match radix {
        2 => format!("{new_n:b}"),
        16 if hex_upper => format!("{new_n:X}"),
        16 => format!("{new_n:x}"),
        _ => new_n.to_string(),
    };

    let start = if negative { col - 1 } else { col };
    let mut text = String::new();
    if new_negative && new_n != 0 {
        text.push('-');
    }
    text.extend(&chars[col..digits_start]);
    if first_digit == '0' {
        let width = digits_end - digits_start;
        text.extend(std::iter::repeat_n(
            '0',
            width.saturating_sub(new_digits.len()),
        ));
    }
    text.push_str(&new_digits);

    Some(NumberChange {
        start,
        len: grapheme::end(chars, digits_end - 1) - start,
        text,
    })
}

fn with_change(chars: &[char], change: &NumberChange) -> String {
    let mut line: String = chars[..change.start].iter().collect();
    line.push_str(&change.text);
    line.extend(&chars[change.start + change.len..]);
    line
}

impl Editor {
    /// `Ctrl-a` / `Ctrl-x`: add `delta` to the number at or after the cursor.
    /// One undo step, cursor on the last digit like Vim; no number on the
    /// rest of the line fails.
    pub fn add_to_number_at_cursor(&mut self, delta: i64) {
        if self.reject_read_only_edit() {
            return;
        }
        self.dot_repeat.mark_operator();
        let Some(line) = self.buffers[self.current_buffer_idx].line(self.cursor.line) else {
            return;
        };
        let line_str: String = line.chars().collect();
        let chars: Vec<char> = line_str.chars().collect();
        let delta = delta.clamp(-MAX_COUNT, MAX_COUNT);
        let Some(change) = add_to_number(&chars, self.cursor.col, delta) else {
            self.keep_undo_step();
            self.fail_command();
            return;
        };
        let new_line = with_change(&chars, &change);

        self.begin_change();
        self.record_change(Change::replace_line(
            self.cursor.line,
            line_str,
            new_line.clone(),
        ));
        self.buffers[self.current_buffer_idx].replace_line(self.cursor.line, &new_line);
        self.mark_buffer_modified(self.current_buffer_idx);
        self.cursor.col = change.cursor_col();
        // A number can grow by many chars (0x0 minus one is 18 wide), so
        // with wrap off the view has to follow the cursor like any motion.
        self.scroll_to_cursor();
        let line = self.cursor.line;
        self.undo_stack
            .set_op_marks((line, change.start), (line, self.cursor.col));
        self.undo_stack.end_undo_group();
    }

    /// `{Visual}Ctrl-a` / `Ctrl-x` change the first number on each selected
    /// line. With `progressive` (`g Ctrl-a`) the amount grows by `delta` after
    /// every line that had one. Selecting no number is not an error.
    pub(crate) fn add_to_selected_numbers(&mut self, delta: i64, progressive: bool) {
        if self.reject_read_only_edit() {
            return;
        }
        let delta = delta.clamp(-MAX_COUNT, MAX_COUNT);
        let (top, _, bottom, _) = self.get_visual_range();
        let col = self.selection_start_col();
        let linewise = self.mode == Mode::VisualLine;
        let ranges = self.selected_line_ranges();
        let buffer_idx = self.current_buffer_idx;
        self.exit_visual_mode();
        self.dot_repeat.mark_operator();
        self.cursor.line = top;
        self.cursor.col = col;

        let mut amount = delta;
        let mut marks: Option<((usize, usize), (usize, usize))> = None;
        for (line, range) in ranges {
            let Some(text) = self.buffers[buffer_idx].line(line) else {
                continue;
            };
            let line_str: String = text.chars().collect();
            let chars: Vec<char> = line_str.chars().collect();
            let Some(change) = add_to_number_in(&chars, range, amount) else {
                continue;
            };
            if marks.is_none() {
                self.begin_change();
                self.undo_stack.note_saved_lines(top, bottom);
            }
            let start = marks.map_or((line, change.start), |(start, _)| start);
            marks = Some((start, (line, change.cursor_col())));
            let new_line = with_change(&chars, &change);
            self.record_change(Change::replace_line(line, line_str, new_line.clone()));
            self.buffers[buffer_idx].replace_line(line, &new_line);
            if progressive {
                amount = amount.saturating_add(delta);
            }
        }

        if linewise {
            self.cursor.col = 0;
        }
        self.clamp_cursor();
        self.scroll_to_cursor();
        self.expire_curswant();
        if let Some((start, end)) = marks {
            self.undo_stack.set_op_marks(start, end);
            self.undo_stack.end_undo_group();
            self.mark_buffer_modified(buffer_idx);
        } else {
            self.save_line_range_for_line_undo(top, bottom);
            self.keep_undo_step_over(top, bottom);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{NumberChange, add_to_number};

    fn apply(line: &str, cursor: usize, delta: i64) -> Option<(String, usize)> {
        let chars: Vec<char> = line.chars().collect();
        let change = add_to_number(&chars, cursor, delta)?;
        let mut out: String = chars[..change.start].iter().collect();
        out.push_str(&change.text);
        out.extend(&chars[change.start + change.len..]);
        Some((out, change.cursor_col()))
    }

    #[test]
    fn finds_number_at_or_after_cursor() {
        assert_eq!(apply("x = 5", 0, 1), Some(("x = 6".into(), 4)));
        assert_eq!(apply("abc 123 def", 5, 1), Some(("abc 124 def".into(), 6)));
        assert_eq!(apply("1 2", 1, 1), Some(("1 3".into(), 2)));
        assert_eq!(apply("12 abc", 5, 1), None);
        assert_eq!(apply("", 0, 1), None);
    }

    #[test]
    fn decimal_sign_crosses_zero() {
        assert_eq!(apply("-1", 0, 1), Some(("0".into(), 0)));
        assert_eq!(apply("0", 0, -1), Some(("-1".into(), 1)));
        assert_eq!(apply("10", 0, -15), Some(("-5".into(), 1)));
        assert_eq!(apply("x-5", 0, -1), Some(("x-6".into(), 2)));
        assert_eq!(apply("-5", 1, 1), Some(("-4".into(), 1)));
    }

    #[test]
    fn leading_zeros_keep_width() {
        assert_eq!(apply("007", 0, 1), Some(("008".into(), 2)));
        assert_eq!(apply("099", 0, 1), Some(("100".into(), 2)));
        assert_eq!(apply("-007", 0, 1), Some(("-006".into(), 3)));
        assert_eq!(apply("0x00ff", 0, 1), Some(("0x0100".into(), 5)));
    }

    #[test]
    fn hex_and_binary() {
        assert_eq!(apply("0x0f", 0, 1), Some(("0x10".into(), 3)));
        assert_eq!(apply("0xff", 0, 1), Some(("0x100".into(), 4)));
        assert_eq!(apply("0XAB", 0, -1), Some(("0XAA".into(), 3)));
        assert_eq!(apply("0X9", 0, 1), Some(("0XA".into(), 2)));
        assert_eq!(apply("0x1f", 3, 1), Some(("0x20".into(), 3)));
        assert_eq!(apply("0x0f", 1, 1), Some(("0x10".into(), 3)));
        assert_eq!(apply("-0x10", 0, 1), Some(("-0x11".into(), 4)));
        assert_eq!(apply("0x0", 0, -1), Some(("0xffffffffffffffff".into(), 17)));
        assert_eq!(apply("0b101", 0, 1), Some(("0b110".into(), 4)));
        assert_eq!(apply("0b11", 3, 1), Some(("0b100".into(), 4)));
        assert_eq!(apply("0b11", 9, 1), Some(("0b100".into(), 4)));
    }

    #[test]
    fn change_reports_span_and_cursor() {
        let chars: Vec<char> = "a -12 b".chars().collect();
        assert_eq!(
            add_to_number(&chars, 0, 12),
            Some(NumberChange {
                start: 2,
                len: 3,
                text: "0".into(),
            })
        );
    }
}
