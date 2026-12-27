//! `{count}v`, `{count}V` and `{count}<C-v>`: the size of the last Visual area
//! an operator took, `count` times (`:h v`).

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::visual_repeat::VisualExtent;
use super::{Cursor, Editor, Mode};
use crate::input::Motion;
use crate::input::motion::last_addressable_line;

/// What an operator makes of the area it is given, which is what its size is
/// remembered as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OperatedArea {
    AsSelected,
    /// `D` and `C`: whole lines, or a block out to the line ends.
    ToLineEnds,
    /// `X`, `Y`, `I` and `A`: whole lines, except of a block.
    LinesUnlessBlock,
    /// `R`: whole lines.
    Lines,
    /// `=` and `!`: remembered as selected, but they work on whole lines.
    WholeLines,
}

impl OperatedArea {
    /// The area a Visual mode operator key takes, if it is one.
    pub(crate) fn of_key(key: KeyEvent) -> Option<Self> {
        if key.code == KeyCode::Delete && key.modifiers == KeyModifiers::NONE {
            return Some(Self::AsSelected);
        }
        let KeyCode::Char(c) = key.code else {
            return None;
        };
        if key.modifiers == KeyModifiers::CONTROL && matches!(c, 'a' | 'x') {
            return Some(Self::AsSelected);
        }
        if !matches!(key.modifiers, KeyModifiers::NONE | KeyModifiers::SHIFT) {
            return None;
        }
        Some(match c {
            'd' | 'x' | 'c' | 's' | 'y' | 'p' | 'P' | 'u' | 'U' | '~' | '>' | '<' | 'J' | ':' => {
                Self::AsSelected
            }
            '=' | '!' => Self::WholeLines,

            'D' | 'C' => Self::ToLineEnds,
            'X' | 'Y' | 'I' | 'A' => Self::LinesUnlessBlock,
            'R' => Self::Lines,
            _ => return None,
        })
    }
}

impl Editor {
    /// Remember the size of the selection an operator is about to take. `.`
    /// redoing a change does not count.
    pub(crate) fn remember_operated_area(&mut self, area: OperatedArea) {
        self.note_selection_kind(area);
        if self.dot_repeat.is_replaying() {
            return;
        }
        let block = self.mode == Mode::VisualBlock;
        let mut extent = self.visual_extent();
        match area {
            OperatedArea::ToLineEnds if block => extent.to_line_end = true,
            OperatedArea::ToLineEnds | OperatedArea::Lines => extent.make_linewise(),
            OperatedArea::LinesUnlessBlock if !block => extent.make_linewise(),
            OperatedArea::LinesUnlessBlock
            | OperatedArea::AsSelected
            | OperatedArea::WholeLines => {}
        }
        self.operated_area = Some(extent);
    }

    /// `v`, `V` or `<C-v>` with a count. With no area to size it by, it selects
    /// `count` characters or lines.
    pub fn enter_counted_visual_mode(&mut self, mode: Mode, count: usize) {
        if let Some(extent) = self.operated_area {
            self.select_counted_extent(extent, count);
            return;
        }
        self.enter_visual_mode();
        self.mode = mode;
        if count > 1 {
            let from = (self.cursor.line, self.cursor.col);
            let motion = if mode == Mode::VisualLine {
                Motion::Down
            } else {
                Motion::Right
            };
            self.apply_motion(motion, count - 1);
            if (self.cursor.line, self.cursor.col) == from {
                self.fail_command();
            }
        }
    }

    /// The cell Vim's cursor is drawn in, which on a tab is its last one.
    fn cursor_cell(&self, line: usize, col: usize) -> usize {
        let (first, past) = self.screen_cells(line, col);
        if self.buffer().char_at(line, col) == Some('\t') {
            past - 1
        } else {
            first
        }
    }

    /// Select `count` times `extent` from the cursor, in the mode it was in, as
    /// far as the buffer reaches.
    fn select_counted_extent(&mut self, extent: VisualExtent, count: usize) {
        let Cursor { line, col } = self.cursor;
        let cell = self.cursor_cell(line, col);
        let mode = extent.mode;
        let characters_in_a_line = mode == Mode::Visual && extent.lines <= 1;
        let end_line = if characters_in_a_line {
            line
        } else {
            line.saturating_add(extent.lines.saturating_mul(count) - 1)
                .min(last_addressable_line(self.buffer()))
        };
        let across = extent.width.saturating_mul(count);

        self.enter_visual_mode();
        self.mode = mode;
        self.cursor.line = end_line;
        if extent.to_line_end {
            self.cursor.col = self.buffer().line_len(end_line);
            self.expire_curswant();
            self.mark_selection_to_line_end();
            return;
        }
        let target = match mode {
            Mode::Visual if extent.lines <= 1 => Some(cell.saturating_add(across) - 1),
            Mode::Visual => Some(extent.width.saturating_sub(1)),
            Mode::VisualBlock => Some(cell.saturating_add(across) - 1),
            _ => None,
        };
        match target {
            Some(target) => {
                self.cursor.col = self.col_at_screen_column(end_line, target);
                self.set_curswant(target);
            }
            None => {
                self.cursor.col = col.min(self.buffer().line_len(end_line));
                self.set_curswant(self.cursor_cell(end_line, self.cursor.col));
            }
        }
        self.scroll_to_cursor();
    }
}
