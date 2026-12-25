use super::walker::{Pos, Walker};
use crate::editor::Mode;

impl Walker<'_> {
    /// `iw`, `aw`, `iW` and `aW` (Neovim's `current_word`).
    pub(super) fn current_word(&mut self, mut count: usize, include: bool, big: bool) -> bool {
        let mut inclusive = true;
        let mut include_white = false;
        let mut start = Pos { line: 0, col: 0 };
        let visual = self.anchor.is_some();

        if !visual || self.anchor == Some(self.cursor) {
            self.back_in_line(big);
            start = self.cursor;
            if (self.class(big) == 0) == include {
                if !self.end_word(big, 1, true, true) {
                    return false;
                }
            } else {
                self.fwd_word(big, 1, true);
                if self.cursor.col == 0 {
                    self.decl_cursor();
                } else {
                    self.oneleft();
                }
                include_white = include;
            }
            if visual {
                self.anchor = Some(start);
            } else {
                self.start = start;
            }
            count -= 1;
        }

        while count > 0 {
            inclusive = true;
            if self.anchor.is_some_and(|anchor| self.cursor < anchor) {
                if self.decl_cursor() == -1 {
                    return false;
                }
                if include != (self.class(big) != 0) {
                    if !self.bck_word(big, 1, true) {
                        return false;
                    }
                } else {
                    if !self.bckend_word(big, 1, true) {
                        return false;
                    }
                    self.incl_cursor();
                }
            } else {
                if self.incl_cursor() == -1 {
                    return false;
                }
                if include != (self.class(big) == 0) {
                    if !self.fwd_word(big, 1, true) && count > 1 {
                        return false;
                    }
                    if !self.oneleft() {
                        inclusive = false;
                    }
                } else if !self.end_word(big, 1, true, true) {
                    return false;
                }
            }
            count -= 1;
        }

        // Without trailing white space, `aw` takes the leading white space
        // instead, but never the indent.
        if include_white && (self.class(big) != 0 || (self.cursor.col == 0 && !inclusive)) {
            let end = self.cursor;
            self.cursor = start;
            if self.oneleft() {
                self.back_in_line(big);
                if self.class(big) == 0 && self.cursor.col > 0 {
                    if visual {
                        self.anchor = Some(self.cursor);
                    } else {
                        self.start = self.cursor;
                    }
                }
            }
            self.cursor = end;
        }

        if visual {
            if self.mode == Mode::VisualLine {
                self.mode = Mode::Visual;
            }
        } else {
            self.inclusive = inclusive;
        }
        true
    }
}
