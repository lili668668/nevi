//! The lines `:g` marked and has not run its command on yet. A mark goes with
//! its line, and is lost when the line is deleted, joined or moved.

use ropey::Rope;

const MARKED: char = '1';
const UNMARKED: char = '0';

#[derive(Debug, Clone)]
pub(crate) struct MarkedLines {
    /// A character for each line, so that lines come and go cheaply.
    lines: Rope,
    /// No line above this one is marked.
    from: usize,
}

impl MarkedLines {
    pub(crate) fn new(marked: impl IntoIterator<Item = bool>) -> Self {
        let text: String = marked
            .into_iter()
            .map(|marked| if marked { MARKED } else { UNMARKED })
            .collect();
        MarkedLines {
            lines: Rope::from_str(&text),
            from: 0,
        }
    }

    /// `removed` lines from `first` made way for `added` unmarked ones; the
    /// first `kept` of them are still there.
    pub(crate) fn replace(&mut self, first: usize, removed: usize, added: usize, kept: usize) {
        let length = self.lines.len_chars();
        let start = (first + kept).min(length);
        let end = (first + removed).min(length);
        if start < end {
            self.lines.remove(start..end);
            if self.from >= end {
                self.from -= end - start;
            } else {
                self.from = self.from.min(start);
            }
        }
        let new = added.saturating_sub(kept);
        if new > 0 {
            self.lines.insert(start, &UNMARKED.to_string().repeat(new));
            if self.from > start {
                self.from += new;
            }
        }
    }

    /// Unmark the first marked line and return it.
    pub(crate) fn take_first(&mut self) -> Option<usize> {
        let found = self
            .lines
            .chars_at(self.from.min(self.lines.len_chars()))
            .position(|ch| ch == MARKED);
        let Some(skipped) = found else {
            self.from = self.lines.len_chars();
            return None;
        };
        let line = self.from + skipped;
        self.lines.remove(line..line + 1);
        self.lines.insert_char(line, UNMARKED);
        self.from = line + 1;
        Some(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_follow_their_lines() {
        let mut marked = MarkedLines::new([false, true, false, true, true]);
        assert_eq!(marked.take_first(), Some(1));
        // The line it took is deleted, which takes the next one up.
        marked.replace(1, 1, 0, 0);
        // A line put in above, as `:m0` does.
        marked.replace(0, 0, 1, 0);
        assert_eq!(marked.take_first(), Some(3));
        marked.replace(3, 2, 0, 0);
        assert_eq!(marked.take_first(), None);
    }
}
