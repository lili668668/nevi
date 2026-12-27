//! `v`, `V` and `CTRL-V` between an operator and its motion, which force what
//! the motion covers (`:h forced-motion`).

use super::block::RedoneBlock;
use super::operator_motion::{MotionEnds, Region};
use super::text_object::Pos;
use super::visual_count::OperatedArea;
use super::{Cursor, Editor, Mode, VisualSelection, last_addressable_line};
use crate::input::motion::MotionUse;
use crate::input::{Motion, Operator};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForcedMotion {
    /// `v` (`:h o_v`)
    Charwise,
    /// `V` (`:h o_V`)
    Linewise,
    /// `CTRL-V` (`:h o_CTRL-V`)
    Blockwise,
}

impl ForcedMotion {
    /// `v` takes a linewise motion as exclusive and turns the other kind
    /// around, between inclusive and exclusive.
    pub(super) fn apply(self, ends: &mut MotionEnds) {
        match self {
            Self::Charwise => {
                ends.inclusive = !ends.linewise && !ends.inclusive;
                ends.linewise = false;
            }
            Self::Linewise => ends.linewise = true,
            Self::Blockwise => {}
        }
    }
}

/// Whether `op` works on the cells of a block. The others take its lines.
pub(super) fn takes_blocks(op: Operator) -> bool {
    matches!(
        op,
        Operator::Delete
            | Operator::Change
            | Operator::Yank
            | Operator::Indent
            | Operator::Dedent
            | Operator::Case(_)
    )
}

impl Editor {
    /// Run a command whose motion was typed with a forced kind.
    pub(crate) fn with_forced_motion(
        &mut self,
        forced: Option<ForcedMotion>,
        run: impl FnOnce(&mut Self),
    ) {
        let outer = std::mem::replace(&mut self.forced_motion, forced);
        run(self);
        self.forced_motion = outer;
    }

    /// Whether a doubled operator has ends of its own to work from: `V` leaves
    /// it as it was.
    pub(super) fn forces_line_ends(&self) -> bool {
        matches!(
            self.forced_motion,
            Some(ForcedMotion::Charwise | ForcedMotion::Blockwise)
        )
    }

    /// After a yank of an exclusive motion `']` is one column back.
    fn exclude_end_mark(&mut self) {
        let Some((start, (line, col))) = self.undo_stack.op_marks() else {
            return;
        };
        let end = match col.checked_sub(1) {
            Some(_) => (line, self.buffer().col_backward(line, col, 1)),
            None if line > 0 => (line - 1, self.buffer().line_len(line - 1)),
            None => (line, col),
        };
        self.undo_stack.set_op_marks(start, end);
    }

    /// The block with `ends` for corners becomes the Visual area, as in Vim,
    /// where `gv` selects it again.
    fn select_forced_block(&mut self, ends: &MotionEnds) {
        self.visual = VisualSelection::new(ends.from.line, ends.from.col);
        self.cursor = Cursor {
            line: ends.to.line,
            col: ends.to.col,
        };
        self.mode = Mode::VisualBlock;
        self.redone_block = None;
        if ends.to_line_end {
            self.mark_selection_to_line_end();
        } else {
            self.expire_curswant();
        }
    }

    /// The lines of a forced block, for an operator that takes whole lines.
    /// The cursor goes to the top left corner, and `=` then ends in the column
    /// it wanted before the motion.
    pub(super) fn forced_block_lines(&mut self, ends: MotionEnds) -> Region {
        let curswant = self.curswant();
        self.select_forced_block(&ends);
        let block = self.visual_block();
        self.note_selection_kind(OperatedArea::AsSelected);
        self.exit_visual_mode();
        let col = self.col_at_screen_column(block.top, block.left);
        self.move_to(block.top, col);
        self.set_curswant(if ends.to_line_end {
            usize::MAX
        } else {
            curswant
        });
        let right = self.col_at_screen_column(block.bottom, block.right);
        Region {
            start: Pos {
                line: block.top,
                col,
            },
            end: Pos {
                line: block.bottom,
                col: right + usize::from(ends.inclusive),
            },
            linewise: false,
            end_adjusted: false,
        }
    }

    /// `d`, `c`, `y`, `>`, `<` or a case operator on a forced block, as on a
    /// Visual one. `numbered` is set for the motions whose small deletes also
    /// go to `"1` (`:h quote_number`), `columns` when the block is not the one
    /// between the ends.
    pub(super) fn operate_block(
        &mut self,
        op: Operator,
        ends: MotionEnds,
        register: Option<char>,
        numbered: bool,
        columns: Option<(usize, usize)>,
    ) {
        if op != Operator::Yank {
            self.dot_repeat.mark_operator();
        }
        let one_line = ends.from.line == ends.to.line;
        let empty = one_line
            && (self.buffer().line_len(ends.from.line) == 0
                || !ends.inclusive && ends.from == ends.to);
        self.select_forced_block(&ends);
        if let Some((left, right)) = columns {
            self.redone_block = Some(RedoneBlock {
                anchor: Cursor {
                    line: ends.from.line,
                    col: ends.from.col,
                },
                cursor: self.cursor,
                left,
                right,
            });
        }
        self.note_selection_kind(OperatedArea::AsSelected);
        match op {
            Operator::Delete | Operator::Change if empty => {
                self.exit_visual_mode();
                self.move_to(ends.from.line, ends.from.col);
                if op == Operator::Delete {
                    self.keep_undo_step_at(ends.from.line, ends.from.col);
                } else {
                    self.begin_change();
                    self.enter_insert_mode_at_change(ends.from.line, ends.from.col);
                }
            }
            Operator::Delete | Operator::Change => {
                let small_delete =
                    (numbered && one_line).then(|| self.block_register(self.visual_block()));
                if op == Operator::Delete {
                    self.visual_delete(register);
                } else {
                    self.visual_change(register);
                }
                if let Some(content) = small_delete {
                    self.registers.number_small_delete(register, content);
                }
            }
            Operator::Yank => {
                self.visual_yank(register);
                if !ends.inclusive {
                    self.exclude_end_mark();
                }
            }
            Operator::Indent => self.shift_visual_lines(true, 1),
            Operator::Dedent => self.shift_visual_lines(false, 1),
            Operator::Case(case) => self.case_visual(case),
            Operator::AutoIndent
            | Operator::Filter
            | Operator::Comment
            | Operator::Format { .. }
            | Operator::Fold => {}
        }
    }

    /// A doubled operator after `v` or `CTRL-V` runs from the cursor to a
    /// place on the last of its lines (Vim's `nv_lineop`): `y`, `>` and `<`
    /// keep the column, the others go to the first non-blank.
    pub(super) fn operate_forced_lines(
        &mut self,
        op: Operator,
        count: usize,
        register: Option<char>,
    ) {
        let Some(end) = self.cursor_motion_end(
            Motion::LinewiseFirstNonBlank,
            count,
            self.text_rows(),
            MotionUse::Operate,
        ) else {
            self.fail_command();
            return;
        };
        let line = end.line.min(last_addressable_line(self.buffer()));
        let col = match op {
            Operator::Yank | Operator::Indent | Operator::Dedent => self
                .col_at_screen_column(line, self.curswant())
                .min(self.buffer().last_char_col(line)),
            _ => end.col,
        };
        let motion = Motion::Place {
            line,
            col,
            linewise: true,
            inclusive: false,
        };
        self.operate_motion(op, motion, 1, register);
    }
}
