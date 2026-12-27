use super::{Editor, LastVisualSelection, Mode, VisualSelection};

impl Editor {
    /// The Visual kind on screen: the mode itself, or the one a search prompt
    /// was opened from.
    pub fn selection_mode(&self) -> &Mode {
        match &self.search.visual_origin {
            Some(mode) if self.mode == Mode::Search => mode,
            _ => &self.mode,
        }
    }

    pub(crate) fn current_visual_selection(&self) -> LastVisualSelection {
        LastVisualSelection {
            mode: self.mode,
            anchor_line: self.visual.anchor_line,
            anchor_col: self.visual.anchor_col,
            cursor_line: self.cursor.line,
            cursor_col: self.cursor.col,
            curswant: self.curswant(),
            buffer: self.buffer_key(),
        }
    }

    pub(crate) fn apply_visual_selection(&mut self, selection: &LastVisualSelection) {
        let buffer = self.buffer();
        let anchor_line = selection
            .anchor_line
            .min(buffer.addressable_line_count().saturating_sub(1));
        let anchor_col = selection.anchor_col.min(buffer.line_len(anchor_line));
        self.input_state.forget_register();
        self.visual = VisualSelection::new(anchor_line, anchor_col);
        self.cursor.line = selection.cursor_line;
        self.cursor.col = selection.cursor_col;
        self.mode = selection.mode;
        self.redone_block = None;
        self.redone_lines_col = None;
        self.clamp_cursor();
        self.desired_col = Some(self.desired_col_record(selection.curswant));
        self.render_damage.mark_full();
    }

    /// The selection `gv` brings back. Vim refuses one whose start is past the
    /// end of the buffer, where deleted lines can leave it.
    pub(super) fn selection_to_reselect(&self) -> Option<LastVisualSelection> {
        self.last_visual_selection
            .clone()
            .filter(|selection| selection.anchor_line < self.buffer().addressable_line_count())
    }

    /// `gv` in Visual mode swaps the selection with the previous one.
    pub(crate) fn swap_visual_selection(&mut self) {
        let Some(previous) = self.selection_to_reselect() else {
            self.fail_command();
            return;
        };
        self.last_visual_selection = Some(self.current_visual_selection());
        self.apply_visual_selection(&previous);
        self.scroll_to_cursor();
    }

    /// Another buffer took over the window, which ends Visual mode. `gv` still
    /// brings `selection` back.
    pub(crate) fn leave_visual_behind(&mut self, selection: LastVisualSelection) {
        self.last_visual_selection = Some(selection);
        if self.mode.is_visual() {
            self.mode = Mode::Normal;
            self.select_after_command = false;
            self.clamp_cursor();
        }
        self.render_damage.mark_full();
    }

    /// Space and <BS> in Visual mode: characters, running on over line breaks
    /// (`whichwrap=b,s`), where each line's end is one position.
    pub(crate) fn move_across_lines(&mut self, forward: bool, count: usize) {
        self.note_linewise(false);
        let buffer = self.buffer();
        let last_line = buffer.addressable_line_count().saturating_sub(1);
        let (mut line, mut col) = (self.cursor.line, self.cursor.col);
        let mut left = count;
        while left > 0 {
            if forward {
                let len = buffer.line_len(line);
                if col < len {
                    let step = left.min(len - col);
                    col += step;
                    left -= step;
                } else if line < last_line {
                    line += 1;
                    col = 0;
                    left -= 1;
                } else {
                    break;
                }
            } else if col > 0 {
                let step = left.min(col);
                col -= step;
                left -= step;
            } else if line > 0 {
                line -= 1;
                col = buffer.line_len(line);
                left -= 1;
            } else {
                break;
            }
        }
        // Not `clamp_cursor`: the end of a line is a position in Visual mode.
        self.cursor.line = line;
        self.cursor.col = col;
        self.desired_col = None;
        self.scroll_to_cursor();
    }
}
