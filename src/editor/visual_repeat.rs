//! The size of a Visual selection, which `.` lays out again at the cursor
//! (:h visual-repeat).

use crossterm::event::KeyEvent;

use super::block::RedoneBlock;
use super::{Cursor, Editor, Mode};
use crate::input::motion::last_addressable_line;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VisualExtent {
    pub(super) mode: Mode,
    pub(super) lines: usize,
    /// The screen columns of a one-line characterwise selection, the column a
    /// longer one ends on, or the cells across a block.
    pub(super) width: usize,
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
        // A prompt that an operator waits for is part of the change.
        let operator_search = self.mode == Mode::Search && self.search.operand.is_some()
            || self.mode == Mode::Command && self.command_line.filter_prompt;
        let mode = if operator_search {
            Mode::Normal
        } else {
            self.mode
        };
        let pending = operator_search || self.input_state.has_pending_sequence();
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
                let end = self.screen_cells(end_line, end_col).1;
                if lines == 1 {
                    end - self.screen_cells(start_line, start_col).0
                } else {
                    end
                }
            }
            Mode::VisualBlock => self.block_width(self.visual_block()),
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
                    let (first, past) = self.screen_cells(line, col);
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
            Mode::VisualBlock => {
                let right = self.screen_cells(line, col).0 + extent.width - 1;
                self.col_at_screen_column(end_line, right)
            }
            _ => col,
        };
        let redone = (extent.mode == Mode::VisualBlock).then(|| {
            let left = self.screen_cells(line, col).0;
            RedoneBlock {
                anchor: Cursor { line, col },
                cursor: Cursor {
                    line: end_line,
                    col: end_col,
                },
                left,
                right: left + extent.width - 1,
            }
        });

        self.enter_visual_mode();
        self.mode = extent.mode;
        self.cursor = Cursor {
            line: end_line,
            col: end_col,
        };
        self.redone_block = redone;
        self.redone_lines_col = (extent.mode != Mode::VisualBlock).then_some(col);
        self.expire_curswant();
        if to_line_end {
            self.mark_selection_to_line_end();
        }
    }
}
