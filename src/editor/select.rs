//! Select mode (`:h Select-mode`): a Visual selection that typed text
//! replaces. The Visual modes carry it as a flag, as Vim's `VIsual_select`.

use super::{Editor, Mode, OperatedArea, VisualExtent};

impl Editor {
    pub fn is_select_mode(&self) -> bool {
        self.visual.select && self.selection_mode().is_visual()
    }

    /// `gh`, `gH` and `g CTRL-H`: what `v`, `V` and `CTRL-V` select, in Select
    /// mode.
    pub(crate) fn start_select_mode(&mut self, mode: Mode, count: Option<usize>) {
        match count {
            Some(count) => self.enter_counted_visual_mode(mode, count),
            None => {
                self.enter_visual_mode();
                self.mode = mode;
            }
        }
        self.visual.select = true;
    }

    /// The same commands in Visual mode, which the selection's own kind ends.
    pub(crate) fn switch_to_select_mode(&mut self, mode: Mode) {
        if self.mode == mode {
            self.leave_visual_mode();
        } else {
            self.mode = mode;
            self.visual.select = true;
            self.render_damage.mark_full();
        }
    }

    /// `CTRL-G` goes from Visual to Select mode and back (`:h v_CTRL-G`).
    pub(crate) fn toggle_select_mode(&mut self) {
        self.visual.select = !self.visual.select;
        self.render_damage.mark_full();
    }

    /// `CTRL-O` in Select mode: Visual mode for one command (`:h v_CTRL-O`).
    pub(crate) fn start_one_visual_command(&mut self) {
        self.visual.select = false;
        self.select_after_command = true;
        self.render_damage.mark_full();
    }

    /// The command after `CTRL-O` is complete, or a macro is about to type.
    pub(crate) fn resume_select_mode(&mut self) {
        if self.select_after_command && self.mode.is_visual() {
            self.select_after_command = false;
            self.visual.select = true;
            self.render_damage.mark_full();
        }
    }

    /// `CTRL-R {register}` names the register for what Select mode deletes. As
    /// in Neovim the choice stays for later selections, and a name that cannot
    /// be written goes back to the unnamed register.
    pub(crate) fn choose_select_register(&mut self, name: Option<char>) {
        self.select_register =
            name.filter(|&name| name.is_ascii_alphanumeric() || "-_*+#".contains(name));
    }

    /// Text typed over the selection deletes it as `c` does. Lines go as their
    /// characters, the last line break included, so what is typed takes the
    /// place of that too. Returns the size `.` selects again.
    pub(crate) fn change_selection_by_typing(&mut self) -> VisualExtent {
        self.remember_operated_area(OperatedArea::AsSelected);
        let selected = self.current_visual_selection();
        let linewise = selected.mode == Mode::VisualLine && !self.buffer().is_read_only();
        if linewise {
            self.select_characters_of_lines();
        }
        let extent = self.visual_extent();
        self.visual_change(self.select_register);
        if linewise && let Some(saved) = &mut self.last_visual_selection {
            saved.mode = selected.mode;
            saved.anchor_col = selected.anchor_col;
            saved.cursor_col = selected.cursor_col;
            saved.curswant = selected.curswant;
        }
        extent
    }

    /// After `i_CTRL-O` Neovim deletes as a change of its own and goes back to
    /// typing, in Replace mode after `R`, and types there. A block is not
    /// repeated on its other lines then.
    pub(crate) fn resume_typing_over_selection(&mut self, replace: bool) {
        self.break_undo_while_typing();
        self.pending_visual_block_edit = None;
        if replace {
            self.mode = Mode::Replace;
        }
    }

    /// `<BS>` and `<Del>` delete the selection as `x` does (`:h v_x`).
    pub(crate) fn delete_selection_by_key(&mut self) -> VisualExtent {
        self.remember_operated_area(OperatedArea::AsSelected);
        let extent = self.visual_extent();
        self.visual_delete(self.select_register);
        extent
    }

    fn select_characters_of_lines(&mut self) {
        let (first, _, last, _) = self.get_visual_range();
        let end = self.buffer().line_len(last);
        if self.visual.anchor_line <= self.cursor.line {
            (self.visual.anchor_line, self.visual.anchor_col) = (first, 0);
            (self.cursor.line, self.cursor.col) = (last, end);
        } else {
            (self.visual.anchor_line, self.visual.anchor_col) = (last, end);
            (self.cursor.line, self.cursor.col) = (first, 0);
        }
        self.mode = Mode::Visual;
    }
}
