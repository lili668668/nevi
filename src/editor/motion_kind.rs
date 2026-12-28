//! The kind Vim's last motion or operator left (`:h linewise`). `go` takes it
//! as its own, as it sets none, and `zj` and `zk` take whether it was
//! `:h inclusive` too.

use crossterm::event::{KeyCode, KeyEvent};

use super::operator_motion::MotionEnds;
use super::text_object::Pos;
use super::visual_count::OperatedArea;
use super::{Editor, Mode};
use crate::input::{Motion, Operator};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum MotionKind {
    #[default]
    Charwise,
    /// Characterwise, taking the character it ends on.
    Inclusive,
    Linewise,
    /// The screen columns of the block, `right` being `usize::MAX` after `$`.
    Blockwise {
        left: usize,
        right: usize,
    },
}

/// Whether `motion` takes the kind of the one before it.
pub(super) fn takes_last_kind(motion: Motion) -> bool {
    matches!(
        motion,
        Motion::GoToByte | Motion::NextFold | Motion::PreviousFold
    )
}

impl Editor {
    pub(super) fn note_linewise(&mut self, linewise: bool) {
        self.motion_kind = if linewise {
            MotionKind::Linewise
        } else {
            MotionKind::Charwise
        };
    }

    pub(super) fn note_characterwise(&mut self, inclusive: bool) {
        self.motion_kind = if inclusive {
            MotionKind::Inclusive
        } else {
            MotionKind::Charwise
        };
    }

    /// The kind `motion` leaves, whether or not it can move. `zj`, `zk` and
    /// the scrolling commands leave the one before, and `go` only makes a
    /// characterwise one exclusive.
    pub(super) fn note_motion_kind(&mut self, motion: Motion) {
        let linewise = match motion {
            Motion::HalfPageDown | Motion::HalfPageUp | Motion::PageDown | Motion::PageUp => return,
            Motion::GoToByte if self.motion_kind == MotionKind::Inclusive => false,
            motion if takes_last_kind(motion) => return,
            // Without 'wrap' these are `j` and `k` (:h gj).
            Motion::DisplayLineUp | Motion::DisplayLineDown => !self.settings.editor.wrap,
            motion => motion.is_linewise(),
        };
        if linewise {
            self.note_linewise(true);
        } else {
            self.note_characterwise(motion.is_inclusive());
        }
    }

    /// A `[` or `]` command leaves a characterwise kind before it runs, so a
    /// linewise motion among them still has the last word. The ones Neovim maps
    /// to lists, buffers and diagnostics leave it alone.
    pub(crate) fn note_bracket_command(&mut self, prefix: Option<char>, key: KeyEvent) {
        let mapped = matches!(key.code, KeyCode::Char(c) if " qQlLtTaAbBdD#".contains(c));
        if matches!(prefix, Some('[' | ']')) && !mapped {
            self.note_linewise(false);
        }
    }

    /// The kind an operator on the selection leaves.
    pub(super) fn note_selection_kind(&mut self, area: OperatedArea) {
        match self.mode {
            Mode::VisualBlock if area != OperatedArea::Lines => {
                let block = self.visual_block();
                self.motion_kind = MotionKind::Blockwise {
                    left: block.left,
                    right: if area == OperatedArea::ToLineEnds {
                        usize::MAX
                    } else {
                        block.right
                    },
                };
            }
            Mode::VisualLine => self.note_linewise(true),
            _ if area == OperatedArea::AsSelected => self.note_characterwise(true),
            _ => self.note_linewise(true),
        }
    }

    /// An operator that `go`, `zj` or `zk` gave a block, from the cursor to
    /// the line of `target`, between the columns of the last block. Only `d`
    /// and `c` leave the cursor in the block; the others put it at the first
    /// of the cursor and `target`.
    pub(super) fn operate_last_block(
        &mut self,
        op: Operator,
        target: Pos,
        (left, right): (usize, usize),
        register: Option<char>,
    ) {
        let first = target.min(Pos {
            line: self.cursor.line,
            col: self.cursor.col,
        });
        let from = Pos {
            line: self.cursor.line,
            col: self.col_at_screen_column(self.cursor.line, left),
        };
        let to = Pos {
            line: target.line,
            col: self.col_at_screen_column(target.line, right),
        };
        let ends = MotionEnds {
            from,
            to,
            inclusive: true,
            linewise: false,
            keep_end: false,
            to_line_end: right == usize::MAX,
            covers_folds: true,
        };
        self.operate_block(op, ends, register, false, Some((left, right)));
        if !matches!(op, Operator::Delete | Operator::Change) {
            self.move_to(first.line, first.col);
            self.expire_curswant();
        }
    }
}
