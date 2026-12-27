//! `J`, `gJ` and their Visual mode forms.

use super::{Change, Editor, MarkEffect, last_addressable_line};

/// The blank line of a CRLF file, whose CR is part of the line ending.
const BLANK_CRLF_LINE: &str = "\r\n";

/// Vim puts no space after a blank, before a `)` or an empty line, or onto
/// nothing.
fn joins_with_space(joined_len: usize, previous_end: Option<char>, next: Option<char>) -> bool {
    joined_len > 0 && !matches!(previous_end, Some(' ' | '\t')) && !matches!(next, None | Some(')'))
}

impl Editor {
    /// `J` on one line. `previous_end` is the last character of the text the
    /// join before added, or of the first line, and the result is the same for
    /// this one: after an empty line Vim adds the space again.
    fn join_next_line(&mut self, previous_end: Option<char>) -> Option<char> {
        // The addressable count leaves out the rope's trailing sentinel, which
        // a join must not eat along with the file's final newline.
        if self.cursor.line >= last_addressable_line(self.buffer()) {
            return previous_end;
        }

        let current_line_len = self.buffers[self.current_buffer_idx].line_len(self.cursor.line);
        let next_line: String = self.buffers[self.current_buffer_idx]
            .line(self.cursor.line + 1)
            .map(|l| l.chars().collect())
            .unwrap_or_default();
        let leading_ws =
            if next_line == BLANK_CRLF_LINE && self.buffer().has_dos_cr(self.cursor.line + 1) {
                1
            } else {
                next_line
                    .chars()
                    .take_while(|c| matches!(c, ' ' | '\t'))
                    .count()
            };
        let joined_text = next_line.chars().skip(leading_ws).filter(|&c| c != '\n');
        let next_start = joined_text.clone().next();
        let next_end = joined_text.last();
        let adds_space = joins_with_space(current_line_len, previous_end, next_start);

        self.begin_change();
        let trimmed = leading_ws as isize - isize::from(adds_space);
        self.record_change(
            Change::delete(self.cursor.line, current_line_len, "\n".to_string())
                .with_mark_effect(MarkEffect::Joined { trimmed }),
        );
        if leading_ws > 0 {
            let ws: String = next_line.chars().take(leading_ws).collect();
            self.record_change(Change::delete(self.cursor.line, current_line_len, ws));
        }
        if adds_space {
            self.record_change(Change::insert(
                self.cursor.line,
                current_line_len,
                " ".to_string(),
            ));
        }

        for _ in 0..=leading_ws {
            self.buffers[self.current_buffer_idx].delete_char(self.cursor.line, current_line_len);
        }
        if adds_space {
            self.buffers[self.current_buffer_idx].insert_char(
                self.cursor.line,
                current_line_len,
                ' ',
            );
        }
        self.cursor.col = current_line_len;

        self.set_join_marks(current_line_len);
        self.list_change_at(self.cursor.line + 1);
        self.undo_stack.end_undo_group();
        self.clamp_cursor();
        next_end
    }

    /// `J` and `gJ` have no line to join on the last one. That fails, unless
    /// the count asked for more than two lines: Vim then joins the one line
    /// there is, which puts the cursor on its first column.
    fn cannot_join(&mut self, count: usize) -> bool {
        if self.cursor.line < last_addressable_line(self.buffer()) {
            return false;
        }
        if count <= 2 {
            self.fail_command();
        } else {
            self.keep_undo_step();
            self.cursor.col = 0;
        }
        true
    }

    /// Vim's marks after J and gJ: `'[` at the end of the first line's
    /// original text, `']` at the end of the joined line.
    fn set_join_marks(&mut self, first_line_len: usize) {
        let line = self.cursor.line;
        let joined_len = self.buffers[self.current_buffer_idx].line_len(line);
        self.undo_stack
            .set_op_marks((line, first_line_len), (line, joined_len));
    }

    /// Join count lines total, matching Vim's J count behavior.
    pub fn join_lines_count(&mut self, count: usize) {
        if self.cannot_join(count) {
            return;
        }
        let joins = count.max(2).saturating_sub(1);
        // One change for the whole count, so a single undo restores every
        // line like Vim; each join opens its own group otherwise.
        let first_line_len = self.buffers[self.current_buffer_idx].line_len(self.cursor.line);
        let mut previous_end = first_line_len
            .checked_sub(1)
            .and_then(|col| self.buffers[self.current_buffer_idx].char_at(self.cursor.line, col));
        self.undo_stack
            .begin_compound_group(self.cursor.line, self.cursor.col);
        for _ in 0..joins {
            let before = self.buffers[self.current_buffer_idx].len_lines();
            previous_end = self.join_next_line(previous_end);
            if self.buffers[self.current_buffer_idx].len_lines() == before {
                break;
            }
        }
        self.set_join_marks(first_line_len);
        self.undo_stack.end_compound_group();
    }

    /// Join current line with next line without inserting space (gJ command)
    fn join_next_line_as_is(&mut self) {
        if self.cursor.line >= last_addressable_line(self.buffer()) {
            return;
        }

        let current_line_len = self.buffers[self.current_buffer_idx].line_len(self.cursor.line);
        self.begin_change();
        self.record_change(
            Change::delete(self.cursor.line, current_line_len, "\n".to_string())
                .with_mark_effect(MarkEffect::Charwise),
        );
        self.buffers[self.current_buffer_idx].delete_char(self.cursor.line, current_line_len);
        self.cursor.col = current_line_len;

        self.set_join_marks(current_line_len);
        self.list_change_at(self.cursor.line + 1);
        self.undo_stack.end_undo_group();
        self.clamp_cursor();
    }

    /// Join count lines total without inserting spaces, matching gJ with count.
    pub fn join_lines_no_space_count(&mut self, count: usize) {
        if self.cannot_join(count) {
            return;
        }
        let joins = count.max(2).saturating_sub(1);
        let first_line_len = self.buffers[self.current_buffer_idx].line_len(self.cursor.line);
        self.undo_stack
            .begin_compound_group(self.cursor.line, self.cursor.col);
        for _ in 0..joins {
            let before = self.buffers[self.current_buffer_idx].len_lines();
            self.join_next_line_as_is();
            if self.buffers[self.current_buffer_idx].len_lines() == before {
                break;
            }
        }
        self.set_join_marks(first_line_len);
        self.undo_stack.end_compound_group();
    }

    /// `{Visual}J` / `{Visual}gJ`: join the selected lines, at least two.
    pub fn join_visual(&mut self, with_spaces: bool) {
        self.dot_repeat.mark_operator();
        let (start_line, _, end_line, _) = self.get_visual_range();
        let count = (end_line - start_line + 1).max(2);
        let start_col = self.selection_start_col();
        self.exit_visual_mode();
        self.cursor.line = start_line;
        self.cursor.col = start_col;
        if with_spaces {
            self.join_lines_count(count);
        } else {
            self.join_lines_no_space_count(count);
        }
    }
}
