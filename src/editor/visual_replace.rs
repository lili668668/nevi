//! `{Visual}r{char}` with what a typed key can stand for (:h v_r, v_b_r).

use super::{Change, Editor, MarkEffect, Mode};

impl Editor {
    /// `ch` is `\r` or `\n` for Enter and Ctrl+J. In a block they break the
    /// lines; elsewhere every selected character becomes a CR or a NUL.
    pub fn replace_visual_with_key_char(&mut self, ch: char) {
        match ch {
            '\r' | '\n' if self.mode == Mode::VisualBlock => self.break_lines_at_visual_block(),
            // Vim stores a NUL byte of a line as NL.
            '\n' => self.replace_visual_selection('\0'),
            _ => self.replace_visual_selection(ch),
        }
    }

    /// Each line loses its part of the block and breaks there, once. A line
    /// that ends before the block stays as it is.
    fn break_lines_at_visual_block(&mut self) {
        let (top, left, bottom, right) = self.visual_block_range();
        let buffer_idx = self.current_buffer_idx;
        self.exit_visual_mode();
        self.cursor.line = top;
        self.cursor.col = left;
        self.begin_change();
        let mut changed = false;
        // Bottom up, so the lines still to do keep their numbers.
        for line in (top..=bottom).rev() {
            let buffer = &self.buffers[buffer_idx];
            let len = buffer.line_len(line) - usize::from(buffer.has_dos_cr(line));
            if len <= left {
                continue;
            }
            let end = right.saturating_add(1).min(len);
            let removed = self.get_range_text(line, left, line, end - 1);
            self.record_change(Change::delete(line, left, removed));
            self.buffers[buffer_idx].delete_range(line, left, line, end);
            self.record_change(
                Change::insert(line, left, "\n".to_string()).with_mark_effect(MarkEffect::Charwise),
            );
            self.buffers[buffer_idx].insert_str(line, left, "\n");
            changed = true;
        }
        self.undo_stack
            .end_undo_group(self.cursor.line, self.cursor.col);
        if changed {
            self.mark_buffer_modified(buffer_idx);
        }
        self.clamp_cursor();
        self.scroll_to_cursor();
    }
}
