//! `{Visual}p`, `P`, `gp`, `gP`, `]p` and `[p` (:h v_p): the selection is
//! deleted and the register put in its place.

use super::{
    Change, Cursor, Editor, LastVisualSelection, MarkEffect, Mode, RegisterContent,
    is_black_hole_register,
};

/// What sets the other commands apart from `p`.
#[derive(Debug, Clone, Copy, Default)]
pub struct VisualPut {
    /// `P`, `gP`, `[p`, `]P` and `[P`. It only matters when lines are put over a
    /// block, which `p` puts them below.
    pub before: bool,
    /// `gp` and `gP`: leave the cursor just after the new text.
    pub cursor_after: bool,
    /// `]p` and friends: give the new lines the indent of where they land.
    pub adjust_indent: bool,
    /// `P` alone: the replaced text goes nowhere.
    pub keep_registers: bool,
    /// How many copies are put.
    pub count: usize,
}

type Position = (usize, usize);

struct Outcome {
    deleted: RegisterContent,
    is_small: bool,
    cursor: Position,
    /// The first and last position of the new text.
    start: Position,
    end: Position,
}

impl Editor {
    /// `{Visual}p`: the replaced text goes to the unnamed register.
    pub fn visual_paste(&mut self, register: Option<char>, count: usize) {
        let put = VisualPut {
            count,
            ..VisualPut::default()
        };
        self.visual_put(register, put);
    }

    /// `{Visual}P`, which leaves the registers alone (:h v_P).
    pub fn visual_paste_keep_register(&mut self, register: Option<char>, count: usize) {
        let put = VisualPut {
            count,
            before: true,
            keep_registers: true,
            ..VisualPut::default()
        };
        self.visual_put(register, put);
    }

    pub fn visual_put(&mut self, register: Option<char>, put: VisualPut) {
        if self.reject_read_only_edit() {
            self.exit_visual_mode();
            return;
        }
        let nothing_inserted = register == Some('.') && self.content_to_paste(register).is_none();
        if nothing_inserted {
            self.set_error("E29: No inserted text yet");
            if self.mode != Mode::VisualLine {
                if put.cursor_after {
                    let len = self.buffer().line_len(self.cursor.line);
                    self.cursor.col = (self.cursor.col + 1).min(len);
                }
                return;
            }
        }
        // `.` deletes as much as was selected, and `P` keeps the registers.
        let extent = self.visual_extent();
        self.dot_repeat
            .redo_as_delete(extent, put.keep_registers.then_some('_'));
        let content = match self.register_content_for_paste(register) {
            _ if nothing_inserted => RegisterContent::Lines("\n".to_string()),
            Some(content) => content,
            // The black hole puts an empty text, which keeps a line.
            None if is_black_hole_register(register) => RegisterContent::Chars(String::new()),
            None => {
                self.delete_for_empty_put(put);
                return;
            }
        };
        self.check_clipboard_error();

        let mode = self.mode;
        let curswant = self.curswant();
        let was_empty = self.buffer().is_empty();
        // Over whole lines everything goes in as lines.
        let content = match content {
            RegisterContent::Chars(text) | RegisterContent::Block { text, .. }
                if mode == Mode::VisualLine =>
            {
                RegisterContent::Lines(format!("{text}\n"))
            }
            content => content,
        };
        let content = if put.count > 1 {
            self.repeat_register_content(content, put.count)
        } else {
            content
        };
        if was_empty {
            let (top, col, ..) = self.get_visual_range();
            self.undo_stack.begin_compound_group(top, col);
        }
        let outcome = match mode {
            Mode::Visual => self.put_over_characters(content, put),
            Mode::VisualLine => self.put_over_lines(content, put),
            Mode::VisualBlock => self.put_over_block(content, put),
            _ => None,
        };
        if was_empty {
            if outcome.is_some() {
                self.delete_last_line_if_empty();
            }
            self.undo_stack.end_compound_group();
        }
        let Some(outcome) = outcome else {
            return;
        };

        (self.cursor.line, self.cursor.col) = outcome.cursor;
        self.desired_col = None;
        self.clamp_cursor();
        self.scroll_to_cursor();
        self.mark_put(mode, outcome.start, outcome.end, curswant);

        // Nothing was replaced, so there is nothing to keep.
        let nothing = was_empty || mode == Mode::Visual && outcome.deleted.as_str().is_empty();
        if !put.keep_registers && !nothing {
            self.registers
                .delete(None, outcome.deleted, outcome.is_small);
            if mode == Mode::Visual {
                self.registers.keep_unnamed_charwise(None);
            }
        }
    }

    fn delete_last_line_if_empty(&mut self) {
        let last = self.buffer().addressable_line_count().saturating_sub(1);
        if last == 0 || self.buffer().line_len(last) > 0 {
            return;
        }
        let col = self.buffer().line_len(last - 1);
        self.begin_change();
        self.record_change(
            Change::delete(last - 1, col, "\n".to_string()).with_mark_effect(MarkEffect::Charwise),
        );
        let buffer_idx = self.current_buffer_idx;
        self.buffers[buffer_idx].delete_char(last - 1, col);
        self.undo_stack.end_undo_group();
    }

    /// `'[` `']` bracket the new text, and `gv` reselects it in the kind of the
    /// old selection, which keeps its wanted column.
    fn mark_put(&mut self, mode: Mode, start: Position, end: Position, curswant: usize) {
        self.undo_stack.set_op_marks(start, end);
        self.last_visual_selection = Some(LastVisualSelection {
            buffer: self.buffer_key(),
            mode,
            anchor_line: start.0,
            anchor_col: start.1,
            cursor_line: end.0,
            cursor_col: end.1,
            curswant,
        });
    }

    /// Nothing to put: the selection is only deleted.
    fn delete_for_empty_put(&mut self, put: VisualPut) {
        if let Some(err) = self.registers.take_clipboard_error() {
            self.set_status(err);
            self.exit_visual_mode();
            return;
        }
        let mode = self.mode;
        let curswant = self.curswant();
        let was_empty = self.buffer().is_empty();
        self.visual_delete(put.keep_registers.then_some('_'));
        if !was_empty {
            self.undo_stack.note_put_on_last_step(self.cursor.line);
        }
        if mode == Mode::VisualLine {
            self.cursor.col = 0;
        }
        let Cursor { line, col } = self.cursor;
        self.mark_put(mode, (line, col), (line, col), curswant);
    }

    fn put_over_characters(&mut self, content: RegisterContent, put: VisualPut) -> Option<Outcome> {
        let (start_line, start_col, end_line, end_col) = self.get_visual_range();
        match content {
            // The line splits around the selection, and the lines go between
            // the two halves.
            RegisterContent::Lines(text) => {
                let mut block = Self::terminated_lines(text);
                if put.adjust_indent {
                    let before = self.line_chars(start_line).take(start_col).collect();
                    block = self.reindent_lines(&block, before);
                }
                let count = Self::linewise_paste_line_count(&block);
                let (deleted, is_small) =
                    self.replace_visual_selection_with(format!("\n{block}"))?;
                let first = start_line + 1;
                let last = first + count - 1;
                Some(Outcome {
                    deleted,
                    is_small,
                    cursor: if put.cursor_after {
                        (last + 1, 0)
                    } else {
                        (first, self.non_blank_or_last(first))
                    },
                    start: (first, 0),
                    end: (last, self.last_col(last)),
                })
            }
            RegisterContent::Chars(mut text) => {
                let mut tail_blanks = 0;
                if put.adjust_indent && text.contains('\n') {
                    // A selected line break joins the next line on.
                    let tail: String = if end_col < self.buffer().line_len(end_line) {
                        self.line_chars(end_line).skip(end_col + 1).collect()
                    } else {
                        self.line_chars(end_line + 1).collect()
                    };
                    let mut around: String = self.line_chars(start_line).take(start_col).collect();
                    around.push_str(&tail);
                    (text, tail_blanks) = self.indent_charwise_put(&text, &tail, around);
                }
                let (deleted, is_small) = self.replace_visual_selection_with(text.clone())?;
                let start = (start_line, start_col);
                let after = Self::text_position_after_insert(start_line, start_col, &text);
                self.delete_blanks_after_put(after.0, after.1, tail_blanks);
                let end = if text.is_empty() {
                    start
                } else if text.ends_with('\n') {
                    after
                } else {
                    (after.0, after.1.saturating_sub(1))
                };
                Some(Outcome {
                    deleted,
                    is_small,
                    cursor: if put.cursor_after {
                        after
                    } else if text.contains('\n') {
                        start
                    } else {
                        end
                    },
                    start,
                    end,
                })
            }
            RegisterContent::Block { .. } => self.put_after_delete(content, put),
        }
    }

    /// Delete the selection, then put at the cursor that leaves, as one change.
    /// As in Neovim the text goes after the cursor when the selection started
    /// past it, as one at the end of its line does.
    fn put_after_delete(&mut self, content: RegisterContent, put: VisualPut) -> Option<Outcome> {
        let cursor_after = put.cursor_after;
        let block = (self.mode == Mode::VisualBlock).then(|| self.visual_block());
        let (top, left) = match block {
            Some(block) => (block.top, self.col_at_screen_column(block.top, block.left)),
            None => {
                let (line, col, ..) = self.get_visual_range();
                match self.mode {
                    Mode::VisualLine => (line, self.selected_lines_start_col()),
                    _ => (line, col),
                }
            }
        };
        self.undo_stack.begin_compound_group(top, left);
        let deleted = match block {
            Some(block) => {
                let deleted = self.block_register(block);
                self.save_last_visual_selection();
                self.mode = Mode::Normal;
                (self.cursor.line, self.cursor.col) = (top, left);
                self.begin_change();
                self.cursor.col = self.delete_block(block);
                self.clamp_cursor();
                Some((deleted, top == block.bottom))
            }
            None => self.replace_visual_selection_with(String::new()),
        };

        let Cursor { line, col } = self.cursor;
        let after = col < left;
        let is_block = matches!(content, RegisterContent::Block { .. });
        let at = col + usize::from(after && self.buffer().line_len(line) > 0);
        let mut tail_blanks = 0;
        let content = match content {
            RegisterContent::Chars(text) if put.adjust_indent => {
                let around: String = self.line_chars(line).collect();
                let tail: String = self.line_chars(line).skip(at).collect();
                let (text, blanks) = self.indent_charwise_put(&text, &tail, around);
                tail_blanks = blanks;
                RegisterContent::Chars(text)
            }
            content => content,
        };
        let past = Self::text_position_after_insert(line, at, content.as_str());
        if after {
            self.paste_content_after(content, cursor_after, None);
        } else {
            self.paste_content_before(content, cursor_after, None);
        }
        self.delete_blanks_after_put(past.0, past.1, tail_blanks);
        let (start, end) = match self.undo_stack.op_marks() {
            Some(marks) if is_block => marks,
            _ => ((line, at), (past.0, past.1.saturating_sub(1))),
        };

        let Cursor { line, col } = self.cursor;
        self.undo_stack.anchor_first_change_at(top, left);
        self.undo_stack.end_compound_group();
        let (deleted, is_small) = deleted?;
        Some(Outcome {
            deleted,
            is_small,
            cursor: (line, col),
            start,
            end,
        })
    }

    fn put_over_lines(&mut self, content: RegisterContent, put: VisualPut) -> Option<Outcome> {
        let (start_line, _, end_line, _) = self.get_visual_range();
        let mut block = Self::terminated_lines(content.as_str().to_string());
        if put.adjust_indent {
            let neighbor = if end_line + 1 < self.buffer().addressable_line_count() {
                Some(end_line + 1)
            } else {
                start_line.checked_sub(1)
            };
            let neighbor =
                neighbor.map_or_else(String::new, |line| self.line_chars(line).collect());
            block = self.reindent_lines(&block, neighbor);
        }
        let count = Self::linewise_paste_line_count(&block);
        let (deleted, is_small) = self.replace_visual_selection_with(block)?;

        let line_count = self.buffer().addressable_line_count();
        let first = start_line.min(line_count.saturating_sub(1));
        let last = first + count - 1;
        let end = (last, self.last_col(last));
        let cursor = if !put.cursor_after {
            (first, self.non_blank_or_last(first))
        } else if last + 1 < line_count {
            (last + 1, 0)
        } else if first == 0 {
            end
        } else {
            (last, 0)
        };
        Some(Outcome {
            deleted,
            is_small,
            cursor,
            start: (first, 0),
            end,
        })
    }

    fn put_over_block(&mut self, content: RegisterContent, put: VisualPut) -> Option<Outcome> {
        let block = self.visual_block();
        let (top, bottom) = (block.top, block.bottom);
        let top_part = self.block_line(top, block);
        let left = top_part.start + top_part.before;
        match content {
            RegisterContent::Chars(text) if !text.contains('\n') => {
                let len = text.chars().count();
                let deleted = self.block_register(block);
                self.save_last_visual_selection();
                let left = self.put_characters_over_block(block, &text);
                self.mode = Mode::Normal;
                self.clamp_cursor();
                self.scroll_to_cursor();
                let end = (top, left + len.saturating_sub(1));
                Some(Outcome {
                    deleted,
                    is_small: top == bottom,
                    cursor: if put.cursor_after {
                        (top, left + len)
                    } else {
                        end
                    },
                    start: (top, left),
                    end,
                })
            }
            RegisterContent::Chars(_) | RegisterContent::Block { .. } => {
                self.put_after_delete(content, put)
            }
            // Lines go below the cursor line with `p` and above the block with
            // `P`. When the block ran to the end of the top line, `P` goes below
            // that line instead.
            RegisterContent::Lines(text) => {
                let line = if put.before { top } else { self.cursor.line };
                let part = self.block_line(line, block);
                let outside_block: String = self
                    .line_chars(line)
                    .enumerate()
                    .filter(|&(col, _)| col < part.start || col >= part.end)
                    .map(|(_, ch)| ch)
                    .collect();
                let below =
                    !put.before || (block.left > 0 && part.end == self.buffer().line_len(line));
                let mut block = Self::terminated_lines(text);
                if put.adjust_indent {
                    block = self.reindent_lines(&block, outside_block);
                }
                let count = Self::linewise_paste_line_count(&block);

                self.undo_stack.begin_compound_group(top, left);
                let deleted = self.replace_visual_selection_with(String::new());
                self.cursor.line = line;
                self.cursor.col = 0;
                let content = RegisterContent::Lines(block);
                let first = if below {
                    self.paste_content_after(content, put.cursor_after, None);
                    line + 1
                } else {
                    self.paste_content_before(content, put.cursor_after, None);
                    line
                };
                let Cursor { line, col } = self.cursor;
                self.undo_stack.end_compound_group();

                let (deleted, is_small) = deleted?;
                let last = first + count - 1;
                Some(Outcome {
                    deleted,
                    is_small,
                    cursor: (line, col),
                    start: (first, 0),
                    end: (last, self.last_col(last)),
                })
            }
        }
    }

    /// Linewise text with exactly the line breaks its lines need.
    fn terminated_lines(text: String) -> String {
        if text.ends_with('\n') {
            text
        } else {
            format!("{text}\n")
        }
    }

    fn line_chars(&self, line: usize) -> impl Iterator<Item = char> {
        let len = self.buffer().line_len(line);
        self.buffer()
            .line(line)
            .into_iter()
            .flat_map(move |text| text.chars().take(len))
    }

    fn last_col(&self, line: usize) -> usize {
        self.buffer().line_len(line).saturating_sub(1)
    }

    /// `]p` of characterwise text: the lines after the first take the indent
    /// `around` starts with. A blank last line is indented together with
    /// `tail`, the text it is put in front of, so the blanks `tail` starts
    /// with go too. Gives the text to put and how many blanks to delete behind
    /// it.
    pub(super) fn indent_charwise_put(
        &self,
        text: &str,
        tail: &str,
        around: String,
    ) -> (String, usize) {
        let Some((head, rest)) = text.split_once('\n') else {
            return (text.to_string(), 0);
        };
        let last = rest.rsplit('\n').next().unwrap_or(rest);
        if !last.chars().all(|c| matches!(c, ' ' | '\t')) {
            return (format!("{head}\n{}", self.reindent_lines(rest, around)), 0);
        }
        let kept = tail.trim_start_matches([' ', '\t']);
        let shifted = self.reindent_lines(&format!("{rest}{tail}"), around);
        let shifted = shifted.strip_suffix(kept).unwrap_or(&shifted);
        let blanks = tail.chars().count() - kept.chars().count();
        (format!("{head}\n{shifted}"), blanks)
    }

    /// Delete the `count` blanks a `]p` left behind the text it put.
    pub(super) fn delete_blanks_after_put(&mut self, line: usize, col: usize, count: usize) {
        if count == 0 {
            return;
        }
        let blanks = self.get_range_text(line, col, line, col + count - 1);
        self.begin_change();
        self.record_change(
            Change::delete(line, col, blanks).with_mark_effect(MarkEffect::Charwise),
        );
        let buffer_idx = self.current_buffer_idx;
        self.buffers[buffer_idx].delete_range(line, col, line, col + count);
        self.undo_stack.end_undo_group();
    }

    /// `text` shifted to the indent that `line` starts with.
    fn reindent_lines(&self, text: &str, line: String) -> String {
        let tab_width = self.get_effective_tab_width();
        let indent: String = line
            .chars()
            .take_while(|c| matches!(c, ' ' | '\t'))
            .collect();
        let target = crate::indent::indent_width(&indent, tab_width);
        crate::indent::reindent_block(text, target, tab_width)
    }
}
