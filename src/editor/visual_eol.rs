//! Visual mode past the end of a line. The cursor may rest one past the last
//! character, which selects the line break, and after `$` the selection stays
//! at the end of every line it covers (:h v_$, :h v_b_D).

use super::{Cursor, Editor, Mode};
use crate::input::Motion;
use crate::input::motion::{apply_motion, last_addressable_line, starts_word};

impl Editor {
    /// Whether `$` is still in effect (Vim's curswant at MAXCOL), so vertical
    /// motions stay at the end of each line and a block takes every line to
    /// its own end.
    pub fn selection_runs_to_line_end(&self) -> bool {
        // A search preview moves the cursor without ending `$`.
        let at = match self.search.origin {
            Some(origin) if self.mode == Mode::Search => Cursor {
                line: origin.line,
                col: origin.col,
            },
            _ => self.cursor,
        };
        self.desired_col.is_some_and(|desired| {
            desired.goal == usize::MAX
                && desired.at == at
                && desired.buffer_idx == self.current_buffer_idx
                && desired.buffer_version == self.buffers[self.current_buffer_idx].version()
        })
    }

    /// Put `$` into effect with the cursor where it is. A block's left edge
    /// stays the smaller of the anchor and cursor columns.
    pub fn mark_selection_to_line_end(&mut self) {
        self.desired_col = Some(self.desired_col_record(usize::MAX));
    }

    /// Vim takes curswant from the column the cursor was just put on, which
    /// drops `$`.
    pub fn reset_curswant_to_cursor(&mut self) {
        self.desired_col = Some(self.desired_col_record(self.cursor.col));
    }

    /// `$` in Visual mode: the cursor goes one past the last character.
    pub fn extend_selection_to_line_end(&mut self) {
        self.cursor.col = self.buffer().line_len(self.cursor.line);
        self.mark_selection_to_line_end();
        self.scroll_to_cursor();
    }

    /// The block as (top, left, bottom, right); `right` is `usize::MAX` when
    /// it runs to each line's end.
    pub fn visual_block_range(&self) -> (usize, usize, usize, usize) {
        let (top, left, bottom, right) = self
            .visual
            .get_block_range(self.cursor.line, self.cursor.col);
        let right = if self.selection_runs_to_line_end() {
            usize::MAX
        } else {
            right
        };
        (top, left, bottom, right)
    }

    /// The Visual-mode motions that differ from the plain ones by reaching
    /// past the end. Returns false for motions left to the caller.
    pub(super) fn apply_visual_line_motion(&mut self, motion: Motion, count: usize) -> bool {
        match motion {
            Motion::LineEnd => {
                let last = last_addressable_line(self.buffer());
                if count <= 1 || self.cursor.line < last {
                    let down = count.saturating_sub(1);
                    self.cursor.line = self.cursor.line.saturating_add(down).min(last);
                    self.extend_selection_to_line_end();
                }
                true
            }
            Motion::Right => {
                let line_len = self.buffer().line_len(self.cursor.line);
                let col = self.cursor.col.saturating_add(count.max(1)).min(line_len);
                // A motion that cannot move leaves `$` in effect.
                if col != self.cursor.col {
                    self.cursor.col = col;
                    self.desired_col = Some(self.desired_col_record(col));
                    self.scroll_to_cursor();
                }
                true
            }
            Motion::Left => self.cursor.col == 0,
            Motion::Up => self.cursor.line == 0,
            Motion::Down => self.cursor.line == last_addressable_line(self.buffer()),
            Motion::ToColumn => {
                let line_len = self.buffer().line_len(self.cursor.line);
                self.restore_curswant(count.saturating_sub(1).min(line_len));
                true
            }
            Motion::WordForward | Motion::BigWordForward => {
                self.move_visual_word_forward(motion, count);
                true
            }
            _ => false,
        }
    }

    /// `w`/`W`, which with no further word run past the buffer's last
    /// character instead of stopping on it.
    fn move_visual_word_forward(&mut self, motion: Motion, count: usize) {
        let big_word = motion == Motion::BigWordForward;
        let rows = self.active_pane_text_rows();
        for _ in 0..count.max(1) {
            let from = (self.cursor.line, self.cursor.col);
            let Some((line, mut col)) =
                apply_motion(self.buffer(), motion, from.0, from.1, 1, rows)
            else {
                break;
            };
            let buffer = self.buffer();
            if line == last_addressable_line(buffer)
                && col + 1 == buffer.line_len(line)
                && (from >= (line, col) || !starts_word(buffer, line, col, big_word))
            {
                col += 1;
            }
            if (line, col) == from {
                break;
            }
            (self.cursor.line, self.cursor.col) = (line, col);
        }
        self.clamp_cursor();
        self.desired_col = Some(self.desired_col_record(self.cursor.col));
        self.scroll_to_cursor();
    }

    /// The cursor and curswant before a Visual page motion, which keeps the
    /// latter (:h 'startofline').
    pub(super) fn curswant_kept_through(&self, motion: Motion) -> Option<(Cursor, usize)> {
        let pages = matches!(
            motion,
            Motion::HalfPageDown | Motion::HalfPageUp | Motion::PageDown | Motion::PageUp
        );
        (pages && self.mode.is_visual()).then(|| (self.cursor, self.curswant()))
    }

    /// Go back to `curswant` after a page motion: at or past the line's length
    /// it lands after the last character. A motion that stayed on its line
    /// failed in Vim, which leaves the column alone.
    pub(super) fn keep_curswant(&mut self, (from, curswant): (Cursor, usize)) {
        self.restore_curswant(curswant);
        if self.cursor.line == from.line {
            self.cursor.col = from.col;
            self.desired_col = Some(self.desired_col_record(curswant));
        }
    }

    /// Put the cursor on `curswant`, as far as its line reaches.
    pub(super) fn restore_curswant(&mut self, curswant: usize) {
        self.cursor.col = curswant;
        self.clamp_cursor();
        self.desired_col = Some(self.desired_col_record(curswant));
        self.scroll_to_cursor();
    }

    /// The newline ending the file cannot be selected, so a characterwise
    /// selection of just an empty last line holds nothing.
    pub(super) fn selects_only_final_newline(&self) -> bool {
        if self.mode != Mode::Visual {
            return false;
        }
        let (start_line, _, end_line, _) = self.get_visual_range();
        start_line == end_line
            && end_line == last_addressable_line(self.buffer())
            && self.buffer().line_len(end_line) == 0
    }

    /// `{Visual}>` and `{Visual}<`.
    pub fn shift_visual_lines(&mut self, indent: bool) {
        let to_line_end = self.selection_runs_to_line_end();
        let block_left =
            (self.mode == Mode::VisualBlock).then(|| self.visual.anchor_col.min(self.cursor.col));
        let (start_line, _, end_line, _) = self.get_visual_range();
        if indent {
            self.indent_lines(start_line, end_line);
        } else {
            self.dedent_lines(start_line, end_line);
        }
        self.enter_normal_mode();
        // After `$`, Vim lands at the end of the first line, not on its first
        // non-blank.
        if to_line_end {
            self.cursor.col = block_left.unwrap_or(usize::MAX);
            self.clamp_cursor();
        }
    }
}
