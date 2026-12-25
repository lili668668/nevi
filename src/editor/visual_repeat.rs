//! The size of a Visual selection, which `.` lays out again at the cursor
//! (:h visual-repeat).

use crossterm::event::KeyEvent;

use super::{Cursor, Editor, Mode};
use crate::input::motion::last_addressable_line;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VisualExtent {
    mode: Mode,
    pub(super) lines: usize,
    /// The screen columns of a one-line characterwise selection, the column a
    /// longer one ends on, or the characters across a block.
    width: usize,
    pub(super) to_line_end: bool,
}

impl VisualExtent {
    pub(crate) fn make_linewise(&mut self) {
        self.mode = Mode::VisualLine;
    }
}

impl Editor {
    /// Tell `.` about a key before it runs.
    pub(crate) fn observe_for_repeat(&mut self, key: KeyEvent) {
        let mode = self.mode;
        let pending = self.input_state.has_pending_sequence();
        let version = self.buffer().version();
        let buffer_idx = self.current_buffer_idx;
        if mode.is_visual() && !pending {
            let extent = self.visual_extent();
            self.dot_repeat.start_selection(extent, version, buffer_idx);
        }
        self.dot_repeat
            .observe(mode, pending, version, buffer_idx, key);
    }

    pub(super) fn visual_extent(&self) -> VisualExtent {
        let (start_line, start_col, end_line, end_col) = self.get_visual_range();
        let lines = end_line - start_line + 1;
        let width = match self.mode {
            Mode::Visual => {
                let end = self.screen_span(end_line, end_col).1;
                if lines == 1 {
                    end - self.screen_span(start_line, start_col).0
                } else {
                    end
                }
            }
            Mode::VisualBlock => (end_col - start_col).saturating_add(1),
            _ => 0,
        };
        VisualExtent {
            mode: self.mode,
            lines,
            width,
            to_line_end: self.selection_runs_to_line_end(),
        }
    }

    /// Select `extent` from the cursor, as far as the buffer reaches.
    pub(crate) fn select_visual_extent(&mut self, extent: VisualExtent) {
        let Cursor { line, col } = self.cursor;
        // As in Vim, a block redone after `$` runs to the line ends too.
        let to_line_end = extent.to_line_end
            || extent.mode == Mode::VisualBlock && self.selection_runs_to_line_end();
        let end_line = line
            .saturating_add(extent.lines - 1)
            .min(last_addressable_line(self.buffer()));
        let end_col = match extent.mode {
            Mode::Visual if to_line_end => self.buffer().line_len(end_line),
            Mode::Visual => {
                let from = if extent.lines == 1 {
                    let (first, past) = self.screen_span(line, col);
                    // Vim's cursor on a tab sits in its last cell.
                    if self.buffer().char_at(line, col) == Some('\t') {
                        past - 1
                    } else {
                        first
                    }
                } else {
                    0
                };
                self.col_at_screen_column(end_line, from + extent.width - 1)
            }
            Mode::VisualBlock if !to_line_end => col.saturating_add(extent.width - 1),
            _ => col,
        };

        self.enter_visual_mode();
        self.mode = extent.mode;
        self.cursor = Cursor {
            line: end_line,
            col: end_col,
        };
        self.desired_col = None;
        if to_line_end {
            self.mark_selection_to_line_end();
        }
    }

    /// The screen columns the character at `col` covers, as (first, past the
    /// last). The line break takes one.
    pub(super) fn screen_span(&self, line: usize, col: usize) -> (usize, usize) {
        let mut first = 0;
        for (idx, width) in self.screen_widths(line).enumerate() {
            if idx == col {
                return (first, first + width);
            }
            first += width;
        }
        (first, first + 1)
    }

    /// The column of the character covering screen column `target`, or of the
    /// line break when the line ends before it.
    fn col_at_screen_column(&self, line: usize, target: usize) -> usize {
        let mut past = 0;
        self.screen_widths(line)
            .position(|width| {
                past += width;
                past > target
            })
            .unwrap_or_else(|| self.buffer().line_len(line))
    }

    fn screen_widths(&self, line: usize) -> impl Iterator<Item = usize> + '_ {
        let tab_width = self.get_effective_tab_width();
        let len = self.buffer().line_len(line);
        self.buffer()
            .line(line)
            .into_iter()
            .flat_map(|text| text.chars())
            .take(len)
            .map(move |ch| Self::display_char_width(ch, tab_width))
    }
}
