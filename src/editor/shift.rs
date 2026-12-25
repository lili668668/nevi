//! Changing indent as Vim's `>`, `<`, `CTRL-T` and `CTRL-D` do: an indent is
//! measured in screen columns while a tab is one character, and the blanks a
//! line already has are kept as far as they fit (:h 'preserveindent').

use super::{Change, Editor, Mode, last_addressable_line};
use crate::indent::{advance_column, indent_of_width, indent_width};
use crate::input::Motion;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shift {
    Right,
    Left,
}

impl Editor {
    /// Indent a range of lines by one level.
    pub fn indent_lines(&mut self, start_line: usize, end_line: usize) {
        let column = self.curswant_screen_column();
        self.shift_lines(start_line, end_line, Shift::Right, column, None);
    }

    /// Dedent a range of lines by one level.
    pub fn dedent_lines(&mut self, start_line: usize, end_line: usize) {
        let column = self.curswant_screen_column();
        self.shift_lines(start_line, end_line, Shift::Left, column, None);
    }

    /// `>` and `<` over a text object, which starts in column `start_col`.
    pub(super) fn shift_object_lines(
        &mut self,
        (start_line, start_col): (usize, usize),
        end_line: usize,
        shift: Shift,
    ) {
        let column = self.curswant_screen_column();
        self.shift_lines(start_line, end_line, shift, column, Some(start_col));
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

    /// `{Visual}>` and `{Visual}<`. A block leaves the cursor in its left
    /// column. Undoing a linewise selection returns to the first column, or
    /// to the cursor's when the cursor was the upper end.
    pub fn shift_visual_lines(&mut self, indent: bool) {
        let (start_line, start_col, end_line, _) = self.get_visual_range();
        let (column, start_col) = match self.mode {
            Mode::VisualBlock => {
                let left = self.visual.anchor_col.min(self.cursor.col);
                (self.screen_column_of(self.cursor.line, left), left)
            }
            Mode::VisualLine if self.cursor.line < self.visual.anchor_line => {
                (self.curswant_screen_column(), self.cursor.col)
            }
            _ => (self.curswant_screen_column(), start_col),
        };
        let shift = if indent { Shift::Right } else { Shift::Left };
        self.exit_visual_mode();
        self.shift_lines(start_line, end_line, shift, column, Some(start_col));
    }

    fn shift_motion(&mut self, motion: Motion, count: usize, shift: Shift) {
        let Some((start_line, _, end_line, _)) = self.motion_range(motion, count) else {
            return;
        };
        // These motions set curswant themselves; the rest keep it.
        let column = match motion {
            Motion::LineEnd | Motion::LastNonBlank => usize::MAX,
            Motion::ToColumn => count.saturating_sub(1),
            Motion::DisplayLineEnd => {
                let end = self.buffer().line_len(self.cursor.line).saturating_sub(1);
                self.screen_column_of(self.cursor.line, end)
            }
            _ => self.curswant_screen_column(),
        };
        self.shift_lines(start_line, end_line, shift, column, None);
    }

    /// A count that would go below the last line from the last line fails.
    fn shift_counted_lines(&mut self, count: usize, shift: Shift) {
        let start_line = self.cursor.line;
        if count > 1 && start_line >= last_addressable_line(self.buffer()) {
            return;
        }
        let column = self.curswant_screen_column();
        let end_line = start_line + count.saturating_sub(1);
        self.shift_lines(start_line, end_line, shift, column, None);
    }

    /// Shift the lines one 'shiftwidth' and put the cursor on the first one
    /// in screen column `column`, which becomes curswant. Empty lines stay
    /// empty. Undo returns to where the operator started: `start_col`, or
    /// `column` on a line the cursor was not on.
    fn shift_lines(
        &mut self,
        start_line: usize,
        end_line: usize,
        shift: Shift,
        column: usize,
        start_col: Option<usize>,
    ) {
        let tab_width = self.get_effective_tab_width().max(1);
        let end_line = end_line.min(self.buffer().len_lines().saturating_sub(1));

        let start_col = start_col.or_else(|| {
            (start_line != self.cursor.line)
                .then(|| self.col_covering_screen_column(start_line, column))
        });
        if let Some(col) = start_col {
            self.cursor.line = start_line;
            self.cursor.col = col;
            self.clamp_cursor();
        }
        self.begin_change();
        let mut changed = false;
        for line in start_line..=end_line {
            if self.buffer().line_len(line) == 0 {
                continue;
            }
            let indent = self.buffer().get_line_indent(line);
            let width = indent_width(&indent, tab_width);
            let width = match shift {
                Shift::Right => width + tab_width,
                Shift::Left => width.saturating_sub(tab_width),
            };
            let new_indent = indent_of_width(&indent, width, tab_width);
            changed |= self.replace_indent(line, &indent, &new_indent);
        }
        self.undo_stack
            .end_undo_group(self.cursor.line, self.cursor.col);
        if changed {
            self.mark_buffer_modified(self.current_buffer_idx);
        }

        self.cursor.line = start_line;
        self.cursor.col = self.col_covering_screen_column(start_line, column);
        self.clamp_cursor();
        self.desired_col = None;
        self.scroll_to_cursor();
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
            let distance = width - self.screen_column_of(line, self.cursor.col);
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

    /// Vim's curswant as a screen column. In Normal mode the cursor on a tab
    /// sits in the tab's last cell.
    fn curswant_screen_column(&self) -> usize {
        let curswant = self.curswant();
        if curswant != self.cursor.col {
            return curswant;
        }
        let start = self.screen_column_of(self.cursor.line, self.cursor.col);
        let on_tab = self.buffer().char_at(self.cursor.line, self.cursor.col) == Some('\t');
        let at_selection_start = self.mode.is_visual()
            && (self.cursor.line, self.cursor.col)
                <= (self.visual.anchor_line, self.visual.anchor_col);
        if on_tab && !at_selection_start {
            self.screen_column_of(self.cursor.line, self.cursor.col + 1) - 1
        } else {
            start
        }
    }

    /// The screen column where character `col` of `line` starts, counting
    /// tabs to the next tab stop.
    fn screen_column_of(&self, line: usize, col: usize) -> usize {
        let tab_width = self.get_effective_tab_width().max(1);
        self.buffer().line(line).map_or(0, |text| {
            text.chars()
                .take(col.min(self.buffer().line_len(line)))
                .fold(0, |column, ch| advance_column(column, ch, tab_width))
        })
    }

    /// The character covering screen column `target`, or the line's length
    /// when the line ends before it.
    fn col_covering_screen_column(&self, line: usize, target: usize) -> usize {
        let tab_width = self.get_effective_tab_width().max(1);
        let len = self.buffer().line_len(line);
        let Some(text) = self.buffer().line(line) else {
            return 0;
        };
        let mut column = 0;
        text.chars()
            .take(len)
            .position(|ch| {
                column = advance_column(column, ch, tab_width);
                column > target
            })
            .unwrap_or(len)
    }
}
