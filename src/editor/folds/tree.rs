//! The nested folds of one window: Vim's `fold_T` arrays (fold.c).

/// Whether a fold was opened or closed by hand, or follows 'foldlevel'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum State {
    Open,
    Closed,
    Level,
}

/// A fold. `top` counts from the first line of the fold around it.
#[derive(Debug, Clone)]
pub(super) struct Fold {
    pub top: isize,
    pub len: isize,
    pub state: State,
    pub nested: Vec<Fold>,
}

impl Fold {
    fn end(&self) -> isize {
        self.top + self.len - 1
    }

    /// Vim's `check_closed`: from the first fold that follows 'foldlevel'
    /// down, `depth` decides.
    pub(super) fn closed(&self, by_level: &mut bool, depth: usize, level: usize) -> bool {
        if *by_level || self.state == State::Level {
            *by_level = true;
            depth >= level
        } else {
            self.state == State::Closed
        }
    }
}

/// Vim's `foldFind`: the fold holding `line`, or where the next one is.
pub(super) fn find(folds: &[Fold], line: isize) -> Result<usize, usize> {
    let next = folds.partition_point(|fold| fold.end() < line);
    match folds.get(next) {
        Some(fold) if fold.top <= line => Ok(next),
        _ => Err(next),
    }
}

/// The number of folds around the most deeply nested line.
pub(super) fn deepest(folds: &[Fold]) -> usize {
    folds
        .iter()
        .map(|fold| 1 + deepest(&fold.nested))
        .max()
        .unwrap_or(0)
}

/// The number of folds around `line`.
#[cfg(test)]
pub(super) fn depth_at(mut folds: &[Fold], mut line: isize) -> usize {
    let mut depth = 0;
    while let Ok(idx) = find(folds, line) {
        line -= folds[idx].top;
        folds = &folds[idx].nested;
        depth += 1;
    }
    depth
}

/// Vim's `foldCreate`: a new closed fold over `start..=end`, taking in the
/// folds it covers and growing over the ones it cuts. Returns whether the
/// folds around it would leave it open under 'foldlevel', and whether
/// 'foldlevel' governs them.
pub(super) fn create(
    folds: &mut Vec<Fold>,
    mut start: isize,
    mut end: isize,
    level: usize,
) -> (bool, bool) {
    let mut gap = folds;
    let mut by_level = false;
    let mut closed = false;
    let mut depth = 0;
    let at = loop {
        let idx = match find(gap, start) {
            Ok(idx) => idx,
            Err(idx) => break idx,
        };
        if gap[idx].top + gap[idx].len <= end {
            break idx;
        }
        closed |= gap[idx].closed(&mut by_level, depth, level);
        start -= gap[idx].top;
        end -= gap[idx].top;
        gap = &mut gap[idx].nested;
        depth += 1;
    };
    let count = gap[at..].iter().take_while(|fold| fold.top <= end).count();
    if count > 0 {
        start = start.min(gap[at].top);
        end = end.max(gap[at + count - 1].end());
    }
    let mut nested: Vec<Fold> = gap.drain(at..at + count).collect();
    nested.iter_mut().for_each(|fold| fold.top -= start);
    gap.insert(
        at,
        Fold {
            top: start,
            len: end - start + 1,
            state: State::Closed,
            nested,
        },
    );
    (by_level && !closed && depth < level, by_level)
}

fn remove(folds: &mut Vec<Fold>, idx: usize, recursive: bool) {
    let fold = folds.remove(idx);
    if recursive {
        return;
    }
    let moved = fold.nested.into_iter().map(|mut nested| {
        nested.top += fold.top;
        if fold.state == State::Level {
            nested.state = State::Level;
        }
        nested
    });
    folds.splice(idx..idx, moved);
}

/// Vim's `deleteFold`: from each line of `start..=end`, the deepest fold
/// that shows there. False when there was none.
pub(super) fn delete(
    folds: &mut Vec<Fold>,
    start: isize,
    end: isize,
    recursive: bool,
    level: usize,
) -> bool {
    let mut line = start;
    let mut deleted = false;
    while line <= end {
        let mut path = Vec::new();
        let mut gap = &*folds;
        let mut offset = 0;
        let mut by_level = false;
        while let Ok(idx) = find(gap, line - offset) {
            path.push(idx);
            let fold = &gap[idx];
            if fold.closed(&mut by_level, path.len() - 1, level) {
                break;
            }
            offset += fold.top;
            gap = &fold.nested;
        }
        let Some(idx) = path.pop() else {
            line += 1;
            continue;
        };
        let mut gap = &mut *folds;
        let mut offset = 0;
        for step in path {
            offset += gap[step].top;
            gap = &mut gap[step].nested;
        }
        line = offset + gap[idx].top + gap[idx].len;
        remove(gap, idx, recursive);
        deleted = true;
    }
    deleted
}

/// What opening or closing at a line came to.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Outcome {
    /// A fold is there.
    pub found: bool,
    /// A fold was opened or closed.
    pub changed: bool,
}

fn open_all(fold: &mut Fold) {
    for nested in &mut fold.nested {
        open_all(nested);
        nested.state = State::Open;
    }
}

/// Vim's `setManualFoldWin`: open the outermost closed fold at `line`, or
/// close the deepest open one; `recursive` does all of them.
pub(super) fn set_at(
    folds: &mut [Fold],
    line: isize,
    opening: bool,
    recursive: bool,
    level: usize,
) -> Outcome {
    let mut outcome = Outcome::default();
    let mut path = Vec::new();
    let mut open = 0;
    let mut gap = &mut *folds;
    let mut offset = 0;
    let mut by_level = false;
    while let Ok(idx) = find(gap, line - offset) {
        outcome.found = true;
        let fold = &mut gap[idx];
        if by_level || fold.state == State::Level {
            by_level = true;
            fold.state = if path.len() >= level {
                State::Closed
            } else {
                State::Open
            };
            fold.nested
                .iter_mut()
                .for_each(|nested| nested.state = State::Level);
        }
        path.push(idx);
        if !opening && recursive {
            outcome.changed |= fold.state != State::Closed;
            fold.state = State::Closed;
        } else if fold.state == State::Closed {
            if opening {
                fold.state = State::Open;
                outcome.changed = true;
                if recursive {
                    open_all(fold);
                }
            }
            break;
        }
        open = path.len();
        offset += fold.top;
        gap = &mut gap[idx].nested;
    }
    if !opening && open > 0 {
        let mut gap = folds;
        for &step in &path[..open - 1] {
            gap = &mut gap[step].nested;
        }
        gap[path[open - 1]].state = State::Closed;
        outcome.changed = true;
    }
    outcome
}

/// Vim's `foldMoveTo`: where `zj` and `zk` (`to_neighbor`) or `[z` and `]z`
/// go from `line`. `level` is None while folding is disabled.
pub(super) fn step_from(
    folds: &[Fold],
    line: isize,
    to_neighbor: bool,
    forward: bool,
    level: Option<usize>,
) -> Option<isize> {
    let mut gap = folds;
    let mut offset = 0;
    let mut by_level = false;
    let mut depth = 0;
    let mut found = line;
    loop {
        let idx = match find(gap, line - offset) {
            Ok(idx) => idx,
            Err(next) => {
                if to_neighbor {
                    let neighbor = if forward {
                        gap.get(next).map(|fold| fold.top)
                    } else {
                        next.checked_sub(1).map(|previous| gap[previous].end())
                    };
                    if let Some(target) = neighbor.map(|target| target + offset)
                        && (forward && target > line || !forward && target < line)
                    {
                        found = target;
                    }
                }
                break;
            }
        };
        let fold = &gap[idx];
        let last = level.is_some_and(|level| fold.closed(&mut by_level, depth, level));
        if last && !to_neighbor {
            break;
        }
        if to_neighbor {
            if forward {
                if let Some(next) = gap.get(idx + 1) {
                    let target = next.top + offset;
                    if target > line {
                        found = target;
                    }
                }
            } else if idx > 0 {
                let target = gap[idx - 1].end() + offset;
                if target < line {
                    found = target;
                }
            }
        } else {
            let target = offset + if forward { fold.end() } else { fold.top };
            if (forward && target > line) || (!forward && target < line) {
                found = target;
            }
        }
        if last {
            break;
        }
        gap = &fold.nested;
        offset += fold.top;
        depth += 1;
    }
    (found != line).then_some(found)
}

/// The lines an edit took out or moved, as `mark_adjust()` says it: lines
/// `first..=last` move by `amount`, or are deleted without one, and the lines
/// below move by `after`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shift {
    pub first: isize,
    pub last: isize,
    pub amount: Option<isize>,
    pub after: isize,
}

/// Vim's `foldMarkAdjustRecurse`. `typed_line` is a line typed in Insert
/// mode, which a fold beginning where it goes takes in, unless it is nested.
pub(super) fn shift(folds: &mut Vec<Fold>, by: Shift, typed_line: bool) {
    let Shift {
        first,
        last,
        amount,
        after,
    } = by;
    let top = if typed_line { first + 1 } else { first };
    let mut idx = folds.partition_point(|fold| fold.end() < first);
    while idx < folds.len() {
        let fold = &mut folds[idx];
        let end = fold.end();
        if fold.top > last {
            if after == 0 {
                break;
            }
            fold.top += after;
        } else if fold.top >= top && end <= last {
            match amount {
                Some(amount) => fold.top += amount,
                None => {
                    folds.remove(idx);
                    continue;
                }
            }
        } else if fold.top < top {
            let inner = Shift {
                first: first - fold.top,
                last: last.saturating_sub(fold.top),
                amount,
                after,
            };
            shift(&mut fold.nested, inner, false);
            if end <= last {
                match amount {
                    None => fold.len = first - fold.top,
                    Some(amount) => fold.len = fold.len.saturating_add(amount),
                }
            } else {
                fold.len += after;
            }
        } else {
            let inner_last = last - fold.top;
            match amount {
                None => {
                    let inner = Shift {
                        first: 0,
                        last: inner_last,
                        amount,
                        after: after + (fold.top - top),
                    };
                    shift(&mut fold.nested, inner, false);
                    fold.len -= last - fold.top + 1;
                    fold.top = first;
                }
                Some(amount) => {
                    let inner = Shift {
                        first: 0,
                        last: inner_last,
                        amount: Some(amount),
                        after: after - amount,
                    };
                    shift(&mut fold.nested, inner, false);
                    fold.len += after - amount;
                    fold.top += amount;
                }
            }
        }
        idx += 1;
    }
}

/// Vim's `truncate_fold`: end the fold just above `end + 1`.
fn truncate(fold: &mut Fold, end: isize) {
    let below = Shift {
        first: end + 1 - fold.top,
        last: isize::MAX,
        amount: None,
        after: 0,
    };
    shift(&mut fold.nested, below, false);
    fold.len = end + 1 - fold.top;
}

/// Vim's `foldMoveRange`, for `:m`: lines `first..=last` go below `dest`,
/// which is further down.
pub(super) fn move_range(folds: &mut [Fold], first: isize, last: isize, dest: isize) {
    let range = last - first + 1;
    let distance = dest - last;
    let mut idx = match find(folds, first - 1) {
        Ok(idx) => {
            let fold = &mut folds[idx];
            if fold.end() > dest {
                move_range(
                    &mut fold.nested,
                    first - fold.top,
                    last - fold.top,
                    dest - fold.top,
                );
                return;
            } else if fold.end() > last {
                let inner = Shift {
                    first: first - fold.top,
                    last: last - fold.top,
                    amount: None,
                    after: -range,
                };
                shift(&mut fold.nested, inner, false);
                fold.len -= range;
            } else {
                truncate(fold, first - 1);
            }
            idx + 1
        }
        Err(idx) => idx,
    };
    let Some(fold) = folds.get_mut(idx) else {
        return;
    };
    if fold.top > dest {
        return;
    }
    if fold.top > last {
        while idx < folds.len() && folds[idx].end() <= dest {
            folds[idx].top -= range;
            idx += 1;
        }
        if let Some(fold) = folds.get_mut(idx)
            && fold.top <= dest
        {
            truncate(fold, dest);
            fold.top -= range;
        }
        return;
    }
    if fold.end() > dest {
        let inner = Shift {
            first: last + 1 - fold.top,
            last: dest - fold.top,
            amount: None,
            after: -distance,
        };
        shift(&mut fold.nested, inner, false);
        fold.len -= distance;
        fold.top += distance;
        return;
    }
    let start = idx;
    let mut below = None;
    while idx < folds.len() && folds[idx].top <= dest {
        let fold = &mut folds[idx];
        if fold.top <= last {
            if fold.end() > last {
                truncate(fold, last);
            }
            fold.top += distance;
        } else {
            below.get_or_insert(idx);
            if fold.end() > dest {
                truncate(fold, dest);
            }
            fold.top -= range;
        }
        idx += 1;
    }
    if let Some(below) = below {
        folds[start..idx].rotate_left(below - start);
    }
}
