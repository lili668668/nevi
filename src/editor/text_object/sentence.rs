use super::walker::{Pos, Walker, is_blank};
use crate::editor::Mode;

impl Walker<'_> {
    fn find_first_blank(&self, pos: &mut Pos) {
        while self.decl(pos) != -1 {
            if !is_blank(self.gchar(*pos)) {
                self.incl(pos);
                break;
            }
        }
    }

    /// Alternate between sentences and the white space separating them.
    fn findsent_forward(&mut self, mut count: usize, mut at_start: bool) {
        let mut seen = [None; 2];
        while count > 0 {
            count -= 1;
            self.findsent(true, 1);
            if at_start {
                let mut pos = self.cursor;
                self.find_first_blank(&mut pos);
                self.cursor = pos;
            }
            if count == 0 || at_start {
                self.decl_cursor();
            }
            at_start = !at_start;
            // Stuck at the end of the buffer: a huge count changes nothing more.
            if seen[count % 2] == Some(self.cursor) && count > 3 {
                count = count % 2 + 2;
            }
            seen[count % 2] = Some(self.cursor);
        }
    }

    /// `is` and `as` (Neovim's `current_sent`).
    pub(super) fn current_sent(&mut self, count: usize, include: bool) -> bool {
        let mut start = self.cursor;
        let mut pos = start;
        self.findsent(true, 1);

        if self.anchor.is_some_and(|anchor| anchor != start) {
            self.extend_sentence(start, pos, count, include);
            return true;
        }

        while is_blank(self.gchar(pos)) {
            self.incl(&mut pos);
        }
        let start_blank = pos == self.cursor;
        if start_blank {
            self.find_first_blank(&mut start);
        } else {
            self.findsent(false, 1);
            start = self.cursor;
        }
        let ncount = if include {
            count.saturating_mul(2)
        } else {
            count - usize::from(start_blank)
        };
        if ncount > 0 {
            self.findsent_forward(ncount, true);
        } else {
            self.decl_cursor();
        }

        if include {
            if start_blank {
                let mut pos = self.cursor;
                self.find_first_blank(&mut pos);
                self.cursor = pos;
                if is_blank(self.gchar_cursor()) {
                    self.decl_cursor();
                }
            } else if !is_blank(self.gchar_cursor()) {
                self.find_first_blank(&mut start);
            }
        }

        if self.anchor.is_some() {
            // Do not get stuck with `is` on a single space before a sentence.
            if start == self.cursor {
                self.extend_sentence(start, pos, count, include);
                return true;
            }
            self.anchor = Some(start);
            self.mode = Mode::Visual;
        } else {
            self.inclusive = self.incl_cursor() == -1;
            self.start = start;
        }
        true
    }

    fn extend_sentence(&mut self, start: Pos, mut pos: Pos, mut count: usize, include: bool) {
        if include {
            count = count.saturating_mul(2);
        }
        if self.anchor.is_some_and(|anchor| start < anchor) {
            let mut at_start = true;
            self.decl(&mut pos);
            while pos < self.cursor {
                if !is_blank(self.gchar(pos)) {
                    at_start = false;
                    break;
                }
                self.incl(&mut pos);
            }
            if !at_start {
                self.findsent(false, 1);
                if self.cursor == start {
                    at_start = true;
                } else {
                    self.findsent(true, 1);
                }
            }
            while count > 0 {
                count -= 1;
                let before = self.cursor;
                if at_start {
                    let mut pos = self.cursor;
                    self.find_first_blank(&mut pos);
                    self.cursor = pos;
                }
                let c = self.gchar_cursor();
                if !at_start || (!include && !is_blank(c)) {
                    self.findsent(false, 1);
                }
                at_start = !at_start;
                if before == self.cursor && before == Pos::default() {
                    break;
                }
            }
        } else {
            self.incl(&mut pos);
            let mut at_start = true;
            if pos != self.cursor {
                at_start = false;
                while pos < self.cursor {
                    if !is_blank(self.gchar(pos)) {
                        at_start = true;
                        break;
                    }
                    self.incl(&mut pos);
                }
                if at_start {
                    self.findsent(false, 1);
                } else {
                    self.cursor = start;
                }
            }
            self.findsent_forward(count, at_start);
        }
    }
}
