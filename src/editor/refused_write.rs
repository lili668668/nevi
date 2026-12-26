//! A delete, change or yank into a read-only register is refused (:h
//! quote_.): the text stays, the cursor still goes where the command would
//! have started, and `c` enters Insert mode there. Unlike `c`, a refused
//! delete or yank also ends a playing macro. The registers themselves ignore
//! such a write.

use super::Editor;
use super::register::is_read_only_register;
use crate::input::Operator;

impl Editor {
    /// Whether `register` refuses to take what `op`, a delete or a change,
    /// removes. The refused command is still the one `.` repeats, which then
    /// does nothing.
    pub(super) fn refuses_write(&mut self, op: Operator, register: Option<char>) -> bool {
        if !is_read_only_register(register) {
            return false;
        }
        self.dot_repeat.forget_change();
        if op == Operator::Change {
            self.set_status("Register is read-only");
        } else {
            self.report_refused_write(register);
        }
        true
    }

    /// Fails the command when `register` is read-only.
    pub(super) fn report_refused_write(&mut self, register: Option<char>) {
        if is_read_only_register(register) {
            self.set_error("Register is read-only");
        }
    }

    pub(super) fn change_without_deleting(&mut self, line: usize, col: usize) {
        self.begin_change();
        self.enter_insert_mode_at_change(line, col);
    }
}
