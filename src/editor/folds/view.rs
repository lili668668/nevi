//! The closed folds of a window, and the screen rows they leave: a closed
//! fold takes one row.

use std::ops::Range;
use std::sync::Arc;

#[derive(Debug)]
struct Closed {
    first: usize,
    last: usize,
    level: usize,
    hidden_before: usize,
}

/// The closed folds that show, in line order. A row is a line as counted
/// with every closed fold as one.
#[derive(Debug, Clone, Default)]
pub(crate) struct ClosedFolds(Arc<Vec<Closed>>);

impl ClosedFolds {
    /// From the outermost closed folds, sorted and apart, each with its fold
    /// level.
    pub(super) fn new(ranges: impl IntoIterator<Item = (usize, usize, usize)>) -> Self {
        let mut hidden_before = 0;
        Self(Arc::new(
            ranges
                .into_iter()
                .map(|(first, last, level)| {
                    let closed = Closed {
                        first,
                        last,
                        level,
                        hidden_before,
                    };
                    hidden_before += last - first;
                    closed
                })
                .collect(),
        ))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The last closed fold starting at or above `line`.
    fn at_or_above(&self, line: usize) -> Option<&Closed> {
        let after = self.0.partition_point(|closed| closed.first <= line);
        after.checked_sub(1).map(|idx| &self.0[idx])
    }

    /// The first and last line of the closed fold holding `line`.
    pub(crate) fn containing(&self, line: usize) -> Option<(usize, usize)> {
        self.at_or_above(line)
            .filter(|closed| line <= closed.last)
            .map(|closed| (closed.first, closed.last))
    }

    /// The fold level of the closed fold holding `line`, 0 outside one.
    pub(crate) fn level(&self, line: usize) -> usize {
        self.at_or_above(line)
            .filter(|closed| line <= closed.last)
            .map_or(0, |closed| closed.level)
    }

    /// The first line of the row `line` is on.
    pub(crate) fn start(&self, line: usize) -> usize {
        self.containing(line).map_or(line, |(first, _)| first)
    }

    /// The last line of the row `line` is on.
    pub(crate) fn end(&self, line: usize) -> usize {
        self.containing(line).map_or(line, |(_, last)| last)
    }

    /// How many rows are above the row `line` is on.
    pub(crate) fn row_of(&self, line: usize) -> usize {
        match self.at_or_above(line) {
            Some(closed) if line <= closed.last => closed.first - closed.hidden_before,
            Some(closed) => line - closed.hidden_before - (closed.last - closed.first),
            None => line,
        }
    }

    /// The first line of row `row`.
    pub(crate) fn line_at_row(&self, row: usize) -> usize {
        let after = self
            .0
            .partition_point(|closed| closed.first - closed.hidden_before < row);
        match after.checked_sub(1) {
            Some(idx) => {
                let closed = &self.0[idx];
                row + closed.hidden_before + (closed.last - closed.first)
            }
            None => row,
        }
    }

    /// The runs of lines that show as themselves in the `rows` screen rows
    /// from `top`, in a buffer of `count` lines.
    pub(crate) fn shown_runs(&self, top: usize, rows: usize, count: usize) -> Vec<Range<usize>> {
        let mut runs: Vec<Range<usize>> = Vec::new();
        let mut line = self.start(top);
        for _ in 0..rows {
            if line >= count {
                break;
            }
            if let Some((_, last)) = self.containing(line) {
                line = last + 1;
                continue;
            }
            match runs.last_mut() {
                Some(run) if run.end == line => run.end += 1,
                _ => runs.push(line..line + 1),
            }
            line += 1;
        }
        runs
    }

    /// Vim's `cursor_down`: `count` rows below `line`, stopping on `last`.
    /// From the last row it goes nowhere.
    pub(crate) fn down(&self, line: usize, count: usize, last: usize) -> usize {
        if self.end(line) >= last {
            return line;
        }
        let row = self.row_of(line).saturating_add(count);
        if row > self.row_of(last) {
            last
        } else {
            self.line_at_row(row)
        }
    }

    /// Vim's `cursor_up`: the first line `count` rows above `line`.
    pub(crate) fn up(&self, line: usize, count: usize) -> usize {
        self.line_at_row(self.row_of(line).saturating_sub(count))
    }
}

#[cfg(test)]
mod tests {
    use super::ClosedFolds;

    #[test]
    fn rows_and_lines_skip_what_closed_folds_hide() {
        let folds = ClosedFolds::new([(2, 4, 1), (6, 6, 1), (7, 9, 2)]);
        let rows: Vec<usize> = (0..12).map(|line| folds.row_of(line)).collect();
        assert_eq!(rows, [0, 1, 2, 2, 2, 3, 4, 5, 5, 5, 6, 7]);
        let lines: Vec<usize> = (0..8).map(|row| folds.line_at_row(row)).collect();
        assert_eq!(lines, [0, 1, 2, 5, 6, 7, 10, 11]);
        assert_eq!(folds.down(3, 1, 11), 5);
        assert_eq!(folds.up(5, 1), 2);
        assert_eq!(folds.down(8, 9, 11), 11);
        assert_eq!((folds.level(5), folds.level(8)), (0, 2));
        assert_eq!(folds.shown_runs(3, 6, 12), [5..6, 10..12]);
        assert_eq!(ClosedFolds::default().shown_runs(3, 6, 5), [3..5]);
    }
}
