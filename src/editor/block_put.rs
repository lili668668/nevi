//! Putting a blockwise register: its rows go in as a column (:h
//! blockwise-put).

use super::{Change, Cursor, Editor, RegisterContent};
use crate::screen_column;

/// Where a row goes on a line to start in the wanted screen column.
struct PutPoint {
    /// The character index the row goes in at.
    at: usize,
    /// How many characters it replaces, one for a tab that is split.
    replaced: usize,
    spaces_before: usize,
    spaces_after: usize,
    /// Whether text of the line comes after the row.
    followed: bool,
}

/// The cells a row of a block takes. Vim counts every tab in it in full when it
/// pads the row.
fn row_width(row: &str, tab_width: usize) -> usize {
    row.chars()
        .enumerate()
        .map(|(index, ch)| {
            let column = if index == 0 { 0 } else { tab_width };
            screen_column::char_width(ch, column, tab_width)
        })
        .sum()
}

impl Editor {
    /// `count` copies of a block side by side, each but the last padded to the
    /// block's width.
    pub(super) fn repeated_block(&self, text: &str, width: usize, count: usize) -> RegisterContent {
        let tab_width = self.get_effective_tab_width();
        let rows: Vec<String> = text
            .split('\n')
            .map(|row| {
                let padding = width.saturating_sub(row_width(row, tab_width));
                let padded = format!("{row}{}", " ".repeat(padding));
                padded.repeat(count - 1) + row
            })
            .collect();
        RegisterContent::Block {
            text: rows.join("\n"),
            width: width.saturating_mul(count),
        }
    }

    /// `p` or `P` of a block, inside an open undo group. The rows start in the
    /// screen column after the cursor's character or on it, from the cursor
    /// line down. Lines are added at the end of the buffer as needed, short
    /// lines are padded with spaces, and a tab across the column is split while
    /// any other character moves right of the row. A row narrower than the
    /// block is padded only where text follows it. `gp` leaves the cursor after
    /// the last row, `p` at the start of the first, and redo where it was.
    pub(super) fn put_block(&mut self, text: &str, width: usize, after: bool, cursor_after: bool) {
        let tab_width = self.get_effective_tab_width();
        let Cursor { line: top, col } = self.cursor;
        self.undo_stack.prefer_current_cursor_after(top, col);

        let after = after && col < self.block_chars(top).count();
        let (start, end) = self.screen_cells(top, col);
        let column = if after { end } else { start };

        let mut first = (top, col + usize::from(after));
        let mut last = first;
        for (index, row) in text.split('\n').enumerate() {
            let line = top + index;
            self.add_lines_through(line);
            let point = self.put_point(line, column);
            let padding = if point.followed {
                width.saturating_sub(row_width(row, tab_width))
            } else {
                0
            };
            let inserted = format!(
                "{}{row}{}",
                " ".repeat(point.spaces_before),
                " ".repeat(padding + point.spaces_after)
            );
            self.splice_line(line, point.at..point.at + point.replaced, &inserted);
            if index == 0 {
                first.1 += point.spaces_before;
            }
            last = (
                line,
                (point.at + inserted.chars().count()).saturating_sub(1),
            );
        }

        (self.cursor.line, self.cursor.col) = if cursor_after {
            (last.0, (last.1 + 1).min(self.buffer().line_len(last.0)))
        } else {
            first
        };
        self.clamp_cursor();
        self.scroll_to_cursor();
        self.undo_stack.set_op_marks(first, last);
    }

    fn put_point(&self, line: usize, column: usize) -> PutPoint {
        let tab_width = self.get_effective_tab_width();
        let mut chars = self.block_chars(line);
        let (mut reached, mut at) = (0, 0);
        let mut last = (0, 0, '\0');
        let mut followed = false;
        for ch in chars.by_ref() {
            let width = screen_column::char_width(ch, reached, tab_width);
            if reached >= column && width > 0 {
                followed = true;
                break;
            }
            if width > 0 {
                last = (at, width, ch);
            }
            reached += width;
            at += 1;
        }
        let mut point = PutPoint {
            at,
            replaced: 0,
            spaces_before: column.saturating_sub(reached),
            spaces_after: 0,
            followed,
        };
        if reached > column {
            let (index, width, ch) = last;
            let past = reached - column;
            point.at = index;
            point.spaces_before = width - past;
            point.followed = true;
            if ch == '\t' {
                point.replaced = 1;
                point.spaces_after = past;
            }
        }
        point
    }

    /// Append empty lines until `line` exists.
    fn add_lines_through(&mut self, line: usize) {
        while line >= self.buffer().addressable_line_count() {
            let last = self.buffer().addressable_line_count().saturating_sub(1);
            let dos = self.buffer().has_dos_cr(last);
            let end = self.buffer().line_len(last) - usize::from(dos);
            let line_break = if dos { "\r\n" } else { "\n" };
            self.record_change(Change::insert(last, end, line_break.to_string()));
            self.buffers[self.current_buffer_idx].insert_str(last, end, line_break);
        }
    }
}
