//! `{Visual}r{char}` with what a typed key can stand for (:h v_r, v_b_r).

use super::{Editor, Mode};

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

    fn break_lines_at_visual_block(&mut self) {
        self.dot_repeat.mark_operator();
        let block = self.visual_block();
        let col = self.col_at_screen_column(block.top, block.left);
        let buffer_idx = self.current_buffer_idx;
        self.exit_visual_mode();
        self.cursor.line = block.top;
        self.cursor.col = col;
        self.begin_change();
        let changed = self.break_lines_at_block(block);
        if changed {
            self.forget_line_undo();
        }
        self.undo_stack.end_undo_group();
        if changed {
            self.mark_buffer_modified(buffer_idx);
        }
        self.clamp_cursor();
        self.scroll_to_cursor();
    }
}
