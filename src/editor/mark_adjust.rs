//! Vim's `mark_adjust()` and `mark_col_adjust()`: remembered positions follow
//! their text when lines are added or removed (`:h mark-motions`).

use super::Buffer;
use super::folds::FoldShift;
use super::jumps::LoadedContext;
use super::marks::Marks;
use super::reflow::Reflow;
use super::undo::Change;
use super::{ChangeList, Editor, JumpList, LastVisualSelection, MarkedLines, Mode};
use std::cmp::Ordering;
use std::path::Path;

/// How the lines of a change move the positions around it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MarkEffect {
    /// Typed text is [`MarkEffect::Charwise`]; otherwise whole lines are
    /// [`MarkEffect::Linewise`].
    #[default]
    Auto,
    /// Text that splits or joins lines. The first line keeps its marks.
    Charwise,
    /// A line break `r<CR>` typed, which is [`MarkEffect::Charwise`] but to
    /// folds is one of Insert mode.
    Typed,
    /// Whole lines were inserted, deleted or changed where the change starts.
    Linewise,
    /// Whole lines were put below the line the change starts on.
    Appended,
    /// Lines were deleted and others put in their place, as Visual `p` does.
    Replaced,
    /// A filter's output took the place of its lines, which is
    /// [`MarkEffect::Linewise`] to everything but folds.
    Filtered,
    /// An edit made by a program: lines it leaves as they were keep their marks.
    Rewrite,
    /// `J`: the next line lost `trimmed` columns of indent, net of the space.
    Joined { trimmed: isize },
    /// `:s`: the first line keeps its marks; the lines a match took in lose
    /// theirs.
    Substituted,
    /// `:m`, on putting the lines in: they and their marks leave line `from`
    /// for line `to`, counted without them.
    Moved { from: usize, to: usize },
    /// `:m`, on removing the originals: [`MarkEffect::Moved`] did it all.
    Placed,
    /// `gq` and `gw`, which move each position with its text themselves.
    Reflowed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Adjustment<'a> {
    /// Lines `first..first + removed` make way for `added` lines. Positions on
    /// the first `kept` of them stay, the others lose their line.
    Lines {
        first: usize,
        removed: usize,
        added: usize,
        kept: usize,
    },
    /// `count` lines from `first` go to line `to`, counted without them.
    Move {
        first: usize,
        count: usize,
        to: usize,
    },
    /// The line below `line` joins it, its text starting at column `col`.
    Join {
        line: usize,
        col: usize,
        trimmed: isize,
    },
    /// Lines were reflowed.
    Reflow(&'a Reflow),
}

enum Moved {
    To(usize, usize),
    /// The line is gone; this is where Vim leaves a mark that survives that.
    LineGone(usize),
}

impl Adjustment<'_> {
    fn apply(self, line: usize, col: usize) -> Moved {
        match self {
            Self::Lines {
                first,
                removed,
                added,
                kept,
            } => {
                if line < first || (line < first + removed && line - first < kept) {
                    Moved::To(line, col)
                } else if line < first + removed {
                    Moved::LineGone(first + kept)
                } else {
                    Moved::To(line - removed + added, col)
                }
            }
            Self::Move { first, count, to } => {
                if (first..first + count).contains(&line) {
                    return Moved::To(line - first + to, col);
                }
                let without = if line < first { line } else { line - count };
                Moved::To(
                    if without < to {
                        without
                    } else {
                        without + count
                    },
                    col,
                )
            }
            Self::Join {
                line: onto,
                col: start,
                trimmed,
            } => {
                if line <= onto {
                    Moved::To(line, col)
                } else if line == onto + 1 {
                    let before_new_line = usize::try_from(trimmed)
                        .ok()
                        .and_then(|trimmed| trimmed.checked_sub(start))
                        .is_some_and(|past| past > 0 && col <= past);
                    if before_new_line {
                        Moved::To(onto, 0)
                    } else {
                        let col = col.saturating_add_signed(-trimmed);
                        Moved::To(onto, start.saturating_add(col))
                    }
                } else {
                    Moved::To(line - 1, col)
                }
            }
            Self::Reflow(reflow) => {
                let (line, col) = reflow.map(line, col);
                Moved::To(line, col)
            }
        }
    }

    fn follow_marked(self, marked: &mut MarkedLines) {
        match self {
            Self::Lines {
                first,
                removed,
                added,
                kept,
            } => marked.replace(first, removed, added, kept),
            Self::Move { first, count, to } => {
                marked.replace(first, count, 0, 0);
                marked.replace(to, 0, count, 0);
            }
            Self::Join { line, .. } => marked.replace(line + 1, 1, 0, 0),
            Self::Reflow(reflow) => {
                marked.replace(reflow.first, reflow.old_len(), reflow.new_len(), 1)
            }
        }
    }

    fn removes_lines(self) -> bool {
        match self {
            Self::Lines { removed, kept, .. } => removed > kept,
            Self::Join { .. } => true,
            Self::Move { .. } => false,
            Self::Reflow(reflow) => reflow.new_len() < reflow.old_len(),
        }
    }
}

/// Moves a position that outlives its line, and says whether the line is gone.
fn follow(adjustments: &[Adjustment], line: &mut usize, col: &mut usize) -> bool {
    let mut gone = false;
    for adjustment in adjustments {
        match adjustment.apply(*line, *col) {
            Moved::To(new_line, new_col) => (*line, *col) = (new_line, new_col),
            Moved::LineGone(new_line) => {
                *line = new_line;
                gone = true;
            }
        }
    }
    gone
}

fn line_breaks(text: &str) -> usize {
    text.matches('\n').count()
}

fn holds_whole_lines(change: &Change) -> bool {
    let whole = |text: &str| text.is_empty() || text.ends_with('\n');
    change.start_col == 0 && whole(&change.old_text) && whole(&change.new_text)
}

/// The first line, and how many lines went and came, leaving out the lines
/// both texts start or end with.
fn rewritten_lines(change: &Change) -> (usize, usize, usize) {
    let old: Vec<&str> = change.old_text.split_inclusive('\n').collect();
    let new: Vec<&str> = change.new_text.split_inclusive('\n').collect();
    let same_start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let same_end = old[same_start..]
        .iter()
        .rev()
        .zip(new[same_start..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (
        change.start_line + same_start,
        old.len() - same_start - same_end,
        new.len() - same_start - same_end,
    )
}

fn resolved_effect(change: &Change, typing: bool) -> MarkEffect {
    match change.mark_effect {
        MarkEffect::Auto | MarkEffect::Rewrite if !holds_whole_lines(change) => {
            MarkEffect::Charwise
        }
        MarkEffect::Auto if typing => MarkEffect::Charwise,
        MarkEffect::Auto => MarkEffect::Linewise,
        effect => effect,
    }
}

/// What making `change` does to the positions.
fn edit_adjustments(change: &Change) -> Vec<Adjustment<'static>> {
    let line = change.start_line;
    let removed = line_breaks(&change.old_text);
    let added = line_breaks(&change.new_text);
    if removed == 0 && added == 0 {
        return Vec::new();
    }
    let lines = |first, removed: usize, added: usize, kept| Adjustment::Lines {
        first,
        removed,
        added,
        kept,
    };
    let join = |trimmed| Adjustment::Join {
        line,
        col: change.start_col,
        trimmed,
    };
    match change.mark_effect {
        MarkEffect::Substituted => vec![lines(line + 1, removed, added, 0)],
        MarkEffect::Moved { from, to } => vec![Adjustment::Move {
            first: from,
            count: added,
            to,
        }],
        MarkEffect::Placed | MarkEffect::Reflowed => Vec::new(),
        MarkEffect::Linewise | MarkEffect::Filtered => {
            vec![lines(line, removed, added, removed.min(added))]
        }
        MarkEffect::Appended => vec![lines(line + 1, removed, added, removed.min(added))],
        MarkEffect::Replaced => vec![lines(line, removed, added, 0)],
        MarkEffect::Rewrite => {
            let (first, removed, added) = rewritten_lines(change);
            vec![lines(first, removed, added, removed.min(added))]
        }
        MarkEffect::Joined { trimmed } => vec![join(trimmed)],
        MarkEffect::Auto | MarkEffect::Charwise if added == 0 => {
            vec![lines(line + 1, removed - 1, 0, 0), join(0)]
        }
        MarkEffect::Auto | MarkEffect::Charwise | MarkEffect::Typed => {
            vec![lines(line + 1, removed, added, removed.min(added))]
        }
    }
}

/// The block of lines Vim swaps to undo or redo `change`: its first line and
/// how many lines it holds before and after.
pub(super) fn replayed_block(change: &Change, undo: bool) -> (usize, usize, usize) {
    let effect = resolved_effect(change, false);
    let (mut first, mut removed, mut added) = match effect {
        MarkEffect::Rewrite => rewritten_lines(change),
        _ => (
            change.start_line,
            line_breaks(&change.old_text),
            line_breaks(&change.new_text),
        ),
    };
    if undo {
        std::mem::swap(&mut removed, &mut added);
    }
    match effect {
        MarkEffect::Linewise
        | MarkEffect::Filtered
        | MarkEffect::Replaced
        | MarkEffect::Rewrite
        | MarkEffect::Moved { .. }
        | MarkEffect::Placed
        | MarkEffect::Reflowed => {}
        MarkEffect::Appended => first += 1,
        MarkEffect::Auto
        | MarkEffect::Charwise
        | MarkEffect::Typed
        | MarkEffect::Joined { .. }
        | MarkEffect::Substituted => {
            removed += 1;
            added += 1;
        }
    }
    (first, removed, added)
}

/// What undoing or redoing `change` does. Vim swaps blocks of lines then, and
/// every position in a block that changes size loses its line.
fn replay_adjustment(change: &Change, undo: bool) -> Option<Adjustment<'static>> {
    match change.mark_effect {
        MarkEffect::Moved { from, to } => {
            let count = line_breaks(&change.new_text);
            let (first, to) = if undo { (to, from) } else { (from, to) };
            return Some(Adjustment::Move { first, count, to });
        }
        MarkEffect::Placed => return None,
        _ => {}
    }
    if line_breaks(&change.old_text) == line_breaks(&change.new_text)
        && change.mark_effect != MarkEffect::Rewrite
    {
        return None;
    }
    let (mut first, removed, added) = replayed_block(change, undo);
    if removed == added {
        return None;
    }
    if change.mark_effect == MarkEffect::Substituted {
        first += 1;
        return Some(Adjustment::Lines {
            first,
            removed: removed - 1,
            added: added - 1,
            kept: 0,
        });
    }
    Some(Adjustment::Lines {
        first,
        removed,
        added,
        kept: 0,
    })
}

/// The `foldMarkAdjust()` call for `removed` lines from `first` that made
/// way for `added`: only the lines past the shorter count come or go.
fn fold_block(first: usize, removed: usize, added: usize) -> Option<FoldShift> {
    let (first, removed, added) = (first as isize, removed as isize, added as isize);
    match removed.cmp(&added) {
        Ordering::Equal => None,
        Ordering::Greater => Some(FoldShift {
            first,
            last: first + removed - 1,
            amount: None,
            after: added - removed,
        }),
        Ordering::Less => Some(FoldShift {
            first: first + removed,
            last: isize::MAX,
            amount: Some(added - removed),
            after: 0,
        }),
    }
}

/// The calls of Vim's `do_filter`: `read` lines are read below the `count`
/// filtered ones, which hand their folds over to them and go.
fn filter_shifts(first: usize, count: usize, read: usize) -> Vec<FoldShift> {
    let (first, count, read) = (first as isize, count as isize, read as isize);
    let shift = |first, last, amount, after| FoldShift {
        first,
        last,
        amount,
        after,
    };
    let mut shifts = vec![shift(first + count, isize::MAX, Some(read), 0)];
    let handed_over = count.min(read);
    shifts.push(shift(first, first + handed_over - 1, Some(count), 0));
    if read < count {
        shifts.push(shift(first + read, first + count - 1, None, 0));
    }
    shifts.push(shift(first, first + count - 1, None, -count));
    shifts
}

/// The call for a block of `removed` lines from `first` that undo or redo
/// swaps for `added`.
fn replayed_shift(first: usize, removed: usize, added: usize) -> FoldShift {
    let (first, removed, added) = (first as isize, removed as isize, added as isize);
    FoldShift {
        first,
        last: first + removed - 1,
        amount: None,
        after: added - removed,
    }
}

/// A filter is two blocks to undo: the lines filtered come back above the
/// ones read, which then go. Redo reads them again first.
fn replayed_filter(change: &Change, undo: bool) -> [FoldShift; 2] {
    let first = change.start_line;
    let count = line_breaks(&change.old_text);
    let read = line_breaks(&change.new_text);
    match undo {
        true => [
            replayed_shift(first, 0, count),
            replayed_shift(first + count, read, 0),
        ],
        false => [
            replayed_shift(first + count, 0, read),
            replayed_shift(first, count, 0),
        ],
    }
}

/// The call for `added` line breaks typed in `line`.
fn typed_break(line: usize, added: usize) -> FoldShift {
    FoldShift {
        first: line as isize,
        last: isize::MAX,
        amount: Some(added as isize),
        after: 0,
    }
}

/// The `foldMarkAdjust()` calls Vim makes for `change`, and whether the line
/// break was typed in Insert mode, which the fold it splits takes in.
fn fold_shifts(change: &Change, typing: bool) -> (Vec<FoldShift>, bool) {
    let line = change.start_line;
    let removed = line_breaks(&change.old_text);
    let added = line_breaks(&change.new_text);
    let block = |first, removed, added| fold_block(first, removed, added).into_iter().collect();
    let shifts = match change.mark_effect {
        MarkEffect::Moved { .. } | MarkEffect::Placed | MarkEffect::Reflowed => Vec::new(),
        MarkEffect::Linewise => block(line, removed, added),
        MarkEffect::Filtered => filter_shifts(line, removed, added),
        MarkEffect::Appended => block(line + 1, removed, added),
        MarkEffect::Replaced => fold_block(line, removed, 0)
            .into_iter()
            .chain(fold_block(line, 0, added))
            .collect(),
        MarkEffect::Rewrite => {
            let (first, removed, added) = rewritten_lines(change);
            block(first, removed, added)
        }
        MarkEffect::Joined { .. } => block(line + 1, 1, 0),
        MarkEffect::Auto | MarkEffect::Charwise if typing && removed == 0 && added > 0 => {
            return (vec![typed_break(line, added)], true);
        }
        MarkEffect::Typed => return (vec![typed_break(line, added)], true),
        MarkEffect::Auto | MarkEffect::Charwise | MarkEffect::Substituted => {
            block(line + 1, removed, added)
        }
    };
    (shifts, false)
}

/// The `a`-`z` marks and Visual area an undo step brings back, which Vim
/// keeps in the undo header.
#[derive(Debug, Clone, Default)]
pub struct SavedPositions {
    marks: Vec<(char, usize, usize)>,
    visual: Option<LastVisualSelection>,
}

impl SavedPositions {
    /// What the opposite step is left to bring back, given what there is now.
    /// Vim only swaps a Visual area the header already had.
    pub(super) fn exchanged_for(&self, now: SavedPositions) -> SavedPositions {
        SavedPositions {
            marks: now.marks,
            visual: self.visual.as_ref().and(now.visual),
        }
    }
}

impl Marks {
    fn follow(&mut self, buffer_key: &str, buffer: &Buffer, adjustments: &[Adjustment]) {
        if let Some(local) = self.local.get_mut(buffer_key) {
            local.retain(|_, mark| !follow(adjustments, &mut mark.line, &mut mark.col));
        }
        for mark in self.global.values_mut() {
            if mark.is_in(buffer) {
                follow(adjustments, &mut mark.line, &mut mark.col);
            }
        }
    }
}

impl ChangeList {
    /// While a change is being listed, the newest entry is where it started,
    /// so lines it inserts right there do not push that entry down.
    fn follow(&mut self, buffer_key: &str, adjustments: &[Adjustment], editing: bool) {
        let listing = editing && !self.muted;
        let newest = self.changes.len().saturating_sub(1);
        for (idx, change) in self.changes.iter_mut().enumerate() {
            if change
                .buffer
                .as_deref()
                .is_some_and(|key| key != buffer_key)
            {
                continue;
            }
            for &adjustment in adjustments {
                let inserted_here = matches!(
                    adjustment,
                    Adjustment::Lines { first, removed: 0, .. } if first == change.line
                );
                if !(listing && idx == newest && inserted_here) {
                    follow(&[adjustment], &mut change.line, &mut change.col);
                }
            }
        }
    }
}

impl JumpList {
    fn follow(&mut self, path: Option<&Path>, adjustments: &[Adjustment]) {
        for jump in &mut self.jumps {
            if jump.path.as_deref() == path {
                follow(adjustments, &mut jump.line, &mut jump.col);
            }
        }
        if adjustments
            .iter()
            .any(|adjustment| adjustment.removes_lines())
        {
            self.drop_older_duplicates();
        }
    }
}

impl Editor {
    /// Move the remembered positions for a change about to be recorded, and
    /// return what its undo step has to bring back if it has nothing yet.
    pub(super) fn follow_change(&mut self, change: &mut Change) -> Option<SavedPositions> {
        let saved = self
            .undo_stack
            .needs_positions()
            .then(|| self.positions_to_save());
        let typing = matches!(self.mode, Mode::Insert | Mode::Replace);
        change.mark_effect = resolved_effect(change, typing);
        self.settle_loaded_context();
        let adjustments = edit_adjustments(change);
        self.follow_folds_through(change, typing);
        if !adjustments.is_empty() {
            if let Some(marked) = &mut self.global_lines {
                adjustments
                    .iter()
                    .for_each(|adjustment| adjustment.follow_marked(marked));
            }
            self.move_remembered_positions(&adjustments, true);
            self.follow_op_marks(&adjustments);
        }
        saved
    }

    /// Move the folds of every window on the buffer with the lines of
    /// `change`.
    fn follow_folds_through(&mut self, change: &Change, typing: bool) {
        if let MarkEffect::Moved { from, to } = change.mark_effect {
            let count = line_breaks(&change.new_text);
            self.move_folds(from, count, to);
        } else {
            let (shifts, typed_line) = fold_shifts(change, typing);
            self.shift_folds(&shifts, typed_line);
        }
    }

    fn shift_folds(&mut self, shifts: &[FoldShift], typed_line: bool) {
        for folds in self.buffers[self.current_buffer_idx].folds.each_mut() {
            for &by in shifts {
                folds.mark_adjust(by, typed_line);
            }
        }
    }

    /// `:m` took `count` lines from `from` to `to`, counted without them.
    fn move_folds(&mut self, from: usize, count: usize, to: usize) {
        if count == 0 || from == to {
            return;
        }
        let (first, last, dest) = if to > from {
            (from, from + count - 1, to + count - 1)
        } else {
            (to, from - 1, from + count - 1)
        };
        for folds in self.buffers[self.current_buffer_idx].folds.each_mut() {
            folds.move_lines(first, last, dest);
        }
    }

    /// Move the remembered positions with the text of `reflow`.
    pub(super) fn follow_reflow(&mut self, reflow: &Reflow) {
        let shift = fold_block(
            reflow.first + 1,
            reflow.old_len().saturating_sub(1),
            reflow.new_len().saturating_sub(1),
        );
        self.shift_folds(shift.as_slice(), false);
        let adjustments = [Adjustment::Reflow(reflow)];
        if let Some(marked) = &mut self.global_lines {
            adjustments[0].follow_marked(marked);
        }
        self.move_remembered_positions(&adjustments, true);
    }

    /// Move the remembered positions as `change` is undone or redone.
    pub(super) fn follow_replayed_change(&mut self, change: &Change, undo: bool) {
        let (first, removed, added) = replayed_block(change, undo);
        if change.mark_effect == MarkEffect::Filtered {
            self.shift_folds(&replayed_filter(change, undo), false);
        } else if removed != added {
            self.shift_folds(&[replayed_shift(first, removed, added)], false);
        }
        if let Some(adjustment) = replay_adjustment(change, undo) {
            self.move_remembered_positions(&[adjustment], false);
        }
    }

    /// Move the positions of another buffer whose whole text was rewritten.
    pub(super) fn follow_rewrite_of_buffer(&mut self, idx: usize, old: String, new: String) {
        let mut change = Change::new(0, 0, old, new).with_mark_effect(MarkEffect::Rewrite);
        change.mark_effect = resolved_effect(&change, false);
        let current = std::mem::replace(&mut self.current_buffer_idx, idx);
        self.follow_folds_through(&change, false);
        self.move_remembered_positions(&edit_adjustments(&change), true);
        self.current_buffer_idx = current;
    }

    pub(super) fn positions_to_save(&self) -> SavedPositions {
        let buffer_key = self.buffer_key();
        let visual = self
            .kept_visual_selection
            .as_ref()
            .or(self.last_visual_selection.as_ref());
        SavedPositions {
            marks: self
                .marks
                .get_local_marks(&buffer_key)
                .into_iter()
                .map(|(name, mark)| (name, mark.line, mark.col))
                .collect(),
            visual: visual
                .filter(|selection| selection.buffer == buffer_key)
                .cloned(),
        }
    }

    pub(super) fn restore_saved_positions(&mut self, saved: &SavedPositions) {
        let buffer_key = self.buffer_key();
        for &(name, line, col) in &saved.marks {
            self.marks.set_local(&buffer_key, name, line, col);
        }
        if let Some(selection) = &saved.visual
            && self
                .last_visual_selection
                .as_ref()
                .is_none_or(|current| current.buffer == selection.buffer)
        {
            self.last_visual_selection = Some(selection.clone());
        }
    }

    fn follow_op_marks(&mut self, adjustments: &[Adjustment]) {
        if let Some((mut start, mut end)) = self.undo_stack.op_marks() {
            follow(adjustments, &mut start.0, &mut start.1);
            follow(adjustments, &mut end.0, &mut end.1);
            self.undo_stack.move_op_marks(start, end);
        }
    }

    fn move_remembered_positions(&mut self, adjustments: &[Adjustment], editing: bool) {
        let buffer_key = self.buffer_key();
        let path = self.buffers[self.current_buffer_idx].path.clone();
        self.marks.follow(
            &buffer_key,
            &self.buffers[self.current_buffer_idx],
            adjustments,
        );
        self.change_list.follow(&buffer_key, adjustments, editing);
        let loaded_context = &mut self.buffers[self.current_buffer_idx].loaded_context;
        if let LoadedContext::At(line, col) = loaded_context
            && follow(adjustments, line, col)
        {
            *loaded_context = LoadedContext::Deleted;
        }
        self.jump_list.follow(path.as_deref(), adjustments);

        if let Some(replaced) = &mut self.replaced_previous_context {
            let (mut line, mut col) = replaced.unwrap_or((0, 0));
            if follow(adjustments, &mut line, &mut col) {
                self.replaced_previous_context = None;
            } else if let Some(replaced) = replaced {
                *replaced = (line, col);
            }
        }

        let shown = self
            .panes
            .get(self.active_pane)
            .is_none_or(|pane| pane.buffer_idx == self.current_buffer_idx);
        if shown
            && let Some((line, col)) = &mut self.previous_jump_position
            && follow(adjustments, line, col)
        {
            self.previous_jump_position = None;
            self.previous_jump_deleted = true;
        }

        if self
            .last_insert_buffer
            .as_ref()
            .is_none_or(|key| *key == buffer_key)
            && let Some((line, col)) = &mut self.last_insert_position
            && follow(adjustments, line, col)
        {
            self.last_insert_position = None;
        }

        for selection in [
            &mut self.last_visual_selection,
            &mut self.kept_visual_selection,
        ]
        .into_iter()
        .flatten()
        .filter(|selection| selection.buffer == buffer_key)
        {
            follow(
                adjustments,
                &mut selection.anchor_line,
                &mut selection.anchor_col,
            );
            follow(
                adjustments,
                &mut selection.cursor_line,
                &mut selection.cursor_col,
            );
        }

        self.follow_in_other_windows(adjustments);
    }

    /// Other windows on this buffer keep their cursor and top line on the same
    /// text. When that line goes, Vim moves them to the line above.
    fn follow_in_other_windows(&mut self, adjustments: &[Adjustment]) {
        for (idx, pane) in self.panes.iter_mut().enumerate() {
            if idx == self.active_pane || pane.buffer_idx != self.current_buffer_idx {
                continue;
            }
            for &adjustment in adjustments {
                match adjustment.apply(pane.cursor.line, pane.cursor.col) {
                    Moved::To(line, col) => (pane.cursor.line, pane.cursor.col) = (line, col),
                    Moved::LineGone(line) => {
                        pane.cursor.line = line.saturating_sub(1);
                        pane.cursor.col = 0;
                    }
                }
                pane.viewport_offset = match adjustment.apply(pane.viewport_offset, 0) {
                    Moved::To(line, _) => line,
                    Moved::LineGone(line) => line.saturating_sub(1),
                };
            }
        }
    }
}
