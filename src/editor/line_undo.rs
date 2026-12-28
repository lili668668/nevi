//! `U` (`:h U`). Every command that saves a single line for undo saves it for
//! `U` too, until another line is saved that way, or a line is opened or lines
//! are deleted. The saved line keeps its number while others come and go.

use super::mark_adjust::{MarkEffect, replayed_block};
use super::{Change, Editor, Mode};

#[derive(Debug, Clone)]
struct SavedLine {
    line: usize,
    /// The column the cursor had in the line, or zero.
    col: usize,
    text: String,
}

#[derive(Debug, Clone, Default)]
pub(super) struct LineSave {
    saved: Option<SavedLine>,
    /// The command under way has saved what it changes in one go.
    held: bool,
}

impl LineSave {
    pub(super) fn hold(&mut self) {
        self.held = true;
    }

    pub(super) fn release(&mut self) {
        self.held = false;
    }

    fn takes(&self, line: usize) -> bool {
        !self.held && self.saved.as_ref().is_none_or(|saved| saved.line != line)
    }
}

impl Editor {
    /// Vim's `u_saveline`: keep the text of `source` as what line `line` held.
    /// The line saved last is not copied again.
    fn save_line_as(&mut self, line: usize, source: usize, col: usize) {
        if !self.undo_stack.line_save.takes(line)
            || source >= self.buffer().addressable_line_count().max(1)
        {
            return;
        }
        let text = self.raw_line(source);
        self.undo_stack.line_save.saved = Some(SavedLine { line, col, text });
    }

    /// Save `line` before a command changes it, with the cursor's column when
    /// the cursor is on it.
    pub(super) fn save_line_for_line_undo(&mut self, line: usize) {
        let col = if self.cursor.line == line {
            self.cursor.col
        } else {
            0
        };
        self.save_line_as(line, line, col);
    }

    /// A command saves lines `first` to `last` in one go: a single one is
    /// saved for `U`, and of several none is, whatever follows.
    pub(super) fn save_line_range_for_line_undo(&mut self, first: usize, last: usize) {
        if first < last {
            self.undo_stack.line_save.hold();
        } else {
            self.save_line_for_line_undo(first);
        }
    }

    /// A command that leaves `U` as it was, whatever it changes: `=`, or one
    /// that has saved several lines.
    pub(super) fn hold_line_undo(&mut self) {
        self.undo_stack.line_save.hold();
    }

    /// [`Editor::hold_line_undo`] when a command changes more than one line.
    pub(super) fn hold_line_undo_over(&mut self, first: usize, last: usize) {
        if first < last {
            self.hold_line_undo();
        }
    }

    /// A characterwise put over a block saves its top line once the selection
    /// is gone, with the column it is about to put at.
    pub(super) fn save_put_line_for_line_undo(&mut self, line: usize, col: usize) {
        self.undo_stack.line_save.release();
        let col = col.min(self.buffer().line_len(line).saturating_sub(1));
        self.save_line_as(line, line, col);
        self.undo_stack.line_save.hold();
    }

    /// `:s` saves the first line it changes, under the number it has after
    /// the first line break it puts in.
    pub(super) fn save_substituted_line(&mut self, line: usize, breaks_line: bool) {
        self.save_line_as(line + usize::from(breaks_line), line, 0);
        self.undo_stack.line_save.hold();
    }

    /// Opening a line and deleting lines leave `U` with nothing.
    pub(super) fn forget_line_undo(&mut self) {
        self.undo_stack.line_save.saved = None;
    }

    fn is_typing(&self) -> bool {
        matches!(self.mode, Mode::Insert | Mode::Replace)
    }

    /// Insert mode saves the cursor line before the first change it makes,
    /// and again only after the cursor was moved (`:h ins-special-special`).
    pub(super) fn save_typing_line(&mut self) {
        if self.is_typing() && !std::mem::replace(&mut self.insert_session.line_saved, true) {
            self.undo_stack.line_save.release();
            self.save_line_for_line_undo(self.cursor.line);
        }
    }

    /// Follow a change about to be made.
    pub(super) fn note_change_for_line_undo(&mut self, change: &Change) {
        if self.is_typing() {
            self.save_typing_line();
        } else {
            let (first, removed, _) = replayed_block(change, false);
            if removed == 1 {
                self.save_line_for_line_undo(first);
            }
        }
        let typed = self.is_typing() || change.mark_effect == MarkEffect::Typed;
        if typed && change.new_text.contains('\n') {
            self.forget_line_undo();
        }
    }

    /// `U`: swap the saved line with what the line holds now, as a change of
    /// its own. The `'[` and `']` marks stay.
    pub(crate) fn undo_line(&mut self) {
        if self.reject_read_only_edit() {
            return;
        }
        self.undo_stack.end_undo_group();
        let lines = self.buffer().addressable_line_count().max(1);
        let Some(saved) = self
            .undo_stack
            .line_save
            .saved
            .take_if(|saved| saved.line < lines)
        else {
            self.fail_command();
            return;
        };
        let line = saved.line;
        let current = self.raw_line(line);
        let col = if self.cursor.line == line {
            self.cursor.col
        } else {
            saved.col
        };

        self.undo_stack
            .begin_undo_group(self.cursor.line, self.cursor.col);
        self.undo_stack.keep_step();
        self.undo_stack.note_saved_lines(line, line);
        self.hold_line_undo();
        if current != saved.text {
            let marks = self.undo_stack.op_marks();
            self.record_change(Change::new(line, 0, current.clone(), saved.text.clone()));
            self.buffers[self.current_buffer_idx].apply_change(line, 0, &current, &saved.text);
            self.undo_stack.restore_op_marks(marks);
            self.mark_buffer_modified(self.current_buffer_idx);
        }
        self.list_change_at(line);
        self.undo_stack.end_undo_group();
        self.undo_stack.line_save.saved = Some(SavedLine {
            line,
            col,
            text: current,
        });

        self.cursor.line = line;
        self.cursor.col = saved.col;
        self.expire_curswant();
        self.clamp_cursor();
        self.scroll_to_cursor();
    }
}
