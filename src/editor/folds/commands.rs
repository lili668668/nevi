//! What the fold keys and commands do to the editor.

use super::FoldShift;
use super::view::ClosedFolds;
use super::window::WindowFolds;
use crate::editor::text_object::Pos;
use crate::editor::{Editor, LineRange, MarkedLines, Mode, Pane, last_addressable_line};
use crate::ex::ExError;
use crate::input::Motion;

/// The `z` keys that open, close, delete and recompute folds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldCommand {
    /// `zo`
    Open,
    /// `zO`
    OpenRecursive,
    /// `zc`
    Close,
    /// `zC`
    CloseRecursive,
    /// `za`
    Toggle,
    /// `zA`
    ToggleRecursive,
    /// `zd`
    Delete,
    /// `zD`
    DeleteRecursive,
    /// `zE`
    DeleteAll,
    /// `zv`
    View,
    /// `zx`
    Update,
    /// `zX`
    Reapply,
    /// `zm`
    More,
    /// `zM`
    CloseAll,
    /// `zr`
    Less,
    /// `zR`
    OpenAll,
    /// `zn`
    Disable,
    /// `zN`
    Enable,
    /// `zi`
    Invert,
}

const NO_FOLD: &str = "E490: No fold found";

/// Whether a typed `motion` that lands in a closed fold opens it, by the
/// "block", "hor" and "percent" items of 'foldopen'.
pub(crate) fn motion_opens_folds(motion: Motion, changed_line: bool) -> bool {
    use Motion::*;
    match motion {
        Left
        | Right
        | LineStart
        | FirstNonBlank
        | LineEnd
        | FindChar(_)
        | FindCharBack(_)
        | TillChar(_)
        | TillCharBack(_)
        | RepeatTillChar(_)
        | RepeatTillCharBack(_)
        | WordForward
        | WordBackward
        | WordEnd
        | BigWordForward
        | BigWordBackward
        | BigWordEnd
        | NextCharacter
        | PreviousCharacter { .. }
        | BufferEnd(_)
        | NextMark { .. } => true,
        ParagraphForward | ParagraphBackward | SentenceForward | SentenceBackward
        | SectionForward | SectionBackward | SectionEndForward | SectionEndBackward
        | UnmatchedOpenBrace | UnmatchedCloseBrace | UnmatchedOpenParen | UnmatchedCloseParen
        | Method(_) => true,
        MatchingBracket | GotoPercent(_) => changed_line,
        _ => false,
    }
}

/// A view given in rows while paging arithmetic runs on it.
pub(crate) struct RowView {
    folds: ClosedFolds,
    cursor_line: usize,
    /// The last row of the buffer.
    pub(crate) last: usize,
}

/// The state a key press started from.
pub(crate) struct BeforeKey {
    typing: bool,
    visual: bool,
    one_command: bool,
    version: u64,
    line: usize,
    lines: usize,
}

impl Editor {
    /// Turn the view and cursor line into rows, which paging counts in.
    pub(crate) fn view_in_rows(&mut self) -> RowView {
        let folds = self.closed_folds();
        let view = RowView {
            cursor_line: self.cursor.line,
            last: folds.row_of(last_addressable_line(self.buffer())),
            folds,
        };
        self.viewport_offset = view.folds.row_of(self.viewport_offset);
        self.cursor.line = view.folds.row_of(self.cursor.line);
        view
    }

    /// Back to lines. A cursor whose row did not change keeps its line.
    pub(crate) fn view_from_rows(&mut self, view: RowView) {
        self.viewport_offset = view.folds.line_at_row(self.viewport_offset);
        self.cursor.line = if view.folds.row_of(view.cursor_line) == self.cursor.line {
            view.cursor_line
        } else {
            view.folds.line_at_row(self.cursor.line)
        };
    }

    fn window_id(&self) -> u64 {
        self.panes.get(self.active_pane).map_or(0, |pane| pane.id)
    }

    /// The closed folds of the active window.
    pub(crate) fn closed_folds(&self) -> ClosedFolds {
        self.buffers[self.current_buffer_idx]
            .folds
            .get(self.window_id())
            .map(|folds| folds.closed().clone())
            .unwrap_or_default()
    }

    /// The closed folds `pane` shows.
    pub(crate) fn pane_closed_folds(&self, pane: &Pane) -> ClosedFolds {
        self.buffers
            .get(pane.buffer_idx)
            .and_then(|buffer| buffer.folds.get(pane.id))
            .map(|folds| folds.closed().clone())
            .unwrap_or_default()
    }

    pub(crate) fn window_folds(&self) -> Option<&WindowFolds> {
        self.buffers[self.current_buffer_idx]
            .folds
            .get(self.window_id())
    }

    /// The active window's folds, about to change.
    pub(crate) fn folds_mut(&mut self) -> &mut WindowFolds {
        self.set_curswant(self.curswant());
        self.own_folds()
    }

    /// As [`Editor::folds_mut`] for folds that only open, after which the
    /// column is still to be taken from the cursor.
    fn own_folds(&mut self) -> &mut WindowFolds {
        let window = self.window_id();
        let buffer_idx = self.current_buffer_idx;
        let mut showing: Vec<u64> = self
            .panes
            .iter()
            .filter(|pane| pane.buffer_idx == buffer_idx)
            .map(|pane| pane.id)
            .collect();
        if !showing.contains(&window) {
            showing.push(window);
        }
        self.render_damage.mark_full();
        let store = &mut self.buffers[buffer_idx].folds;
        store.settle(&showing);
        store.own_mut(window)
    }

    /// Whether commands come from the keyboard, which 'foldopen' asks for.
    fn keys_are_typed(&self) -> bool {
        !self.replay.playing() && !self.remap.replaying() && !self.dot_repeat.is_replaying()
    }

    /// `zv`: open the folds that hide the cursor line.
    pub(crate) fn reveal_cursor_line(&mut self) {
        let line = self.cursor.line;
        if self.closed_folds().containing(line).is_some() {
            self.own_folds().reveal(line);
            self.scroll_to_cursor();
        }
    }

    /// 'foldopen': a typed command of one of its kinds ended in a closed fold.
    pub(crate) fn open_fold_at_cursor(&mut self) {
        if self.keys_are_typed() {
            self.reveal_cursor_line();
        }
    }

    /// Vim's `foldAdjustVisual`: Visual mode started in a closed fold takes
    /// all of it.
    fn fit_new_selection_to_fold(&mut self) {
        let start = (self.visual.anchor_line, self.visual.anchor_col);
        if !self.mode.is_visual() || start != (self.cursor.line, self.cursor.col) {
            return;
        }
        if let Some((first, last)) = self.closed_folds().containing(start.0) {
            let curswant = self.curswant();
            (self.visual.anchor_line, self.visual.anchor_col) = (first, 0);
            (self.cursor.line, self.cursor.col) = (last, self.buffer().line_len(last));
            self.set_curswant(curswant);
        }
    }

    /// Vim's fold adjustment of an operator's range `start..end`: a closed
    /// fold is taken whole. It is for linewise ranges and characterwise ones
    /// that go forward; a characterwise motion going back stops where it
    /// says.
    pub(crate) fn cover_folds(
        &self,
        mut start: Pos,
        mut end: Pos,
        mut inclusive: bool,
        linewise: bool,
    ) -> (Pos, Pos, bool) {
        let folds = self.closed_folds();
        if folds.is_empty() {
            return (start, end, inclusive);
        }
        if linewise {
            if let Some((first, _)) = folds.containing(start.line) {
                start.line = first;
            }
            if let Some((_, last)) = folds.containing(end.line) {
                end.line = last;
            }
            return (start, end, inclusive);
        }
        if let Some((first, _)) = folds.containing(start.line) {
            start = Pos {
                line: first,
                col: 0,
            };
        }
        if (end.col > 0 || inclusive)
            && let Some((_, last)) = folds.containing(end.line)
        {
            end = Pos {
                line: last,
                col: self.buffer().line_len(last),
            };
            inclusive = true;
        }
        (start, end, inclusive)
    }

    /// Vim's `check_cursor_lnum`: a line past the end stands for the last
    /// one, or for the first line of the closed fold that ends the buffer.
    pub(crate) fn line_within_buffer(&self, line: usize) -> usize {
        let last = last_addressable_line(self.buffer());
        if line <= last {
            return line;
        }
        self.closed_folds().start(last)
    }

    /// Move to another line of the closed fold the cursor is on, which keeps
    /// the column it aims for.
    pub(crate) fn move_within_fold(&mut self, line: usize) {
        let curswant = self.curswant();
        self.cursor.line = line;
        self.clamp_cursor();
        self.set_curswant(curswant);
    }

    /// Where `o`, `O`, `p` and `P` count from in a closed fold: its last line
    /// going down, its first going up.
    pub(crate) fn go_to_fold_edge(&mut self, down: bool) {
        if let Some((first, last)) = self.closed_folds().containing(self.cursor.line) {
            self.move_within_fold(if down { last } else { first });
        }
    }

    /// What a key leaves behind: Insert mode opens the fold it starts in or
    /// changes, and a selection takes closed folds whole.
    pub(crate) fn settle_folds(&mut self, before: BeforeKey) {
        let typing = matches!(self.mode, Mode::Insert | Mode::Replace);
        if typing && self.window_folds().is_some_and(|folds| !folds.is_empty()) {
            let entered = !before.typing && !before.one_command;
            let changed = self.buffer().version() != before.version;
            let joined_up = self.cursor.line < before.line
                && self.buffer().addressable_line_count() < before.lines;
            if entered || changed && !joined_up {
                self.reveal_cursor_line();
            }
        }
        if !before.visual {
            self.fit_new_selection_to_fold();
        }
    }

    pub(crate) fn before_key(&self) -> BeforeKey {
        BeforeKey {
            typing: matches!(self.mode, Mode::Insert | Mode::Replace),
            visual: self.mode.is_visual(),
            one_command: self.insert_restart.is_some(),
            version: self.buffer().version(),
            line: self.cursor.line,
            lines: self.buffer().addressable_line_count(),
        }
    }

    /// Neovim's `gc` writes its lines with `nvim_buf_set_lines()`, whose
    /// mark adjustment takes the first of them out of the folds that start or
    /// end there.
    pub(crate) fn follow_comment_toggle(&mut self, first: usize) {
        let by = FoldShift {
            first: first as isize,
            last: first as isize,
            amount: None,
            after: 0,
        };
        for folds in self.buffers[self.current_buffer_idx].folds.each_mut() {
            folds.mark_adjust(by, false);
        }
    }

    /// `zf` over lines `first..=last`.
    pub(crate) fn create_fold(&mut self, first: usize, last: usize) {
        let folds = self.folds_mut();
        folds.create(first, last);
        folds.set_enabled(true);
        self.expire_curswant();
    }

    /// A range of an Ex command with closed folds taken whole. A command run
    /// by `:g` has its lines as they are.
    pub(crate) fn cover_folds_in_range(&self, mut range: LineRange) -> LineRange {
        let lines = 1..=self.last_ex_line();
        if self.global_lines.is_some() || range.first > range.last {
            return range;
        }
        let folds = self.closed_folds();
        let at = |line: i64| folds.containing(line as usize - 1);
        if lines.contains(&range.first)
            && let Some((first, _)) = at(range.first)
        {
            range.first = first as i64 + 1;
        }
        if lines.contains(&range.last)
            && let Some((_, last)) = at(range.last)
        {
            range.last = last as i64 + 1;
        }
        range
    }

    pub(crate) fn cursor_is_folded(&self) -> bool {
        self.closed_folds().containing(self.cursor.line).is_some()
    }

    /// Vim's `foldAdjustVisual`: both ends of a selection take closed folds
    /// whole.
    pub(crate) fn cover_selection_with_folds(&mut self) {
        let folds = self.closed_folds();
        if folds.is_empty() {
            return;
        }
        let anchor = (self.visual.anchor_line, self.visual.anchor_col);
        let cursor = (self.cursor.line, self.cursor.col);
        let (mut start, mut end) = (anchor.min(cursor), anchor.max(cursor));
        if let Some((first, _)) = folds.containing(start.0) {
            start = (first, 0);
        }
        if let Some((_, last)) = folds.containing(end.0) {
            end = (last, self.buffer().line_len(last));
        }
        let (anchor, cursor) = match anchor <= cursor {
            true => (start, end),
            false => (end, start),
        };
        (self.visual.anchor_line, self.visual.anchor_col) = anchor;
        (self.cursor.line, self.cursor.col) = cursor;
    }

    /// Where an offset in the later address of a range counts from, both
    /// lines counted from 1.
    pub(crate) fn ex_fold_end(&self, line: i64) -> i64 {
        if self.global_lines.is_some() || !(1..=self.last_ex_line()).contains(&line) {
            return line;
        }
        self.closed_folds().end(line as usize - 1) as i64 + 1
    }

    /// `:fold`, which leaves 'foldenable' as it is.
    pub(crate) fn create_ex_fold(&mut self, first: usize, last: usize) {
        self.folds_mut().create(first, last);
    }

    /// `:foldopen` and `:foldclose`.
    pub(crate) fn set_ex_folds(
        &mut self,
        first: usize,
        last: usize,
        opening: bool,
        recursive: bool,
    ) -> Result<(), ExError> {
        let found = self.folds_mut().set_range(first, last, opening, recursive);
        self.clamp_cursor();
        match found {
            true => Ok(()),
            false => Err(ExError::new(NO_FOLD)),
        }
    }

    /// Mark the lines of `first..=last` that are in closed folds, or outside
    /// them, for `:folddo`. False when there is none.
    pub(crate) fn mark_fold_lines(&mut self, (first, last): (usize, usize), closed: bool) -> bool {
        let folds = self.closed_folds();
        let marked: Vec<bool> = (0..=last)
            .map(|line| line >= first && folds.containing(line).is_some() == closed)
            .collect();
        if !marked.contains(&true) {
            return false;
        }
        self.record_jump();
        self.global_lines = Some(MarkedLines::new(marked.into_iter()));
        true
    }

    /// `{Visual}zf`.
    pub(crate) fn create_visual_fold(&mut self) {
        let (first, col, last, _) = self.get_visual_range();
        self.exit_visual_mode();
        self.create_fold(first, last);
        self.move_to(first, col);
    }

    /// The fold keys, `count` times where Vim counts.
    pub(crate) fn fold_command(&mut self, command: FoldCommand, count: usize) {
        use FoldCommand::*;
        if self.mode.is_visual()
            && matches!(
                command,
                Open | OpenRecursive | Close | CloseRecursive | Delete | DeleteRecursive
            )
        {
            self.fold_selection(command);
            return;
        }
        let line = self.cursor.line;
        let closed = self.closed_folds().containing(line).is_some();
        let folds = self.folds_mut();
        let found = match command {
            Open => folds.step_at(line, count, true),
            OpenRecursive => folds.all_at(line, true),
            Close | CloseRecursive => {
                let found = if command == Close {
                    folds.step_at(line, count, false)
                } else {
                    folds.all_at(line, false)
                };
                folds.set_enabled(true);
                found
            }
            Toggle | ToggleRecursive => {
                let found = if command == Toggle {
                    folds.step_at(line, count, closed)
                } else {
                    folds.all_at(line, closed)
                };
                if !closed {
                    folds.set_enabled(true);
                }
                found
            }
            Delete => folds.delete(line, line, false),
            DeleteRecursive => folds.delete(line, line, true),
            DeleteAll => {
                folds.delete_all();
                true
            }
            View => {
                folds.reveal(line);
                true
            }
            Update => {
                folds.reapply_level();
                folds.reveal(line);
                true
            }
            Reapply => {
                folds.reapply_level();
                true
            }
            More => {
                folds.fold_more(count);
                true
            }
            CloseAll => {
                folds.close_all_levels();
                true
            }
            Less => {
                folds.fold_less(count);
                true
            }
            OpenAll => {
                folds.open_all_levels();
                true
            }
            Disable | Enable => {
                folds.set_enabled(command == Enable);
                true
            }
            Invert => {
                let enabled = folds.enabled();
                folds.set_enabled(!enabled);
                true
            }
        };
        self.scroll_to_cursor();
        if !found {
            self.set_error(NO_FOLD);
        }
    }

    fn fold_selection(&mut self, command: FoldCommand) {
        use FoldCommand::*;
        let (first, col, last, _) = self.get_visual_range();
        self.exit_visual_mode();
        self.cursor.line = first;
        self.cursor.col = col;
        let folds = self.folds_mut();
        let found = match command {
            Open => folds.set_range(first, last, true, false),
            OpenRecursive => folds.set_range(first, last, true, true),
            Close | CloseRecursive => {
                let found = folds.set_range(first, last, false, command == CloseRecursive);
                folds.set_enabled(true);
                found
            }
            _ => folds.delete(first, last, command == DeleteRecursive),
        };
        self.clamp_cursor();
        self.scroll_to_cursor();
        if !found {
            self.set_error(NO_FOLD);
        }
    }

    /// Where `zj`, `zk`, `[z` and `]z` end, `count` folds along. None when
    /// there is no fold that way.
    pub(crate) fn fold_motion_target(&self, motion: Motion, count: usize) -> Option<usize> {
        let folds = self.window_folds()?;
        let (to_neighbor, forward) = match motion {
            Motion::NextFold => (true, true),
            Motion::PreviousFold => (true, false),
            Motion::FoldEnd => (false, true),
            _ => (false, false),
        };
        let mut line = self.cursor.line;
        for _ in 0..count.max(1) {
            match folds.step_from(line, to_neighbor, forward) {
                Some(next) => line = next,
                None => break,
            }
        }
        (line != self.cursor.line).then(|| line.min(last_addressable_line(self.buffer())))
    }
}
