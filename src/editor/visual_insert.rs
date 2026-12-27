//! `I` and `A` on a characterwise or linewise selection. Vim runs both as
//! linewise operators that type in one place (:h v_b_I).

use super::{Cursor, Editor, VisualExtent};
use crate::input::motion::last_addressable_line;

/// What `.` needs to type again as `I` or `A` did.
#[derive(Debug, Clone, Copy)]
pub struct VisualInsert {
    append: bool,
    /// `A` types after the last character, unless the selection ended in the
    /// first screen cell of its line.
    past_last_char: bool,
    count: usize,
}

impl Editor {
    /// `I` types at the start of the selection and `A` after its end. As a
    /// linewise operator it takes the anchor's line from column 0, so only
    /// the cursor's column counts.
    pub(crate) fn visual_insert(&mut self, append: bool, count: usize) {
        if self.reject_read_only_edit() {
            self.exit_visual_mode();
            return;
        }
        let anchor = (self.visual.anchor_line, 0);
        let cursor = (self.cursor.line, self.cursor.col);
        let (start, end) = (anchor.min(cursor), anchor.max(cursor));
        let insert = VisualInsert {
            append,
            past_last_char: self.screen_cells(end.0, end.1).1 > 1,
            count,
        };
        let to_line_end = self.selection_runs_to_line_end();
        let extent = self.visual_extent();
        self.dot_repeat.redo_as_insert(extent, insert);
        self.exit_visual_mode();
        self.type_beside(insert, start, end, to_line_end);
        self.keep_restart_through_insert();
    }

    /// `.` after `I` or `A`: the selection is as many lines from the cursor,
    /// ending in the cursor's byte column, or at the line end after `$`.
    pub(crate) fn repeat_visual_insert(&mut self, extent: VisualExtent, insert: VisualInsert) {
        let Cursor { line, col } = self.cursor;
        let end_line = line
            .saturating_add(extent.lines - 1)
            .min(last_addressable_line(self.buffer()));
        let end_col = if extent.to_line_end {
            usize::MAX
        } else {
            self.col_at_byte_of(line, col, end_line)
        };
        self.type_beside(insert, (line, col), (end_line, end_col), extent.to_line_end);
    }

    /// The column on `target` that starts at or covers the byte where `col`
    /// starts on `line`.
    fn col_at_byte_of(&self, line: usize, col: usize, target: usize) -> usize {
        let text = |line| {
            self.buffer()
                .line(line)
                .map(String::from)
                .unwrap_or_default()
        };
        let byte = Self::char_to_byte_idx(&text(line), col);
        let col = text(target)
            .char_indices()
            .take_while(|&(start, _)| start <= byte)
            .count()
            .saturating_sub(1);
        self.buffer().char_start(target, col)
    }

    /// Start typing beside the selection from `start` to `end`. After `$`,
    /// `A` types in front of the last character.
    fn type_beside(
        &mut self,
        insert: VisualInsert,
        start: (usize, usize),
        end: (usize, usize),
        to_line_end: bool,
    ) {
        let (line, col) = if insert.append {
            let buffer = self.buffer();
            let last = buffer.char_start(end.0, end.1.min(buffer.last_char_col(end.0)));
            let past = insert.past_last_char && !to_line_end;
            (
                end.0,
                if past {
                    buffer.char_end(end.0, last)
                } else {
                    last
                },
            )
        } else {
            (start.0, start.1.min(self.buffer().line_len(start.0)))
        };
        self.cursor = Cursor { line, col };
        self.enter_insert_mode();
        self.undo_stack
            .anchor_first_change_at(self.cursor.line, self.cursor.col);
        self.set_insert_repeat_count(insert.count);
        self.scroll_to_cursor();
    }
}
