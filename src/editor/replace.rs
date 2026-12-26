use super::{Change, Editor, MarkEffect, Mode};
use crate::screen_column;

#[derive(Debug)]
enum ReplaceEdit {
    Character {
        line: usize,
        col: usize,
        original: Option<char>,
        replacement: char,
    },
    Newline {
        line: usize,
        col: usize,
    },
}

/// Transient state for one interactive `R` session.
#[derive(Debug)]
pub(super) struct ReplaceSession {
    repeat_count: usize,
    inserted_text: String,
    edits: Vec<ReplaceEdit>,
}

impl Default for ReplaceSession {
    fn default() -> Self {
        Self {
            repeat_count: 1,
            inserted_text: String::new(),
            edits: Vec::new(),
        }
    }
}

impl ReplaceSession {
    fn with_count(count: usize) -> Self {
        Self {
            repeat_count: count.max(1),
            ..Self::default()
        }
    }
}

impl Editor {
    /// Enter interactive replace mode, preserving the command coordinate for redo.
    pub fn enter_replace_mode(&mut self, count: usize) {
        let start = (self.cursor.line, self.cursor.col);
        self.begin_change();
        self.undo_stack.anchor_first_change_at(start.0, start.1);
        self.replace_session = ReplaceSession::with_count(count);
        self.mode = Mode::Replace;
    }

    /// Replace the character under the cursor while remaining in `R` mode.
    pub fn replace_mode_char(&mut self, ch: char) {
        self.apply_replace_mode_char(ch, true);
    }

    fn apply_replace_mode_char(&mut self, ch: char, track_session: bool) {
        if ch == '\n' {
            self.apply_replace_mode_newline(track_session);
            return;
        }

        let line = self.cursor.line;
        let col = self.cursor.col;
        let original = if col < self.buffers[self.current_buffer_idx].line_len(line) {
            self.buffers[self.current_buffer_idx].char_at(line, col)
        } else {
            None
        };

        if let Some(old_char) = original {
            self.record_change(Change::delete(line, col, old_char.to_string()));
            self.buffers[self.current_buffer_idx].delete_char(line, col);
        }

        self.record_change(Change::insert(line, col, ch.to_string()));
        self.buffers[self.current_buffer_idx].insert_char(line, col, ch);

        if track_session {
            self.replace_session.edits.push(ReplaceEdit::Character {
                line,
                col,
                original,
                replacement: ch,
            });
            self.replace_session.inserted_text.push(ch);
        }

        self.cursor.col += 1;
        self.scroll_to_cursor();
    }

    /// Insert a newline in `R` mode and continue replacing on the new line.
    pub fn replace_mode_newline(&mut self) {
        self.apply_replace_mode_newline(true);
    }

    fn apply_replace_mode_newline(&mut self, track_session: bool) {
        let line = self.cursor.line;
        let col = self.cursor.col;

        self.record_change(
            Change::insert(line, col, "\n".to_string()).with_mark_effect(MarkEffect::Charwise),
        );
        self.buffers[self.current_buffer_idx].insert_char(line, col, '\n');

        if track_session {
            self.replace_session
                .edits
                .push(ReplaceEdit::Newline { line, col });
            self.replace_session.inserted_text.push('\n');
        }

        self.cursor.line += 1;
        self.cursor.col = 0;
        self.scroll_to_cursor();
    }

    /// Backspace in `R` mode restores text overwritten during this session.
    pub fn replace_mode_backspace(&mut self) {
        let Some(edit) = self.replace_session.edits.pop() else {
            let moved = if self.cursor.col > 0 {
                self.cursor.col -= 1;
                true
            } else if self.cursor.line > 0 {
                self.cursor.line -= 1;
                self.cursor.col = self.buffers[self.current_buffer_idx].line_len(self.cursor.line);
                true
            } else {
                false
            };
            if moved {
                self.replace_mode_cursor_moved();
                self.scroll_to_cursor();
            }
            return;
        };
        self.replace_session.inserted_text.pop();

        match edit {
            ReplaceEdit::Character {
                line,
                col,
                original,
                replacement,
            } => {
                self.record_change(Change::delete(line, col, replacement.to_string()));
                self.buffers[self.current_buffer_idx].delete_char(line, col);

                if let Some(old_char) = original {
                    self.record_change(Change::insert(line, col, old_char.to_string()));
                    self.buffers[self.current_buffer_idx].insert_char(line, col, old_char);
                }

                self.cursor.line = line;
                self.cursor.col = col;
            }
            ReplaceEdit::Newline { line, col } => {
                self.record_change(Change::delete(line, col, "\n".to_string()));
                self.buffers[self.current_buffer_idx].delete_char(line, col);
                self.cursor.line = line;
                self.cursor.col = col;
            }
        }

        self.scroll_to_cursor();
    }

    /// Cursor movement ends Vim's straight-line replacement history.
    /// Subsequent Backspace must not restore text from before the move, and a
    /// numeric prefix must not replay text entered after the move.
    pub fn replace_mode_cursor_moved(&mut self) {
        self.replace_session.repeat_count = 1;
        self.replace_session.inserted_text.clear();
        self.replace_session.edits.clear();
    }

    /// Apply the numeric prefix's extra copies before leaving `R` mode.
    pub(super) fn finish_replace_session(&mut self) {
        let repeat_count = self.replace_session.repeat_count;
        let inserted_text = self.replace_session.inserted_text.clone();

        for _ in 1..repeat_count {
            for ch in inserted_text.chars() {
                self.apply_replace_mode_char(ch, false);
            }
        }

        self.replace_session = ReplaceSession::default();
    }

    /// Replace one character under the cursor with the `r` command.
    pub fn replace_char(&mut self, ch: char) {
        self.replace_chars(ch, 1);
    }

    /// Replace exactly `count` characters; Vim leaves the line untouched if they do not fit.
    pub fn replace_chars(&mut self, ch: char, count: usize) {
        let count = count.max(1);
        let line = self.cursor.line;
        let start_col = self.cursor.col;
        let line_len = self.replaceable_len(line);
        if line_len.saturating_sub(start_col) < count {
            self.fail_command();
            return;
        }

        let end_col = start_col + count - 1;
        let old_text = self.get_range_text(line, start_col, line, end_col);
        if old_text.chars().count() != count {
            return;
        }

        // `r<CR>` is Vim's `i<CR><Esc>`, so 'autoindent' applies to it: the new
        // line copies the indent, unless nothing but blanks would follow it.
        let mut removed = old_text;
        let mut indent = String::new();
        let replacement = if ch == '\n' {
            if self.settings.editor.auto_indent {
                let buffer = &self.buffers[self.current_buffer_idx];
                let blanks = (end_col + 1..line_len)
                    .map_while(|col| buffer.char_at(line, col))
                    .take_while(|c| matches!(c, ' ' | '\t'))
                    .collect::<String>();
                if end_col + 1 + blanks.len() < line_len {
                    indent = buffer
                        .get_line_indent(line)
                        .chars()
                        .take(start_col)
                        .collect();
                }
                removed.push_str(&blanks);
            }
            format!("\n{indent}")
        } else {
            std::iter::repeat(ch).take(count).collect()
        };
        let end = if ch == '\n' {
            (line + 1, indent.chars().count().saturating_sub(1))
        } else {
            (line, start_col + count - 1)
        };
        self.overwrite_at_cursor(removed, &replacement, end);
    }

    /// `{count}r<C-E>` and `{count}r<C-Y>`: each character becomes the one
    /// shown below or above it, and stays where that line has none. It is an
    /// undo step even when nothing differs (:h r).
    pub(crate) fn replace_chars_from_line(&mut self, count: usize, above: bool) {
        let count = count.max(1);
        let line = self.cursor.line;
        let start_col = self.cursor.col;
        if self.replaceable_len(line).saturating_sub(start_col) < count {
            self.fail_command();
            return;
        }
        let source = if above {
            line.checked_sub(1)
        } else {
            Some(line + 1).filter(|&next| next < self.buffer().addressable_line_count())
        };
        let tab_width = self.get_effective_tab_width();
        let mut chars: Vec<char> = self.text_chars(line).collect();
        let removed: String = chars[start_col..start_col + count].iter().collect();
        let mut column = self.cursor_screen_column();
        for col in start_col..start_col + count {
            if col > start_col {
                column = screen_column::cells_of(chars.iter().copied(), col, tab_width).0;
            }
            let shown = source.and_then(|source| {
                let source_col = self.col_at_screen_column(source, column);
                self.buffer()
                    .char_at(source, source_col)
                    .filter(|_| source_col < self.replaceable_len(source))
            });
            if let Some(ch) = shown {
                chars[col] = ch;
            }
        }
        let replacement: String = chars[start_col..start_col + count].iter().collect();
        self.overwrite_at_cursor(removed, &replacement, (line, start_col + count - 1));
    }

    /// The characters of `line` that `r` can replace, without a CRLF's CR.
    fn replaceable_len(&self, line: usize) -> usize {
        let buffer = &self.buffers[self.current_buffer_idx];
        buffer.line_len(line) - usize::from(buffer.has_dos_cr(line))
    }

    fn overwrite_at_cursor(&mut self, removed: String, replacement: &str, end: (usize, usize)) {
        let line = self.cursor.line;
        let start_col = self.cursor.col;
        let removed_len = removed.chars().count();

        self.begin_change();
        self.undo_stack.anchor_first_change_at(line, start_col);
        self.record_change(Change::delete(line, start_col, removed));
        self.record_change(
            Change::insert(line, start_col, replacement.to_string())
                .with_mark_effect(MarkEffect::Charwise),
        );

        self.buffers[self.current_buffer_idx].delete_range(
            line,
            start_col,
            line,
            start_col + removed_len,
        );
        self.buffers[self.current_buffer_idx].insert_str(line, start_col, replacement);

        (self.cursor.line, self.cursor.col) = end;
        self.undo_stack.end_undo_group();
        self.clamp_cursor();
        self.scroll_to_cursor();
    }
}
