use super::newline::LineBreak;
use super::{Change, Cursor, Editor, MarkEffect, Mode};
use crate::grapheme;
use crate::screen_column;

/// What a position typed in `R` mode took the place of.
#[derive(Debug)]
enum Replaced {
    /// The character that was there, or none where one was added.
    Char(Option<String>),
    /// A line break, with the blanks it dropped.
    LineBreak(String),
}

/// What `<BS>` in `R` mode can still restore, the last first.
#[derive(Debug, Default)]
pub(super) struct ReplaceSession {
    replaced: Vec<Replaced>,
}

impl Editor {
    /// Enter `R` mode (:h R).
    pub fn enter_replace_mode(&mut self, count: usize) {
        let start = (self.cursor.line, self.cursor.col);
        self.begin_change();
        self.undo_stack.anchor_first_change_at(start.0, start.1);
        self.replace_session = ReplaceSession::default();
        self.begin_insert_session();
        self.insert_session.count = count.max(1);
        self.mode = Mode::Replace;
    }

    /// Replace the character under the cursor while remaining in `R` mode.
    /// Every code point typed takes one, a combining one too.
    pub(super) fn replace_mode_char(&mut self, ch: char) {
        if ch == '\n' {
            self.replace_mode_newline(LineBreak::Replacing);
            return;
        }
        let Cursor { line, col } = self.cursor;
        let original = self.take_char_at(line, col);
        self.insert_text_at_cursor(ch.encode_utf8(&mut [0; 4]));
        self.replace_session.replaced.push(Replaced::Char(original));
    }

    /// Delete the character starting at `col` and return it, or none at the
    /// end of the line.
    fn take_char_at(&mut self, line: usize, col: usize) -> Option<String> {
        let past = self.buffer().char_end(line, col);
        let taken: String = self
            .text_chars(line)
            .skip(col)
            .take(past.saturating_sub(col))
            .collect();
        if taken.is_empty() {
            return None;
        }
        self.record_change(Change::delete(line, col, taken.clone()));
        self.buffers[self.current_buffer_idx].apply_change(line, col, &taken, "");
        Some(taken)
    }

    /// Add a character without replacing one, which `<BS>` then takes away.
    pub(super) fn replace_mode_insert(&mut self, ch: char) {
        self.insert_text_at_cursor(ch.encode_utf8(&mut [0; 4]));
        self.replace_session.replaced.push(Replaced::Char(None));
    }

    /// Break the line in `R` mode, which replaces no character.
    pub(super) fn replace_mode_newline(&mut self, kind: LineBreak) {
        let broken = self.break_line(kind);
        self.replace_session
            .replaced
            .push(Replaced::LineBreak(broken.dropped_blanks));
        self.replace_session
            .replaced
            .extend(std::iter::repeat_with(|| Replaced::Char(None)).take(broken.indent_len));
    }

    /// `<BS>` in `R` mode gives back what was replaced, and only moves where
    /// nothing was (:h Replace-mode).
    pub(super) fn replace_mode_backspace(&mut self) {
        let Cursor { line, col } = self.cursor;
        if col == 0 {
            if line == 0 {
                return;
            }
            let dropped = match self.replace_session.replaced.last() {
                Some(Replaced::LineBreak(_)) => self.replace_session.replaced.pop(),
                _ => None,
            };
            self.cursor.line -= 1;
            self.cursor.col = self.buffer().line_len(self.cursor.line);
            if let Some(Replaced::LineBreak(blanks)) = dropped {
                let Cursor { line, col } = self.cursor;
                self.record_change(Change::delete(line, col, "\n".to_string()));
                self.buffers[self.current_buffer_idx].delete_char(line, col);
                self.insert_text_at_cursor(&blanks);
                self.cursor.col = col;
            }
        } else if self.cursor_is_in_indent() {
            let target = self.previous_indent_stop();
            while self.cursor.col > 0 && self.cursor_screen_column() > target {
                self.replace_mode_restore();
            }
            while self.cursor_screen_column() < target {
                self.replace_mode_insert(' ');
            }
        } else {
            self.replace_mode_restore();
        }
    }

    /// Step back one character and undo what `R` did there.
    pub(super) fn replace_mode_restore(&mut self) {
        let Cursor { line, col: after } = self.cursor;
        if after == 0 {
            return;
        }
        let col = self.buffer().col_backward(line, after, 1);
        self.cursor.col = col;
        let (start_line, start_col) = self.replace_start();
        let before_start = line == start_line && col < start_col;
        let original = match self.replace_session.replaced.last() {
            Some(Replaced::Char(None)) if before_start => None,
            Some(Replaced::Char(_)) => self.replace_session.replaced.pop(),
            _ => None,
        };
        let Some(Replaced::Char(original)) = original else {
            return;
        };
        self.take_char_at(line, col);
        if let Some(original) = original {
            self.record_change(Change::insert(line, col, original.clone()));
            self.buffers[self.current_buffer_idx].insert_str(line, col, &original);
        }
    }

    /// The cursor moved from `before` to `after` by a change of the indent.
    /// Blanks added before anything was replaced can be taken away again.
    pub(super) fn resize_replaced(&mut self, before: usize, after: usize) {
        let replaced = &mut self.replace_session.replaced;
        if !replaced
            .iter()
            .any(|replaced| matches!(replaced, Replaced::Char(Some(_))))
        {
            replaced.extend(
                std::iter::repeat_with(|| Replaced::Char(None)).take(after.saturating_sub(before)),
            );
        }
        for _ in after..before {
            if !matches!(replaced.last(), Some(Replaced::Char(None))) {
                break;
            }
            replaced.pop();
        }
    }

    /// The last line break can no longer be joined: `<BS>` over it takes a
    /// character away instead.
    pub(super) fn forget_last_line_break(&mut self) {
        let replaced = &mut self.replace_session.replaced;
        if let Some(at) = replaced
            .iter()
            .rposition(|replaced| matches!(replaced, Replaced::LineBreak(_)))
        {
            replaced[at] = Replaced::Char(None);
        }
    }

    /// A cursor movement ends what `<BS>` can restore.
    pub(super) fn clear_replace_history(&mut self) {
        self.replace_session.replaced.clear();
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
        let line_len = self.buffer().line_len(line);
        let Some(past) = self.past_counted_chars(count) else {
            self.fail_command();
            return;
        };

        let end_col = past - 1;
        let old_text = self.get_range_text(line, start_col, line, end_col);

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
        if ch == '\n' {
            self.last_insert_position = Some((line + 1, indent.chars().count()));
            self.last_insert_buffer = Some(self.buffer_key());
        }
    }

    /// `{count}r<C-E>` and `{count}r<C-Y>`: each character becomes the one
    /// shown below or above it, and stays where that line has none. It is an
    /// undo step even when nothing differs (:h r).
    pub(crate) fn replace_chars_from_line(&mut self, count: usize, above: bool) {
        let count = count.max(1);
        let line = self.cursor.line;
        let start_col = self.cursor.col;
        let Some(past) = self.past_counted_chars(count) else {
            self.fail_command();
            return;
        };
        let source = if above {
            line.checked_sub(1)
        } else {
            Some(line + 1).filter(|&next| next < self.buffer().addressable_line_count())
        };
        let tab_width = self.get_effective_tab_width();
        let mut chars: Vec<char> = self.text_chars(line).collect();
        let removed: String = chars[start_col..past].iter().collect();
        let mut column = self.cursor_screen_column();
        let mut col = start_col;
        for _ in 0..count {
            let next = grapheme::next(chars.as_slice(), col);
            if col > start_col {
                column = screen_column::cells_of(chars.iter().copied(), col, tab_width).0;
            }
            let shown = source.and_then(|source| {
                let source_col = self.col_at_screen_column(source, column);
                self.buffer()
                    .char_at(source, source_col)
                    .filter(|_| source_col < self.buffer().line_len(source))
            });
            match shown {
                Some(ch) => {
                    chars.splice(col..next, [ch]);
                    col += 1;
                }
                None => col = next,
            }
        }
        let replacement: String = chars[start_col..col].iter().collect();
        self.overwrite_at_cursor(removed, &replacement, (line, col - 1));
    }

    /// Where the `count` characters from the cursor end, when the line has
    /// that many.
    fn past_counted_chars(&self, count: usize) -> Option<usize> {
        let Cursor { line, col } = self.cursor;
        let len = self.buffer().line_len(line);
        let mut past = col;
        for _ in 0..count {
            if past >= len {
                return None;
            }
            past = self.buffer().char_end(line, past);
        }
        Some(past)
    }

    fn overwrite_at_cursor(&mut self, removed: String, replacement: &str, end: (usize, usize)) {
        let line = self.cursor.line;
        let start_col = self.cursor.col;
        let removed_len = removed.chars().count();

        self.begin_change();
        self.undo_stack.anchor_first_change_at(line, start_col);
        self.record_change(Change::delete(line, start_col, removed));
        let effect = match replacement.contains('\n') {
            true => MarkEffect::Typed,
            false => MarkEffect::Charwise,
        };
        self.record_change(
            Change::insert(line, start_col, replacement.to_string()).with_mark_effect(effect),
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
