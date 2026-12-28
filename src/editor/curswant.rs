//! The screen column of the cursor and Vim's curswant, the screen column
//! vertical motions aim for (`:h curswant`). `usize::MAX` stands for the end of
//! each line, as `$` leaves it.

use super::{Cursor, DesiredCol, Editor, Mode};
use crate::input::Motion;
use crate::input::motion::{MotionEnd, MotionUse, match_pairs, motion_end};
use crate::screen_column;

impl Editor {
    /// The characters of `line` without its line break.
    pub(crate) fn text_chars(&self, line: usize) -> impl Iterator<Item = char> + '_ {
        let buffer = self.buffer();
        let len = buffer.line_len(line);
        buffer
            .line(line)
            .into_iter()
            .flat_map(|text| text.chars())
            .take(len)
    }

    /// The screen columns `start..end` of the character at `col`.
    pub(crate) fn screen_cells(&self, line: usize, col: usize) -> (usize, usize) {
        screen_column::cells_of(self.text_chars(line), col, self.get_effective_tab_width())
    }

    /// The character covering screen column `column`, or the line's length
    /// when the line ends before it.
    pub(crate) fn col_at_screen_column(&self, line: usize, column: usize) -> usize {
        let tab_width = self.get_effective_tab_width();
        screen_column::char_at_column(self.text_chars(line), column, tab_width)
            .unwrap_or_else(|| self.buffer().line_len(line))
    }

    /// The screen column the cursor is shown in (Vim's `virtcol`).
    pub(crate) fn cursor_screen_column(&self) -> usize {
        let Cursor { line, col } = self.cursor;
        self.screen_cells(line, col).0 + self.cursor_cell_in_char()
    }

    /// Which cell of its character the cursor is on. On a tab that is the last
    /// one, except while typing and on the first end of a Visual selection.
    /// Only the text back to the previous tab is read, for drawing.
    pub(crate) fn cursor_cell_in_char(&self) -> usize {
        let Cursor { line, col } = self.cursor;
        let typing = matches!(self.mode, Mode::Insert | Mode::Replace);
        let first_end = self.selection_mode().is_visual()
            && (line, col) <= (self.visual.anchor_line, self.visual.anchor_col);
        if typing || first_end || self.buffer().char_at(line, col) != Some('\t') {
            return 0;
        }
        let tab_width = self.get_effective_tab_width();
        self.buffer().line(line).map_or(0, |text| {
            let column = screen_column::tab_phase(text, col, tab_width);
            screen_column::char_width('\t', column, tab_width) - 1
        })
    }

    /// The column vertical motions aim for. Taken anew in a closed fold it is
    /// the first one, where Vim shows the cursor of a folded line.
    pub(super) fn curswant(&self) -> usize {
        match self.desired_col {
            Some(desired)
                if desired.at == self.cursor
                    && desired.buffer_idx == self.current_buffer_idx
                    && desired.buffer_version
                        == self.buffers[self.current_buffer_idx].version() =>
            {
                desired.goal
            }
            _ if self.closed_folds().containing(self.cursor.line).is_some() => 0,
            _ => self.cursor_screen_column(),
        }
    }

    /// Snapshot the state a sticky column ([`DesiredCol`]) is valid for.
    pub(super) fn desired_col_record(&self, goal: usize) -> DesiredCol {
        DesiredCol {
            goal,
            at: self.cursor,
            buffer_idx: self.current_buffer_idx,
            buffer_version: self.buffers[self.current_buffer_idx].version(),
        }
    }

    pub(super) fn set_curswant(&mut self, goal: usize) {
        self.desired_col = Some(self.desired_col_record(goal));
    }

    /// Take curswant from wherever the cursor is when it is next needed, as
    /// Vim does after an operator (`w_set_curswant`).
    pub(super) fn expire_curswant(&mut self) {
        self.desired_col = None;
    }

    /// Put the cursor on `curswant`, as far as its line reaches. A cursor left
    /// below the last line by a delete moves up first.
    pub(super) fn restore_curswant(&mut self, curswant: usize) {
        self.clamp_cursor();
        self.cursor.col = self.col_at_screen_column(self.cursor.line, curswant);
        self.clamp_cursor();
        self.set_curswant(curswant);
        self.scroll_to_cursor();
    }

    /// Where a linewise delete leaves the cursor: on `curswant`, which is then
    /// taken from the character it landed on.
    pub(super) fn move_to_curswant(&mut self, curswant: usize) {
        self.restore_curswant(curswant);
        self.expire_curswant();
    }

    /// The cursor and curswant before a page motion, which keeps the latter
    /// (`:h 'startofline'`).
    pub(super) fn curswant_kept_through(&self, motion: Motion) -> Option<(Cursor, usize)> {
        let pages = matches!(
            motion,
            Motion::HalfPageDown | Motion::HalfPageUp | Motion::PageDown | Motion::PageUp
        );
        pages.then(|| (self.cursor, self.curswant()))
    }

    /// Go back to `curswant` after a page motion. A motion that stayed on its
    /// line failed in Vim, which leaves the column alone.
    pub(super) fn keep_curswant(&mut self, (from, curswant): (Cursor, usize)) {
        self.cursor.col = if self.cursor.line == from.line {
            from.col
        } else {
            self.col_at_screen_column(self.cursor.line, curswant)
        };
        self.finish_page_scroll();
        self.set_curswant(curswant);
    }

    /// `<Up>` and `<Down>` in Insert and Replace mode. False on the first or
    /// last line.
    pub(crate) fn move_line_while_typing(&mut self, down: bool) -> bool {
        let folds = self.closed_folds();
        let line = if down {
            Some(folds.end(self.cursor.line) + 1)
                .filter(|&line| line < self.buffer().addressable_line_count())
        } else {
            folds.start(self.cursor.line).checked_sub(1)
        };
        let Some(line) = line else {
            return false;
        };
        let curswant = self.curswant();
        self.cursor.line = line;
        self.restore_curswant(curswant);
        true
    }

    /// [`motion_end`] from the cursor, including `|` and `gM`, whose targets
    /// are screen columns. A `gM` count of 2 to 100 is a percentage; Vim also
    /// reads 1 as one, which cannot be told from no count here.
    pub(super) fn cursor_motion_end(
        &self,
        motion: Motion,
        count: usize,
        text_rows: usize,
        motion_use: MotionUse,
    ) -> Option<MotionEnd> {
        let Cursor { line, col } = self.cursor;
        let column = match motion {
            Motion::NextFold | Motion::PreviousFold | Motion::FoldStart | Motion::FoldEnd => {
                return self
                    .fold_motion_target(motion, count)
                    .map(|line| MotionEnd {
                        line,
                        col: 0,
                        inclusive: false,
                        fails: false,
                    });
            }
            Motion::NextMark { forward, linewise } => {
                return Some(self.next_mark_end(forward, linewise, count));
            }
            Motion::ToColumn => count.saturating_sub(1),
            Motion::MiddleOfLine => {
                let tab_width = self.get_effective_tab_width();
                let width = screen_column::column_after(0, self.text_chars(line), tab_width);
                if (2..=100).contains(&count) {
                    width * count / 100
                } else {
                    width / 2
                }
            }
            _ => {
                return motion_end(
                    self.buffer(),
                    motion,
                    line,
                    col,
                    count,
                    text_rows,
                    motion_use,
                    &self.closed_folds(),
                    match_pairs(self.syntax.language_name()),
                );
            }
        };
        let last = self.buffer().last_char_col(line);
        Some(MotionEnd {
            line,
            col: self.col_at_screen_column(line, column).min(last),
            inclusive: false,
            fails: false,
        })
    }
}
