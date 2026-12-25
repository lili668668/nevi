use super::walker::{Pos, Walker};
use crate::editor::Mode;

impl Walker<'_> {
    /// `ip` and `ap` (Neovim's `current_par`). Line numbers are 1-based here.
    pub(super) fn current_par(&mut self, count: usize, include: bool) -> bool {
        let last = self.line_count();
        let white = |line: usize| self.line_is_white(line - 1);
        let mut start = self.cursor.line + 1;

        if self.anchor.is_some_and(|a| a.line != self.cursor.line) {
            return self.extend_paragraph(start, count, include);
        }

        let white_in_front = white(start);
        while start > 1 {
            let stop = if white_in_front {
                !white(start - 1)
            } else {
                white(start - 1) || self.starts_paragraph(start - 1)
            };
            if stop {
                break;
            }
            start -= 1;
        }

        let mut end = start;
        while end <= last && white(end) {
            end += 1;
        }
        end -= 1;
        let mut remaining = count - usize::from(!include && white_in_front);
        while remaining > 0 {
            remaining -= 1;
            if end == last {
                return false;
            }
            let white_next = !include && white(end + 1);
            if include || !white_next {
                end += 1;
                while end < last && !white(end + 1) && !self.starts_paragraph(end) {
                    end += 1;
                }
            }
            if remaining == 0 && white_in_front && include {
                break;
            }
            if include || white_next {
                while end < last && white(end + 1) {
                    end += 1;
                }
            }
        }

        // `ap` without trailing blank lines takes the leading ones.
        if include && !white_in_front && !white(end) {
            while start > 1 && white(start - 1) {
                start -= 1;
            }
        }

        if let Some(anchor) = self.anchor {
            // `Vipip` on a single blank line would otherwise never grow.
            if self.mode == Mode::VisualLine && start == self.cursor.line + 1 {
                return self.extend_paragraph(start, count, include);
            }
            if anchor.line != start - 1 {
                self.anchor = Some(Pos {
                    line: start - 1,
                    col: 0,
                });
            }
            self.mode = Mode::VisualLine;
        } else {
            self.start = Pos {
                line: start - 1,
                col: 0,
            };
            self.linewise = true;
        }
        self.cursor = Pos {
            line: end - 1,
            col: 0,
        };
        true
    }

    fn extend_paragraph(&mut self, mut line: usize, count: usize, include: bool) -> bool {
        let last = self.line_count();
        let white = |line: usize| self.line_is_white(line - 1);
        let backward = self.anchor.is_some_and(|a| line < a.line + 1);
        let edge = if backward { 1 } else { last };
        let next = |line: usize| if backward { line - 1 } else { line + 1 };
        let mut found = true;

        for _ in 0..count {
            if line == edge {
                found = false;
                break;
            }
            let mut previous = None;
            for _ in 0..2 {
                let before = line;
                line = next(line);
                let is_white = white(line);
                if previous == Some(is_white) {
                    line = before;
                    break;
                }
                while line != edge
                    && is_white == white(next(line))
                    && (is_white || !self.starts_paragraph(if backward { line - 1 } else { line }))
                {
                    line = next(line);
                }
                if !include || line == edge {
                    break;
                }
                previous = Some(is_white);
            }
        }

        self.cursor = Pos {
            line: line - 1,
            col: 0,
        };
        found
    }
}
