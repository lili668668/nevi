//! What an operator covers, following `:h exclusive-linewise` and
//! `:h d-special`, and what the operators do with the range of a motion, a
//! mark or a count of lines.

use super::forced_motion::{ForcedMotion, takes_blocks};
use super::jumps::is_jump_motion;
use super::marks::Marks;
use super::motion_kind::{MotionKind, takes_last_kind};
use super::text_object::{Pos, Walker};
use super::{CaseOperator, Editor, RegisterContent, last_addressable_line};
use crate::input::motion::{MotionUse, change_word_end};
use crate::input::{Motion, Operator};

/// What an operator covers: `start..end`, or those whole lines.
pub(super) struct Region {
    pub start: Pos,
    pub end: Pos,
    pub linewise: bool,
    /// The exclusive end was pulled back from column 0 (`:h exclusive-linewise`).
    pub end_adjusted: bool,
}

/// Where a motion or text object runs, before an operator takes it.
#[derive(Debug, Clone, Copy)]
pub(super) struct MotionEnds {
    pub from: Pos,
    pub to: Pos,
    pub inclusive: bool,
    pub linewise: bool,
    /// The exclusive end stays in column 0.
    pub keep_end: bool,
    /// A forced block runs to the ends of its lines, as after `$`.
    pub to_line_end: bool,
    /// A closed fold that an end is in is taken whole.
    pub covers_folds: bool,
}

impl Walker<'_> {
    /// An exclusive end in column 0 moves to the end of the line above and
    /// becomes inclusive, or takes whole lines when `start` is at or before
    /// the first non-blank. `keep_end` leaves it where it is.
    pub(super) fn operator_region(
        &self,
        start: Pos,
        mut end: Pos,
        mut inclusive: bool,
        mut linewise: bool,
        keep_end: bool,
    ) -> Region {
        let mut end_adjusted = false;
        if !keep_end && !linewise && !inclusive && end.col == 0 && end.line > start.line {
            end_adjusted = true;
            end.line -= 1;
            if start.col <= self.indent(start.line) {
                linewise = true;
            } else {
                end.col = self.len(end.line);
                if end.col > 0 {
                    end.col = self.buf.last_char_col(end.line);
                    inclusive = true;
                }
            }
        }
        if inclusive && end.col < self.len(end.line) {
            end.col = self.buf.char_end(end.line, end.col);
        }
        Region {
            start,
            end,
            linewise,
            end_adjusted,
        }
    }
}

/// What an operator takes `motion` for with 'wrap' off, where `gj` and `gk`
/// are `j` and `k`, linewise, and a counted `g$` goes down like `$` (:h gj).
fn unwrapped(motion: Motion) -> Motion {
    match motion {
        Motion::DisplayLineDown => Motion::Down,
        Motion::DisplayLineUp => Motion::Up,
        Motion::DisplayLineEnd => Motion::LineEnd,
        motion => motion,
    }
}

impl Editor {
    /// The range `motion` gives an operator, or None when the motion fails.
    pub(super) fn motion_region(&mut self, motion: Motion, count: usize) -> Option<Region> {
        let ends = self.motion_ends(motion, count)?;
        Some(self.region_between(ends))
    }

    /// Where `motion` runs under an operator, or None when it fails.
    fn motion_ends(&mut self, motion: Motion, count: usize) -> Option<MotionEnds> {
        let ends = match motion {
            Motion::CommentBlock => Some(self.comment_object_ends()),
            _ => self.ends_of_motion(motion, count),
        };
        self.note_motion_kind(motion);
        match ends {
            None => self.fail_command(),
            Some(_) if is_jump_motion(motion) => self.record_jump(),
            Some(_) => {}
        }
        ends
    }

    /// Where `c` runs. Vim's cw/cW special case (:h cw): on a non-blank, the
    /// change stops at the end of the word rather than including the trailing
    /// whitespace the w motion would cover.
    fn change_ends(&mut self, motion: Motion, count: usize) -> Option<MotionEnds> {
        let word_end = match motion {
            Motion::WordForward | Motion::BigWordForward => change_word_end(
                self.buffer(),
                self.cursor.line,
                self.cursor.col,
                count,
                motion == Motion::BigWordForward,
            ),
            _ => None,
        };
        let Some((line, col)) = word_end else {
            return self.motion_ends(motion, count);
        };
        Some(MotionEnds {
            from: Pos {
                line: self.cursor.line,
                col: self.cursor.col,
            },
            to: Pos { line, col },
            inclusive: true,
            linewise: false,
            keep_end: false,
            to_line_end: self.curswant() == usize::MAX,
            covers_folds: true,
        })
    }

    /// Where `motion` runs, with nothing else done. `go`, `zj` and `zk` take
    /// the kind of the last motion, and a forced kind finds `l` past the end
    /// as an inclusive one on the last character.
    fn ends_of_motion(&self, motion: Motion, count: usize) -> Option<MotionEnds> {
        let cursor = Pos {
            line: self.cursor.line,
            col: self.cursor.col,
        };
        let buffer = self.buffer();
        let (mut target, mut inclusive) = match motion {
            Motion::SearchMatch {
                line,
                col,
                inclusive,
                ..
            }
            | Motion::Place {
                line,
                col,
                inclusive,
                ..
            } => (Pos { line, col }, inclusive),
            // Tree-sitter motions can't be computed by the pure motion_end;
            // this keeps d]m / y[m / c]M working.
            Motion::Method(boundary) => {
                let (line, col) = self.method_motion_target(boundary, count)?;
                (Pos { line, col }, false)
            }
            Motion::DisplayLineMiddle => {
                let col = self
                    .display_middle_col()
                    .min(buffer.last_char_col(cursor.line));
                (Pos { col, ..cursor }, false)
            }
            // Nor has it a viewport, so dH, yM and cL are resolved here.
            Motion::ScreenTop | Motion::ScreenMiddle | Motion::ScreenBottom => {
                let line = self.screen_motion_target_line(motion, count, false);
                let col = cursor.col;
                (Pos { line, col }, false)
            }
            _ => {
                let end =
                    self.cursor_motion_end(motion, count, self.text_rows(), MotionUse::Operate)?;
                let target = Pos {
                    line: end.line,
                    col: end.col,
                };
                (target, end.inclusive)
            }
        };

        let linewise = if takes_last_kind(motion) {
            match self.motion_kind {
                MotionKind::Charwise | MotionKind::Inclusive => false,
                MotionKind::Linewise => true,
                MotionKind::Blockwise { .. } => self.forced_motion != Some(ForcedMotion::Blockwise),
            }
        } else {
            motion.is_linewise()
        };
        if matches!(motion, Motion::NextFold | Motion::PreviousFold) {
            inclusive = self.motion_kind == MotionKind::Inclusive;
        }
        let len = buffer.line_len(target.line);
        if self.forced_motion.is_some() && motion == Motion::Right && target.col >= len {
            target.col = buffer.last_char_col(target.line);
            inclusive = len > 0;
        }

        if linewise {
            // j, k, + and - fail when they cannot move, which cancels the
            // operator (dj on the last line does nothing). G, gg, H, M and
            // L still act on the line they land on (dG on the last line
            // deletes it).
            let fails_in_place = matches!(
                motion,
                Motion::Up
                    | Motion::Down
                    | Motion::NextLineFirstNonBlank
                    | Motion::PrevLineFirstNonBlank
            );
            if fails_in_place && target.line == cursor.line {
                return None;
            }
            target.col = match motion {
                Motion::NextLineFirstNonBlank
                | Motion::PrevLineFirstNonBlank
                | Motion::LinewiseFirstNonBlank
                | Motion::GoToByte
                | Motion::SearchMatch { .. }
                | Motion::Place { .. }
                | Motion::NextMark { .. } => target.col,
                _ => self
                    .col_at_screen_column(target.line, self.curswant())
                    .min(buffer.last_char_col(target.line)),
            };
        }

        let to_line_end = match motion {
            Motion::LineEnd | Motion::BufferEnd(_) | Motion::LastNonBlank => true,
            Motion::ToColumn => false,
            _ => self.curswant() == usize::MAX,
        };
        // Neovim's `CA_NO_ADJ_OP_END`: the line break `<BS>` took stays taken.
        let keep_end = matches!(
            motion,
            Motion::PreviousCharacter {
                takes_line_break: true
            }
        ) && (target.line..cursor.line).any(|line| buffer.line_len(line) > 0);
        Some(MotionEnds {
            from: cursor,
            to: target,
            inclusive,
            linewise,
            keep_end,
            to_line_end,
            covers_folds: true,
        })
    }

    /// What an operator takes between `ends`, after any forced kind.
    pub(super) fn region_between(&mut self, mut ends: MotionEnds) -> Region {
        match self.forced_motion {
            Some(ForcedMotion::Blockwise) => return self.forced_block_lines(ends),
            Some(forced) => forced.apply(&mut ends),
            None => {}
        }
        let (mut start, mut end) = (ends.from.min(ends.to), ends.from.max(ends.to));
        let mut inclusive = ends.inclusive;
        if ends.covers_folds && (ends.linewise || ends.to > ends.from) {
            (start, end, inclusive) = self.cover_folds(start, end, inclusive, ends.linewise);
        }
        let region = Walker::new(self.buffer(), start, None, self.mode).operator_region(
            start,
            end,
            inclusive,
            ends.linewise,
            ends.keep_end,
        );
        if region.linewise {
            self.note_linewise(true);
        } else {
            self.note_characterwise(ends.inclusive || region.end_adjusted);
        }
        region
    }

    /// The last position inside `start..end`, or None if it is empty.
    pub(super) fn region_last(&self, start: Pos, end: Pos) -> Option<(usize, usize)> {
        if end <= start {
            None
        } else if end.col > 0 {
            Some((end.line, end.col - 1))
        } else {
            Some((end.line - 1, self.buffer().line_len(end.line - 1)))
        }
    }

    /// `:h d-special`: deleting all but white space takes the whole lines.
    fn takes_whole_lines_on_delete(&self, region: &Region) -> bool {
        let Region { start, end, .. } = *region;
        if end.line <= start.line {
            return false;
        }
        let blank = |ch: char| ch == ' ' || ch == '\t';
        let buffer = self.buffer();
        let before_start = buffer
            .line(start.line)
            .is_none_or(|line| line.chars().take(start.col).all(blank));
        let after_end = buffer.line(end.line).is_none_or(|line| {
            line.chars()
                .take(buffer.line_len(end.line))
                .skip(end.col)
                .all(blank)
        });
        before_start && after_end
    }

    pub(super) fn move_to(&mut self, line: usize, col: usize) {
        self.cursor.line = line;
        self.cursor.col = col;
        self.clamp_cursor();
        self.scroll_to_cursor();
    }

    /// `d`, `c` or `y` over `region`. `curswant` is the column from before the
    /// command, which a linewise delete goes back to.
    pub(super) fn delete_change_or_yank(
        &mut self,
        op: Operator,
        region: Region,
        register: Option<char>,
        curswant: usize,
    ) {
        let linewise = region.linewise
            || op == Operator::Delete
                && self.forced_motion.is_none()
                && self.takes_whole_lines_on_delete(&region);
        if linewise {
            self.note_linewise(true);
        }
        let Region {
            start,
            end,
            end_adjusted,
            ..
        } = region;
        let lines = end.line - start.line + 1;

        if op != Operator::Yank && self.refuses_write(op, register) {
            if !linewise {
                match op {
                    Operator::Change => self.change_without_deleting(start.line, start.col),
                    _ => self.move_to(start.line, start.col),
                }
            } else if op == Operator::Change {
                let col = self.col_at_screen_column(start.line, curswant);
                self.change_without_deleting(start.line, col);
            } else {
                self.cursor.line = start.line;
                self.move_to_curswant(curswant);
            }
            return;
        }

        match op {
            Operator::Delete if linewise => {
                self.cursor.line = start.line;
                self.cursor.col = start.col;
                self.delete_line(lines, register);
                if end_adjusted {
                    let line = self.cursor.line;
                    let indent = self.text_object_walker(None).indent(line);
                    self.move_to(line, indent);
                } else {
                    self.move_to_curswant(curswant);
                }
            }
            Operator::Change if linewise => {
                self.change_whole_lines(start.line, end.line, start.col, register);
            }
            Operator::Yank if linewise => {
                self.cursor.line = start.line;
                self.yank_line(lines, register);
                self.move_to(start.line, start.col);
                self.expire_curswant();
            }
            Operator::Delete => {
                if let Some(last) = self.region_last(start, end) {
                    self.cursor.line = start.line;
                    self.cursor.col = start.col;
                    self.delete_span((start.line, start.col), last, register);
                    self.registers.keep_unnamed_charwise(register);
                }
                self.move_to(start.line, start.col);
            }
            Operator::Change => {
                self.cursor.line = start.line;
                self.cursor.col = start.col;
                if let Some(last) = self.region_last(start, end) {
                    self.change_span((start.line, start.col), last, register);
                    self.registers.keep_unnamed_charwise(register);
                } else {
                    self.save_line_for_line_undo(start.line);
                    self.begin_change();
                    self.enter_insert_mode_at_change(start.line, start.col);
                }
            }
            Operator::Yank => {
                if let Some(last) = self.region_last(start, end) {
                    self.yank_span((start.line, start.col), last, register);
                    self.registers.keep_unnamed_charwise(register);
                } else {
                    self.registers
                        .yank(register, RegisterContent::Chars(String::new()));
                }
                self.move_to(start.line, start.col);
                self.expire_curswant();
            }
            Operator::Indent
            | Operator::Dedent
            | Operator::AutoIndent
            | Operator::Filter
            | Operator::Case(_)
            | Operator::Comment
            | Operator::Format { .. }
            | Operator::Fold => {}
        }
    }

    /// An operator over the range of a motion. With a forced kind `_` is the
    /// doubled operator under another name, and `g$` without 'wrap' does not
    /// run a block to the line ends as `$` does.
    pub(crate) fn operate_motion(
        &mut self,
        op: Operator,
        motion: Motion,
        count: usize,
        register: Option<char>,
    ) {
        if motion == Motion::LinewiseFirstNonBlank && self.forces_line_ends() {
            self.operate_forced_lines(op, count, register);
            return;
        }
        let typed = motion;
        let motion = if self.settings.editor.wrap {
            motion
        } else {
            unwrapped(motion)
        };
        if self.forced_motion.is_none()
            && takes_last_kind(motion)
            && let kind @ MotionKind::Blockwise { left, right } = self.motion_kind
        {
            if takes_blocks(op) {
                if let Some(ends) = self.motion_ends(motion, count) {
                    self.operate_last_block(op, ends.to, (left, right), register);
                }
            } else {
                self.operate_on_motion(op, motion, count, register);
                self.motion_kind = kind;
            }
            return;
        }
        if self.forced_motion == Some(ForcedMotion::Blockwise) && takes_blocks(op) {
            let ends = match op {
                Operator::Change => self.change_ends(motion, count),
                _ => self.motion_ends(motion, count),
            };
            if let Some(mut ends) = ends {
                ends.to_line_end &= typed != Motion::DisplayLineEnd;
                self.operate_block(op, ends, register, motion.numbers_small_deletes(), None);
            }
            return;
        }
        self.operate_on_motion(op, motion, count, register);
    }

    /// An operator over what a motion covers, block or not.
    fn operate_on_motion(
        &mut self,
        op: Operator,
        motion: Motion,
        count: usize,
        register: Option<char>,
    ) {
        match op {
            Operator::Delete => self.delete_motion(motion, count, register),
            Operator::Change => self.change_motion(motion, count, register),
            Operator::Yank => self.yank_motion(motion, count, register),
            Operator::Indent => self.indent_motion(motion, count),
            Operator::Dedent => self.dedent_motion(motion, count),
            Operator::AutoIndent => self.auto_indent_motion(motion, count),
            Operator::Filter => self.filter_motion(motion, count),
            Operator::Case(case) => self.case_motion(case, motion, count),
            Operator::Comment => self.toggle_comment_motion(motion, count),
            Operator::Format { keep_cursor } => self.format_motion(motion, count, keep_cursor),
            Operator::Fold => self.fold_motion(motion, count),
        }
    }

    /// Vim's `beginline(BL_WHITE)` before a doubled operator: over one line it
    /// starts no further right than the first non-blank.
    fn start_doubled_operator(&mut self, count: usize) {
        if count > 1 {
            return;
        }
        let curswant = self.curswant();
        self.cursor.col = self
            .cursor
            .col
            .min(self.find_first_non_blank(self.cursor.line));
        self.set_curswant(curswant);
    }

    /// A doubled operator starts in the column of curswant when that is left
    /// of the cursor, as after `g-` and `g+`, and `u` comes back there.
    fn start_from_curswant_column(&mut self) {
        let wanted = self.col_at_screen_column(self.cursor.line, self.curswant());
        self.cursor.col = self.cursor.col.min(wanted);
    }

    /// An operator typed twice (`dd`, `>>`, `g??`, `gcc`) takes `count` lines.
    pub(crate) fn operate_lines(&mut self, op: Operator, count: usize, register: Option<char>) {
        self.note_linewise(true);
        if self.line_count_fails(count) {
            self.fail_command();
            return;
        }
        if self.forces_line_ends() {
            self.operate_forced_lines(op, count, register);
            return;
        }
        if !matches!(op, Operator::Yank | Operator::Filter | Operator::Fold) {
            self.dot_repeat.mark_operator();
        }
        let folds = self.closed_folds();
        let count = if folds.is_empty() {
            count
        } else {
            let first = folds.start(self.cursor.line);
            let down = folds.down(
                self.cursor.line,
                count.saturating_sub(1),
                last_addressable_line(self.buffer()),
            );
            self.move_within_fold(first);
            folds.end(down) - first + 1
        };
        if count == 1 {
            self.start_from_curswant_column();
        }
        let given_col = self.cursor.col;
        if matches!(
            op,
            Operator::Case(_) | Operator::Comment | Operator::AutoIndent | Operator::Format { .. }
        ) {
            self.start_doubled_operator(count);
        }
        if matches!(op, Operator::Delete | Operator::Change) && self.refuses_write(op, register) {
            if op == Operator::Change {
                self.start_doubled_operator(count);
                self.change_without_deleting(self.cursor.line, self.cursor.col);
            }
            return;
        }
        match op {
            Operator::Delete => self.delete_line(count, register),
            Operator::Change => self.change_line(count, register),
            Operator::Yank => self.yank_line(count, register),
            Operator::Indent => self.indent_line(count),
            Operator::Dedent => self.dedent_line(count),
            Operator::AutoIndent => self.auto_indent_line(count, given_col),
            Operator::Filter => self.filter_line(count),
            Operator::Case(case) => self.case_lines(case, count),
            Operator::Comment => self.comment_counted_lines(count),
            Operator::Format { keep_cursor } => {
                self.format_counted_lines(count, given_col, keep_cursor)
            }
            Operator::Fold => {
                let last = (self.cursor.line + count - 1).min(last_addressable_line(self.buffer()));
                self.create_fold(self.cursor.line, last);
                self.scroll_to_cursor();
            }
        }
    }

    /// `zf{motion}`.
    fn fold_motion(&mut self, motion: Motion, count: usize) {
        self.folds_mut().set_enabled(true);
        if let Some(region) = self.motion_region(motion, count) {
            self.create_fold(region.start.line, region.end.line);
            self.move_to(region.start.line, region.start.col);
        }
    }

    /// An operator to a mark: `'x` takes whole lines, `` `x `` stops before the
    /// mark. An unset mark fails.
    pub(crate) fn operate_to_mark(
        &mut self,
        op: Operator,
        name: char,
        exact: bool,
        register: Option<char>,
    ) {
        let Some((line, col)) = self.mark_position(name) else {
            self.set_status(format!("Mark '{name}' not set"));
            self.fail_command();
            return;
        };
        let line = line.min(last_addressable_line(self.buffer()));
        let col = if exact {
            let len = self.buffer().line_len(line);
            let col = col.min(if matches!(name, '[' | ']' | '<' | '>') {
                len.saturating_sub(1)
            } else {
                len
            });
            self.buffer().char_start(line, col)
        } else {
            self.find_first_non_blank(line)
        };
        let motion = Motion::SearchMatch {
            line,
            col,
            linewise: !exact,
            inclusive: false,
        };
        self.record_jump();
        self.operate_motion(op, motion, 1, register);
    }

    /// Where the mark `name` is, if it is set in this buffer.
    fn mark_position(&self, name: char) -> Option<(usize, usize)> {
        match name {
            '\'' | '`' => self.previous_context(),
            '.' => self.change_list.latest().map(|loc| (loc.line, loc.col)),
            '^' => self
                .last_insert_position
                .filter(|_| self.last_insert_buffer == Some(self.buffer_key())),
            '[' | ']' | '<' | '>' | '{' | '}' | '(' | ')' => self.special_mark_position(name),
            _ if Marks::is_valid_mark(name) => self
                .marks
                .get(&self.buffer_key(), name)
                .filter(|mark| !name.is_uppercase() || mark.is_in(self.buffer()))
                .map(|mark| (mark.line, mark.col)),
            _ => None,
        }
    }

    /// Delete from cursor to motion target
    pub fn delete_motion(&mut self, motion: Motion, count: usize, register: Option<char>) {
        let curswant = self.curswant();
        let Some(region) = self.motion_region(motion, count) else {
            return;
        };
        self.dot_repeat.mark_operator();
        let small_delete = self
            .region_last(region.start, region.end)
            .filter(|_| motion.numbers_small_deletes() && !region.linewise)
            .map(|(line, col)| self.get_range_text(region.start.line, region.start.col, line, col))
            .filter(|text| !text.contains('\n'));
        let nothing = !region.linewise
            && !matches!(motion, Motion::LineEnd | Motion::DisplayLineEnd)
            && self.region_last(region.start, region.end).is_none();
        if nothing {
            self.keep_undo_step_at(region.start.line, region.start.col);
        }
        self.delete_change_or_yank(Operator::Delete, region, register, curswant);
        self.number_small_delete(register, small_delete);
    }

    /// Change from cursor to motion target (delete + insert mode)
    pub fn change_motion(&mut self, motion: Motion, count: usize, register: Option<char>) {
        let Some(ends) = self.change_ends(motion, count) else {
            return;
        };
        let region = self.region_between(ends);
        let small_delete = self
            .region_last(region.start, region.end)
            .filter(|_| motion.numbers_small_deletes() && !region.linewise)
            .map(|(line, col)| self.get_range_text(region.start.line, region.start.col, line, col))
            .filter(|text| !text.contains('\n'));
        let curswant = self.curswant();
        self.delete_change_or_yank(Operator::Change, region, register, curswant);
        self.number_small_delete(register, small_delete);
    }

    fn number_small_delete(&mut self, register: Option<char>, text: Option<String>) {
        if let Some(text) = text {
            self.registers
                .number_small_delete(register, RegisterContent::Chars(text));
        }
    }

    /// Yank from cursor to motion target
    pub fn yank_motion(&mut self, motion: Motion, count: usize, register: Option<char>) {
        let curswant = self.curswant();
        let Some(region) = self.motion_region(motion, count) else {
            return;
        };
        if motion == Motion::LinewiseFirstNonBlank && region.linewise {
            // Unlike other operators, `y_` leaves the column alone, as `Y` does.
            self.yank_line(region.end.line - region.start.line + 1, register);
        } else {
            self.delete_change_or_yank(Operator::Yank, region, register, curswant);
        }
    }

    /// Case transformation with motion (gu{motion}, gU{motion}, g~{motion})
    pub fn case_motion(&mut self, op: CaseOperator, motion: Motion, count: usize) {
        let Some(Region {
            start,
            end,
            linewise,
            ..
        }) = self.motion_region(motion, count)
        else {
            return;
        };
        self.dot_repeat.mark_operator();
        self.cursor.line = start.line;
        self.cursor.col = start.col;
        self.clamp_cursor();

        if linewise {
            let past_last = self.buffer().line_len_including_newline(end.line);
            self.transform_case(start.line, 0, end.line, past_last.saturating_sub(1), op);
        } else if let Some((line, col)) = self.region_last(start, end) {
            self.transform_case(start.line, start.col, line, col, op);
        } else if start.col == 0 {
            // Neovim's `op_tilde` steps back from an empty range in column 0,
            // and then takes the whole line, or on the first line a character.
            let len = self.buffer().line_len(start.line);
            let last = if start.line == 0 {
                0
            } else {
                len.saturating_sub(1)
            };
            if len > 0 {
                self.transform_case(start.line, 0, start.line, last, op);
            }
        }
        self.move_to(start.line, start.col);
        self.expire_curswant();
    }

    /// `gc{motion}`, which like any operator leaves the cursor on the start of
    /// the range. Neovim's operator does nothing when `']` ends up before `'[`:
    /// an empty range anywhere but the start of the buffer, or an exclusive end
    /// pulled back to column 0 of the line it started on.
    pub fn toggle_comment_motion(&mut self, motion: Motion, count: usize) {
        let Some(Region {
            start,
            end,
            linewise,
            end_adjusted,
        }) = self.motion_region(motion, count)
        else {
            return;
        };
        self.dot_repeat.mark_operator();
        self.move_to(start.line, start.col);
        let ends_before_start = start.line == end.line
            && if linewise {
                end_adjusted && start.col > 0
            } else {
                end <= start && start != Pos::default()
            };
        if !ends_before_start {
            self.toggle_comment_lines(start.line, end.line);
            self.undo_stack
                .set_op_marks((start.line, start.col), (end.line, end.col));
        }
    }

    /// `dd`, `cc`, `yy`, `>>`, `guu` and the like fail when a count would go
    /// below the last line from the last line.
    pub fn line_count_fails(&self, count: usize) -> bool {
        count > 1
            && self.closed_folds().end(self.cursor.line) >= last_addressable_line(self.buffer())
    }
}
