//! `J`, `gJ` and their Visual mode forms. Joined onto a comment, a line loses
//! its comment leader, as with `j` in 'formatoptions' (:h fo-table).

use super::reflow::Comments;
use super::{Change, Editor, MarkEffect, last_addressable_line};

/// What a join goes by of the text it adds to.
struct Above {
    /// The last character of what the join before added, or of the first line.
    end: Option<char>,
    /// It is a comment or ends in one.
    in_comment: bool,
}

/// Vim puts no space after a blank, before a `)` or an empty line, or onto
/// nothing.
fn joins_with_space(joined_len: usize, previous_end: Option<char>, next: Option<char>) -> bool {
    joined_len > 0 && !matches!(previous_end, Some(' ' | '\t')) && !matches!(next, None | Some(')'))
}

impl Editor {
    /// `J` on one line, after which `above` tells of the line it added: after
    /// an empty one Vim adds the space again.
    fn join_next_line(&mut self, comments: &Comments, above: &mut Above) {
        // The addressable count leaves out the rope's trailing sentinel, which
        // a join must not eat along with the file's final newline.
        if self.cursor.line >= last_addressable_line(self.buffer()) {
            return;
        }

        let current_line_len = self.buffers[self.current_buffer_idx].line_len(self.cursor.line);
        let next_line: Vec<char> = self.raw_line(self.cursor.line + 1).chars().collect();
        let leader = match above.in_comment {
            true => comments.joined_leader_len(&next_line, true),
            false => 0,
        };
        let removed = leader
            + next_line[leader..]
                .iter()
                .take_while(|c| matches!(c, ' ' | '\t'))
                .count();
        let joined_text = &next_line[removed..];
        let adds_space =
            joins_with_space(current_line_len, above.end, joined_text.first().copied());
        above.end = joined_text.last().copied();
        above.in_comment = comments.ends_in_comment(&next_line);

        self.begin_change();
        self.hold_line_undo();
        let trimmed = removed as isize - isize::from(adds_space);
        self.record_change(
            Change::delete(self.cursor.line, current_line_len, "\n".to_string())
                .with_mark_effect(MarkEffect::Joined { trimmed }),
        );
        if removed > 0 {
            let text: String = next_line[..removed].iter().collect();
            self.record_change(Change::delete(self.cursor.line, current_line_len, text));
        }
        if adds_space {
            self.record_change(Change::insert(
                self.cursor.line,
                current_line_len,
                " ".to_string(),
            ));
        }

        for _ in 0..=removed {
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
        let comments = self.comments_of_buffer();
        let first_line: Vec<char> = self.raw_line(self.cursor.line).chars().collect();
        let mut above = Above {
            end: first_line.last().copied(),
            in_comment: comments.ends_in_comment(&first_line),
        };
        self.undo_stack
            .begin_compound_group(self.cursor.line, self.cursor.col);
        for _ in 0..joins {
            let before = self.buffers[self.current_buffer_idx].len_lines();
            self.join_next_line(&comments, &mut above);
            if self.buffers[self.current_buffer_idx].len_lines() == before {
                break;
            }
        }
        self.set_join_marks(first_line_len);
        self.undo_stack.end_compound_group();
    }

    /// Join current line with next line without inserting space (gJ command),
    /// taking the first `removed` characters of the next one away.
    fn join_next_line_as_is(&mut self, removed: usize) {
        if self.cursor.line >= last_addressable_line(self.buffer()) {
            return;
        }

        let current_line_len = self.buffers[self.current_buffer_idx].line_len(self.cursor.line);
        let leader: String = self
            .raw_line(self.cursor.line + 1)
            .chars()
            .take(removed)
            .collect();
        let effect = match removed {
            0 => MarkEffect::Charwise,
            _ => MarkEffect::Joined {
                trimmed: removed as isize,
            },
        };
        self.begin_change();
        self.hold_line_undo();
        self.record_change(
            Change::delete(self.cursor.line, current_line_len, "\n".to_string())
                .with_mark_effect(effect),
        );
        if removed > 0 {
            self.record_change(Change::delete(self.cursor.line, current_line_len, leader));
        }
        for _ in 0..=removed {
            self.buffers[self.current_buffer_idx].delete_char(self.cursor.line, current_line_len);
        }
        self.cursor.col = current_line_len;

        self.set_join_marks(current_line_len);
        self.list_change_at(self.cursor.line + 1);
        self.undo_stack.end_undo_group();
        self.clamp_cursor();
    }

    /// Join count lines total without inserting spaces, matching gJ with count.
    pub fn join_lines_no_space_count(&mut self, count: usize) {
        let comments = self.comments_of_buffer();
        self.join_unspaced(count, Some(&comments));
    }

    /// The join of `:s/\n//`, which leaves comment leaders where they are.
    pub(super) fn join_lines_keeping_leaders(&mut self, count: usize) {
        self.join_unspaced(count, None);
    }

    fn join_unspaced(&mut self, count: usize, comments: Option<&Comments>) {
        if self.cannot_join(count) {
            return;
        }
        let joins = count.max(2).saturating_sub(1);
        let first_line_len = self.buffers[self.current_buffer_idx].line_len(self.cursor.line);
        let mut in_comment = comments.is_some_and(|comments| {
            let first_line: Vec<char> = self.raw_line(self.cursor.line).chars().collect();
            comments.ends_in_comment(&first_line)
        });
        self.undo_stack
            .begin_compound_group(self.cursor.line, self.cursor.col);
        for _ in 0..joins {
            let before = self.buffers[self.current_buffer_idx].len_lines();
            let mut removed = 0;
            if let Some(comments) = comments {
                let next_line: Vec<char> = self.raw_line(self.cursor.line + 1).chars().collect();
                if in_comment {
                    removed = comments.joined_leader_len(&next_line, false);
                }
                in_comment = comments.ends_in_comment(&next_line);
            }
            self.join_next_line_as_is(removed);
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
