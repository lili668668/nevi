//! The folds and fold options of each window showing a buffer.

use super::tree::{self, Fold, Outcome, Shift};
use super::view::ClosedFolds;

/// One window's folds: Vim's `w_folds`, 'foldlevel' and 'foldenable'.
#[derive(Debug, Clone)]
pub(crate) struct WindowFolds {
    tree: Vec<Fold>,
    level: usize,
    enabled: bool,
    /// Some fold was opened or closed by hand since 'foldlevel' was applied.
    manual: bool,
    closed: ClosedFolds,
}

impl Default for WindowFolds {
    fn default() -> Self {
        Self {
            tree: Vec::new(),
            level: 0,
            enabled: true,
            manual: false,
            closed: ClosedFolds::default(),
        }
    }
}

/// Folds of fewer lines show open, as 'foldminlines' 1 says.
const MIN_CLOSED_LINES: isize = 2;

fn collect(
    folds: &[Fold],
    offset: isize,
    depth: usize,
    by_level: bool,
    level: usize,
    closed: &mut Vec<(usize, usize, usize)>,
) {
    for fold in folds {
        let mut by_level = by_level;
        let first = offset + fold.top;
        if fold.closed(&mut by_level, depth, level) && fold.len >= MIN_CLOSED_LINES {
            let last = first + fold.len - 1;
            closed.push((first as usize, last as usize, depth + 1));
        } else {
            collect(&fold.nested, first, depth + 1, by_level, level, closed);
        }
    }
}

impl WindowFolds {
    /// The closed folds that show.
    pub(crate) fn closed(&self) -> &ClosedFolds {
        &self.closed
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.tree.is_empty()
    }

    fn refresh(&mut self) {
        let mut ranges = Vec::new();
        if self.enabled {
            collect(&self.tree, 0, 0, false, self.level, &mut ranges);
        }
        self.closed = ClosedFolds::new(ranges);
    }

    /// The fold level of `line`: the number of folds around it.
    #[cfg(test)]
    pub(crate) fn level_of(&self, line: usize) -> usize {
        tree::depth_at(&self.tree, line as isize)
    }

    /// Vim's `foldCreate`, for `zf` and `:fold`.
    pub(crate) fn create(&mut self, first: usize, last: usize) {
        let (close_around, by_level) =
            tree::create(&mut self.tree, first as isize, last as isize, self.level);
        if close_around {
            tree::set_at(&mut self.tree, first as isize, false, false, self.level);
            self.manual = true;
        }
        self.manual |= !by_level;
        self.refresh();
    }

    /// `zd` and `zD` over `first..=last`. False when there was no fold.
    pub(crate) fn delete(&mut self, first: usize, last: usize, recursive: bool) -> bool {
        let deleted = tree::delete(
            &mut self.tree,
            first as isize,
            last as isize,
            recursive,
            self.level,
        );
        self.refresh();
        deleted
    }

    /// `zE`.
    pub(crate) fn delete_all(&mut self) {
        self.tree.clear();
        self.refresh();
    }

    fn set_at(&mut self, line: usize, opening: bool, recursive: bool) -> Outcome {
        let outcome = tree::set_at(
            &mut self.tree,
            line as isize,
            opening,
            recursive,
            self.level,
        );
        self.manual |= outcome.found;
        outcome
    }

    /// Vim's `setFoldRepeat`: `zo` and `zc` with a count. False when there
    /// is no fold at `line`.
    pub(crate) fn step_at(&mut self, line: usize, count: usize, opening: bool) -> bool {
        let mut found = true;
        for step in 0..count.max(1) {
            let outcome = self.set_at(line, opening, false);
            self.refresh();
            if !outcome.changed {
                found = step > 0 || outcome.found;
                break;
            }
        }
        found
    }

    /// `zO` and `zC`. False when there is no fold at `line`.
    pub(crate) fn all_at(&mut self, line: usize, opening: bool) -> bool {
        let outcome = self.set_at(line, opening, true);
        self.refresh();
        outcome.found
    }

    /// Vim's `opFoldRange`: open or close the folds on `first..=last`, one
    /// level or all of them. False when there is none.
    pub(crate) fn set_range(
        &mut self,
        first: usize,
        last: usize,
        opening: bool,
        recursive: bool,
    ) -> bool {
        let mut found = false;
        let mut line = first;
        while line <= last {
            let mut next = line;
            if opening && !recursive {
                next = self.closed.end(line);
            }
            found |= self.set_at(line, opening, recursive).found;
            self.refresh();
            if !opening && !recursive {
                next = self.closed.end(line);
            }
            line = next + 1;
        }
        found
    }

    /// Vim's `foldOpenCursor`: open every fold that hides `line`.
    pub(crate) fn reveal(&mut self, line: usize) {
        if !self.enabled || self.tree.is_empty() {
            return;
        }
        while self.set_at(line, true, false).changed {}
        self.refresh();
    }

    /// Vim's `newFoldLevel`: let 'foldlevel' decide again.
    fn apply_level(&mut self) {
        if self.manual {
            for fold in &mut self.tree {
                fold.state = tree::State::Level;
            }
            self.manual = false;
        }
        self.refresh();
    }

    pub(crate) fn enabled(&self) -> bool {
        self.enabled
    }

    /// `zn`, `zN` and `zi`.
    pub(crate) fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.refresh();
    }

    /// `zM`.
    pub(crate) fn close_all_levels(&mut self) {
        self.level = 0;
        self.enabled = true;
        self.apply_level();
    }

    /// `zR`.
    pub(crate) fn open_all_levels(&mut self) {
        self.level = tree::deepest(&self.tree);
        self.apply_level();
    }

    /// `zm`.
    pub(crate) fn fold_more(&mut self, count: usize) {
        self.level = self.level.saturating_sub(count);
        self.enabled = true;
        self.apply_level();
    }

    /// `zr`.
    pub(crate) fn fold_less(&mut self, count: usize) {
        let level = self
            .level
            .saturating_add(count)
            .min(tree::deepest(&self.tree));
        if level != self.level {
            self.level = level;
            self.apply_level();
        }
    }

    /// `zX`, and `zx` before it opens the cursor line.
    pub(crate) fn reapply_level(&mut self) {
        self.enabled = true;
        self.apply_level();
    }

    /// Where `zj`, `zk`, `[z` and `]z` go from `line`.
    pub(crate) fn step_from(&self, line: usize, to_neighbor: bool, forward: bool) -> Option<usize> {
        let level = self.enabled.then_some(self.level);
        tree::step_from(&self.tree, line as isize, to_neighbor, forward, level)
            .map(|line| line as usize)
    }

    /// Vim's `foldMarkAdjust`.
    pub(crate) fn mark_adjust(&mut self, mut by: Shift, typed_line: bool) {
        if self.tree.is_empty() {
            return;
        }
        if by.amount.is_none() && by.last >= by.first && by.last - by.first >= -by.after {
            by.last = by.first - by.after - 1;
        }
        by.last = by.last.max(by.first);
        tree::shift(&mut self.tree, by, typed_line);
        self.refresh();
    }

    /// Vim's `foldMoveRange`: lines `first..=last` went below line `dest`,
    /// further down.
    pub(crate) fn move_lines(&mut self, first: usize, last: usize, dest: usize) {
        if self.tree.is_empty() {
            return;
        }
        tree::move_range(&mut self.tree, first as isize, last as isize, dest as isize);
        self.refresh();
    }
}

/// The folds of every window that showed a buffer, by window id.
#[derive(Debug, Default)]
pub(crate) struct FoldStore {
    windows: Vec<(u64, WindowFolds)>,
    /// The window a new one copies from.
    recent: u64,
}

impl FoldStore {
    fn position(&self, window: u64) -> Option<usize> {
        self.windows.iter().position(|(id, _)| *id == window)
    }

    /// The folds `window` shows: its own, or those of the window that last
    /// changed any.
    pub(crate) fn get(&self, window: u64) -> Option<&WindowFolds> {
        self.position(window)
            .or_else(|| self.position(self.recent))
            .map(|idx| &self.windows[idx].1)
    }

    /// Give each of `windows` its own folds before one of them changes, and
    /// forget the windows that are gone.
    pub(crate) fn settle(&mut self, windows: &[u64]) {
        let fallback = self.get(self.recent).cloned().unwrap_or_default();
        let recent = self.recent;
        self.windows
            .retain(|(id, _)| *id == recent || windows.contains(id));
        for &window in windows {
            if self.position(window).is_none() {
                self.windows.push((window, fallback.clone()));
            }
        }
    }

    /// The own folds of `window`, which [`FoldStore::settle`] gave it.
    pub(crate) fn own_mut(&mut self, window: u64) -> &mut WindowFolds {
        let idx = self.position(window).unwrap_or_else(|| {
            self.windows.push((window, WindowFolds::default()));
            self.windows.len() - 1
        });
        self.recent = window;
        &mut self.windows[idx].1
    }

    /// A split: `to` starts with what `from` has.
    pub(crate) fn copy(&mut self, from: u64, to: u64) {
        if let Some(folds) = self.get(from).cloned() {
            self.windows.push((to, folds));
        }
    }

    pub(crate) fn each_mut(&mut self) -> impl Iterator<Item = &mut WindowFolds> {
        self.windows.iter_mut().map(|(_, folds)| folds)
    }

    pub(crate) fn clear(&mut self) {
        self.windows.clear();
    }
}
