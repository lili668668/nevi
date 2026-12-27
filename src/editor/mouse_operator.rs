//! An operator finished by a left click: the click is an exclusive charwise
//! motion (`:h <LeftMouse>`), inclusive when it lands past the end of a line.

use super::reflow::Format;
use super::text_object::{Pos, is_blank};
use super::{Cursor, Editor};
use crate::input::{Motion, Operator};

type Position = (usize, usize);

#[derive(Debug, Clone, Copy)]
enum Span {
    Empty,
    /// Inclusive; an end column equal to the line length is its line break.
    Chars(Position, Position),
    Lines(usize, usize),
}

impl Editor {
    /// Apply `op` from the cursor to the clicked cell of the active pane.
    pub(crate) fn operate_to_click(
        &mut self,
        op: Operator,
        register: Option<char>,
        screen_col: u16,
        screen_row: u16,
    ) {
        let Some((target, past_end)) = self.click_target(screen_col, screen_row) else {
            return;
        };
        if self.forced_motion.is_some() {
            let motion = Motion::Place {
                line: target.0,
                col: target.1,
                linewise: false,
                inclusive: past_end,
            };
            self.operate_motion(op, motion, 1, register);
            self.sync_active_pane_view();
            return;
        }
        let cursor = (self.cursor.line, self.cursor.col);
        let (mut start, mut end) = (cursor.min(target), cursor.max(target));
        let mut past_end = past_end;
        if target > cursor {
            let at = |(line, col)| Pos { line, col };
            let (from, to, inclusive) = self.cover_folds(at(start), at(end), past_end, false);
            (start, end) = ((from.line, from.col), (to.line, to.col));
            past_end = inclusive;
        }
        let mut span = self.click_span(start, end, past_end);
        if matches!(op, Operator::Delete) {
            span = self.whole_lines_for_delete(span, end, past_end);
        }
        self.cursor = Cursor {
            line: start.0,
            col: start.1,
        };
        self.desired_col = None;

        let (first, last) = match span {
            Span::Empty => (start.0, start.0),
            Span::Chars(from, to) => (from.0, to.0),
            Span::Lines(first, last) => (first, last),
        };
        match op {
            Operator::Delete => match span {
                Span::Empty => {}
                Span::Chars(from, to) => self.delete_span(from, to, register),
                Span::Lines(..) => {
                    self.cursor.line = first;
                    self.delete_line(last - first + 1, register);
                    self.cursor.col = self.indent_width_in_chars(self.cursor.line);
                }
            },
            Operator::Change => match span {
                Span::Empty => {
                    self.begin_change();
                    self.enter_insert_mode_at_change(start.0, start.1);
                }
                Span::Chars(from, to) => self.change_span(from, to, register),
                Span::Lines(..) => {
                    self.cursor.line = first;
                    self.change_line(last - first + 1, register);
                }
            },
            Operator::Yank => match span {
                Span::Empty => self
                    .registers
                    .yank(register, super::RegisterContent::Chars(String::new())),
                Span::Chars(from, to) => self.yank_span(from, to, register),
                Span::Lines(..) => {
                    self.cursor.line = first;
                    self.yank_line(last - first + 1, register);
                }
            },
            Operator::Filter => {
                self.begin_filter((first, self.cursor.col), last);
            }
            indent @ (Operator::Indent | Operator::Dedent | Operator::AutoIndent) => {
                match indent {
                    Operator::Indent => self.indent_lines(first, last),
                    Operator::Dedent => self.dedent_lines(first, last),
                    _ => self.auto_indent_lines(first, last),
                }
                // Neovim leaves the cursor in the clicked column.
                self.cursor = Cursor {
                    line: first,
                    col: target.1,
                };
            }
            Operator::Case(case) => {
                match span {
                    // Vim's empty region in column 1 changes the whole line,
                    // except on the first line of the buffer.
                    Span::Empty if start.1 == 0 => {
                        let end = if start.0 == 0 {
                            0
                        } else {
                            self.last_col_with_break(start.0)
                        };
                        self.transform_case(start.0, 0, start.0, end, case);
                    }
                    Span::Empty => {}
                    Span::Chars(from, to) => {
                        self.transform_case(from.0, from.1, to.0, to.1, case);
                    }
                    Span::Lines(..) => {
                        let end = self.last_col_with_break(last);
                        self.transform_case(first, 0, last, end, case);
                    }
                }
                self.cursor = Cursor {
                    line: start.0,
                    col: start.1,
                };
            }
            Operator::Format { keep_cursor } => {
                self.format(Format {
                    first,
                    last,
                    start_col: start.1,
                    cursor,
                    end_adjusted: false,
                    keep_cursor,
                });
            }
            Operator::Fold => {
                self.create_fold(first, last);
                self.cursor = Cursor {
                    line: first,
                    col: start.1,
                };
            }
            Operator::Comment => {
                if !matches!(span, Span::Empty) {
                    self.cursor.line = first;
                    self.toggle_comment_lines(first, last);
                }
            }
        }
        self.clamp_cursor();
        self.scroll_to_cursor();
        self.sync_active_pane_view();
    }

    /// The clicked character, and whether the click was past the line's end.
    fn click_target(&self, screen_col: u16, screen_row: u16) -> Option<(Position, bool)> {
        let pane = self.active_pane;
        let (line, col) = self.position_for_mouse(pane, screen_col, screen_row, true)?;
        let len = self.buffer().line_len(line);
        let past_end = if len == 0 {
            self.text_cell(pane, screen_col) > 0
        } else {
            col >= len
        };
        Some(((line, col.min(self.buffer().last_char_col(line))), past_end))
    }

    /// The text between two positions, with Vim's `:h exclusive` adjustments.
    fn click_span(&self, start: Position, end: Position, inclusive: bool) -> Span {
        let len = |line| self.buffer().line_len(line);
        if inclusive {
            return match end {
                _ if start == end && len(start.0) == 0 => Span::Empty,
                (line, _) if line > start.0 && len(line) == 0 => {
                    Span::Chars(start, (line - 1, len(line - 1)))
                }
                (line, col) if col < len(line) => {
                    Span::Chars(start, (line, self.buffer().char_end(line, col) - 1))
                }
                _ => Span::Chars(start, end),
            };
        }
        if start == end {
            return Span::Empty;
        }
        if end.1 > 0 {
            return Span::Chars(start, (end.0, end.1 - 1));
        }
        let previous = end.0 - 1;
        if start.1 <= self.indent_width_in_chars(start.0) {
            Span::Lines(start.0, previous)
        } else if len(previous) > 0 {
            Span::Chars(start, (previous, len(previous) - 1))
        } else {
            Span::Chars(start, (previous - 1, len(previous - 1)))
        }
    }

    /// `:h d`: a delete over several lines that leaves only blanks on either
    /// side takes the whole lines.
    fn whole_lines_for_delete(&self, span: Span, end: Position, inclusive: bool) -> Span {
        let Span::Chars(from, to) = span else {
            return span;
        };
        let blank_after = self
            .buffer()
            .line(to.0)
            .is_none_or(|line| line.chars().skip(to.1 + 1).all(char::is_whitespace));
        // An empty last line counts as covered, though the span stops short.
        let last = if inclusive && self.buffer().line_len(end.0) == 0 {
            end.0
        } else {
            to.0
        };
        if last > from.0 && from.1 <= self.indent_width_in_chars(from.0) && blank_after {
            Span::Lines(from.0, last)
        } else {
            span
        }
    }

    fn last_col_with_break(&self, line: usize) -> usize {
        self.buffers[self.current_buffer_idx]
            .line_len_including_newline(line)
            .saturating_sub(1)
    }

    fn indent_width_in_chars(&self, line: usize) -> usize {
        self.buffer().line(line).map_or(0, |text| {
            text.chars().take_while(|ch| is_blank(*ch)).count()
        })
    }
}
