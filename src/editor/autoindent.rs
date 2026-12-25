//! Vim's 'autoindent' around changes of whole lines: the new line keeps the
//! first line's indent, and an indent nothing was typed after is taken away
//! again (:h 'autoindent').

use super::{Change, Cursor, Editor, RegisterContent};

/// The cursor right after an automatic indent, while nothing else has happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct UnusedAutoindent {
    cursor: Cursor,
    buffer_idx: usize,
    buffer_version: u64,
}

impl Editor {
    /// Change the lines `start_line..=end_line` into one holding the indent of
    /// the first. `start_col` is the column the operator started in, which
    /// undo goes back to: on the second line, or for a single line no further
    /// right than its indent.
    pub(super) fn change_whole_lines(
        &mut self,
        start_line: usize,
        end_line: usize,
        start_col: usize,
        register: Option<char>,
    ) {
        let old_indent = self.buffer().get_line_indent(start_line);
        let indent = if self.settings.editor.auto_indent {
            old_indent.clone()
        } else {
            String::new()
        };
        let text = self.get_lines_text(start_line, end_line);
        let replacement = if text.ends_with('\n') {
            format!("{indent}\n")
        } else {
            indent.clone()
        };

        let start_col = start_col.min(self.buffer().line_len(start_line).saturating_sub(1));
        let before = if start_line == end_line {
            Cursor {
                line: start_line,
                col: start_col.min(old_indent.chars().count()),
            }
        } else {
            let line = start_line + 1;
            Cursor {
                line,
                col: start_col.min(self.buffer().line_len(line).saturating_sub(1)),
            }
        };
        self.cursor = before;
        self.begin_change();
        self.undo_stack
            .anchor_first_change_at(before.line, before.col);
        self.undo_stack
            .prefer_current_cursor_after(before.line, before.col);
        self.record_change(Change::new(
            start_line,
            0,
            text.clone(),
            replacement.clone(),
        ));
        self.buffers[self.current_buffer_idx].apply_change(start_line, 0, &text, &replacement);
        self.registers
            .delete(register, RegisterContent::Lines(text), false);

        self.enter_insert_mode_at_change(start_line, indent.chars().count());
        self.note_autoindent();
    }

    fn current_autoindent_state(&self) -> UnusedAutoindent {
        UnusedAutoindent {
            cursor: self.cursor,
            buffer_idx: self.current_buffer_idx,
            buffer_version: self.buffer().version(),
        }
    }

    /// An automatic indent was just made and the cursor is behind it.
    pub(super) fn note_autoindent(&mut self) {
        self.unused_autoindent = Some(self.current_autoindent_state());
    }

    /// Nothing was typed since the last automatic indent.
    pub(super) fn has_unused_autoindent(&self) -> bool {
        self.unused_autoindent == Some(self.current_autoindent_state())
    }

    /// The cursor moved along the line, after which Vim keeps the indent.
    pub(crate) fn keep_autoindent(&mut self) {
        self.unused_autoindent = None;
    }

    /// Insert mode ends: an unused indent goes.
    pub(super) fn remove_unused_autoindent(&mut self) {
        if self.has_unused_autoindent() && self.empty_blank_line(self.cursor.line) {
            self.cursor.col = 0;
        }
        self.unused_autoindent = None;
    }

    /// The cursor left `previous`: moving to another line removes an unused
    /// indent from the one it was on.
    pub(crate) fn leave_autoindented_line(&mut self, previous: Cursor) {
        let here = self.current_autoindent_state();
        let was_unused = self.unused_autoindent
            == Some(UnusedAutoindent {
                cursor: previous,
                ..here
            });
        if was_unused && previous.line != self.cursor.line {
            self.empty_blank_line(previous.line);
        }
        self.unused_autoindent = None;
    }

    /// Delete the blanks of a line holding nothing else.
    pub(super) fn empty_blank_line(&mut self, line: usize) -> bool {
        let len = self.buffer().line_len(line);
        let blanks = self.buffer().get_line_indent(line);
        if len == 0 || blanks.chars().count() != len {
            return false;
        }
        self.record_change(Change::delete(line, 0, blanks.clone()));
        self.buffers[self.current_buffer_idx].apply_change(line, 0, &blanks, "");
        self.forget_inserted_indent(&blanks, line < self.cursor.line);
        true
    }

    /// The indent was part of the text this insert repeats for a count: take
    /// it out, from the end or from before the last line break.
    fn forget_inserted_indent(&mut self, blanks: &str, before_line_break: bool) {
        let text = &mut self.current_inserted_text;
        let end = if before_line_break {
            text.rfind('\n').unwrap_or(0)
        } else {
            text.len()
        };
        if text[..end].ends_with(blanks) {
            text.replace_range(end - blanks.len()..end, "");
        }
    }
}
