//! Changing indent as Vim's `>`, `<`, `CTRL-T` and `CTRL-D` do: an indent is
//! measured in screen columns while a tab is one character, and the blanks a
//! line already has are kept as far as they fit (:h 'preserveindent').

use super::{Change, Editor, Mode};
use crate::indent::{indent_of_width, indent_width};
use crate::input::Motion;
use crate::screen_column::advance_column;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shift {
    Right,
    Left,
}

impl Editor {
    /// Indent a range of lines by one level.
    pub fn indent_lines(&mut self, start_line: usize, end_line: usize) {
        let column = self.curswant();
        self.shift_lines(start_line, end_line, Shift::Right, 1, column, None);
    }

    /// Dedent a range of lines by one level.
    pub fn dedent_lines(&mut self, start_line: usize, end_line: usize) {
        let column = self.curswant();
        self.shift_lines(start_line, end_line, Shift::Left, 1, column, None);
    }

    /// `>` and `<` over a text object, which starts in column `start_col`.
    pub(super) fn shift_object_lines(
        &mut self,
        (start_line, start_col): (usize, usize),
        end_line: usize,
        shift: Shift,
    ) {
        let column = self.curswant();
        self.shift_lines(start_line, end_line, shift, 1, column, Some(start_col));
    }

    /// Indent with motion (>{motion})
    pub fn indent_motion(&mut self, motion: Motion, count: usize) {
        self.shift_motion(motion, count, Shift::Right);
    }

    /// Dedent with motion (<{motion})
    pub fn dedent_motion(&mut self, motion: Motion, count: usize) {
        self.shift_motion(motion, count, Shift::Left);
    }

    /// Indent current line and count-1 lines below (>> operation)
    pub fn indent_line(&mut self, count: usize) {
        self.shift_counted_lines(count, Shift::Right);
    }

    /// Dedent current line and count-1 lines below (<< operation)
    pub fn dedent_line(&mut self, count: usize) {
        self.shift_counted_lines(count, Shift::Left);
    }

    /// `{Visual}>` and `{Visual}<`, `count` levels at once. Undoing a linewise selection returns to the first column, or
    /// to the cursor's when the cursor was the upper end.
    pub fn shift_visual_lines(&mut self, indent: bool, count: usize) {
        self.dot_repeat.mark_operator();
        if self.mode == Mode::VisualBlock {
            self.shift_visual_block(indent, count);
            return;
        }
        let (start_line, start_col, end_line, _) = self.get_visual_range();
        let column = self.curswant();
        let start_col = match self.mode {
            Mode::VisualLine => self.selected_lines_start_col(),
            _ => start_col,
        };
        let shift = if indent { Shift::Right } else { Shift::Left };
        self.exit_visual_mode();
        self.shift_lines(start_line, end_line, shift, count, column, Some(start_col));
    }

    /// `>` and `<` on a block shift the text at its left edge, and leave the
    /// cursor there on the top line.
    fn shift_visual_block(&mut self, indent: bool, count: usize) {
        let block = self.visual_block();
        let width = self.get_effective_tab_width().max(1).saturating_mul(count);
        let col = self.col_at_screen_column(block.top, block.left);
        self.exit_visual_mode();
        self.cursor.line = block.top;
        self.cursor.col = col;
        self.clamp_cursor();
        self.begin_change();
        self.undo_stack.keep_step();
        self.undo_stack.note_saved_lines(block.top, block.bottom);
        self.save_line_range_for_line_undo(block.top, block.bottom);
        if indent {
            self.indent_block(block, width);
        } else {
            self.dedent_block(block, width);
        }
        self.cursor.col = col;
        self.clamp_cursor();
        self.undo_stack.end_undo_group();
        let end = self.buffer().line_len(block.bottom).saturating_sub(1);
        self.undo_stack
            .set_op_marks((block.top, col), (block.bottom, end));
        self.mark_buffer_modified(self.current_buffer_idx);
        self.expire_curswant();
        self.scroll_to_cursor();
    }

    fn shift_motion(&mut self, motion: Motion, count: usize, shift: Shift) {
        let Some(region) = self.motion_region(motion, count) else {
            return;
        };
        self.dot_repeat.mark_operator();
        // These motions set curswant themselves; the rest keep it.
        let column = match motion {
            Motion::LineEnd | Motion::LastNonBlank => usize::MAX,
            Motion::ToColumn => count.saturating_sub(1),
            Motion::DisplayLineEnd => {
                let end = self.buffer().line_len(self.cursor.line).saturating_sub(1);
                self.screen_cells(self.cursor.line, end).0
            }
            _ => self.curswant(),
        };
        let col = self.cursor.col;
        self.shift_lines(region.start.line, region.end.line, shift, 1, column, None);
        self.keep_start_column(col);
    }

    fn shift_counted_lines(&mut self, count: usize, shift: Shift) {
        let start_line = self.cursor.line;
        let column = self.curswant();
        let end_line = start_line + count.saturating_sub(1);
        let col = self.cursor.col;
        self.shift_lines(start_line, end_line, shift, 1, column, None);
        self.keep_start_column(col);
    }

    /// Shift the lines `count` 'shiftwidth's and put the cursor on the first one
    /// in screen column `column`, which becomes curswant. Empty lines stay
    /// empty. Undo returns to where the operator started: `start_col`, or
    /// `column` on a line the cursor was not on.
    pub(super) fn shift_lines(
        &mut self,
        start_line: usize,
        end_line: usize,
        shift: Shift,
        count: usize,
        column: usize,
        start_col: Option<usize>,
    ) {
        let tab_width = self.get_effective_tab_width().max(1);
        let end_line = end_line.min(self.buffer().len_lines().saturating_sub(1));
        let added = tab_width.saturating_mul(count);

        let selection_col = start_col;
        let start_col = start_col.or_else(|| {
            (start_line != self.cursor.line).then(|| self.col_at_screen_column(start_line, column))
        });
        if let Some(col) = start_col {
            self.cursor.line = start_line;
            self.cursor.col = col;
            self.clamp_cursor();
        }
        self.begin_change();
        self.undo_stack.keep_step();
        self.undo_stack.note_saved_lines(start_line, end_line);
        if let Some(col) = selection_col.filter(|&col| col >= self.buffer().line_len(start_line)) {
            self.undo_stack.anchor_first_change_at(start_line, col);
        }
        self.save_line_range_for_line_undo(start_line, end_line);
        let mut changed = false;
        for line in start_line..=end_line {
            if self.buffer().line_len(line) == 0 {
                continue;
            }
            let indent = self.buffer().get_line_indent(line);
            let width = indent_width(&indent, tab_width);
            let width = match shift {
                Shift::Right => width.saturating_add(added),
                Shift::Left => width.saturating_sub(added),
            };
            let new_indent = indent_of_width(&indent, width, tab_width);
            changed |= self.replace_indent(line, &indent, &new_indent);
        }
        if changed {
            self.list_change_at(start_line);
        }
        self.undo_stack.end_undo_group();
        if changed {
            self.mark_buffer_modified(self.current_buffer_idx);
        }
        self.set_line_op_marks(start_line, end_line);

        self.cursor.line = start_line;
        self.cursor.col = self.col_at_screen_column(start_line, column);
        self.clamp_cursor();
        self.desired_col = None;
        self.scroll_to_cursor();
        self.open_fold_at_cursor();
    }

    /// `'[` and `']` around whole lines, from the first column to the last
    /// character.
    fn set_line_op_marks(&mut self, first: usize, last: usize) {
        let end = self.buffer().line_len(last).saturating_sub(1);
        self.undo_stack.set_op_marks((first, 0), (last, end));
    }

    /// `>` and `<` leave `'[` in the column they were given in.
    fn keep_start_column(&mut self, col: usize) {
        if let Some(((line, _), end)) = self.undo_stack.op_marks() {
            self.undo_stack.set_op_marks((line, col), end);
        }
    }

    /// Replace the blanks starting `line`, leaving the ones both share.
    fn replace_indent(&mut self, line: usize, old: &str, new: &str) -> bool {
        let shared = old
            .chars()
            .zip(new.chars())
            .take_while(|(old, new)| old == new)
            .count();
        let removed: String = old.chars().skip(shared).collect();
        let added: String = new.chars().skip(shared).collect();
        if removed.is_empty() && added.is_empty() {
            return false;
        }
        self.record_change(Change::new(line, shared, removed.clone(), added.clone()));
        self.buffers[self.current_buffer_idx].apply_change(line, shared, &removed, &added);
        true
    }

    /// Insert mode `CTRL-T`: one level more, rounded to 'shiftwidth'.
    pub fn indent_current_line_in_insert_mode(&mut self) {
        self.shift_line_in_insert_mode(Shift::Right);
    }

    /// Insert mode `CTRL-D`: one level less, rounded to 'shiftwidth'.
    pub fn dedent_current_line_in_insert_mode(&mut self) {
        self.shift_line_in_insert_mode(Shift::Left);
    }

    /// The cursor keeps its place in the text after the indent, or its
    /// distance to the text from inside the indent.
    fn shift_line_in_insert_mode(&mut self, shift: Shift) {
        let tab_width = self.get_effective_tab_width().max(1);
        let line = self.cursor.line;
        if line >= self.buffer().len_lines() {
            return;
        }
        let indent = self.buffer().get_line_indent(line);
        let width = indent_width(&indent, tab_width);
        let new_width = match shift {
            Shift::Right => (width / tab_width + 1) * tab_width,
            Shift::Left => width.saturating_sub(1) / tab_width * tab_width,
        };
        if new_width == width {
            return;
        }
        let unused_autoindent = self.has_unused_autoindent();
        let mut new_indent = indent_of_width(&indent, new_width, tab_width);
        let indent_len = indent.chars().count();
        self.cursor.col = if self.cursor.col >= indent_len {
            self.cursor.col - indent_len + new_indent.chars().count()
        } else {
            let distance = width - self.screen_cells(line, self.cursor.col).0;
            let target = new_width.saturating_sub(distance);
            let mut column = 0;
            let mut col = 0;
            for ch in new_indent.chars() {
                let next = advance_column(column, ch, tab_width);
                if next > target {
                    break;
                }
                column = next;
                col += 1;
            }
            // Vim adds spaces to reach a column in the middle of a tab.
            let padding = target - column;
            new_indent.insert_str(col, &" ".repeat(padding));
            col + padding
        };
        self.replace_indent(line, &indent, &new_indent);
        self.note_block_insert_indent(
            line,
            new_indent.chars().count() as isize - indent_len as isize,
        );
        if unused_autoindent {
            self.note_autoindent();
        }
        self.scroll_to_cursor();
    }

    /// Narrow the blanks before the cursor, which are all that precede it, by
    /// `columns`.
    pub(super) fn dedent_before_cursor(&mut self, columns: usize) {
        let tab_width = self.get_effective_tab_width().max(1);
        let before: String = self
            .buffer()
            .line(self.cursor.line)
            .map(|line| line.chars().take(self.cursor.col).collect())
            .unwrap_or_default();
        let width = indent_width(&before, tab_width);
        if columns == 0 || width < columns {
            return;
        }
        let narrowed = indent_of_width(&before, width - columns, tab_width);
        self.replace_indent(self.cursor.line, &before, &narrowed);
        self.cursor.col = narrowed.chars().count();
    }
}
