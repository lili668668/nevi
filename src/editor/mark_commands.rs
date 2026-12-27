//! `m{a-zA-Z}`, `'{a-zA-Z}` and `` `{a-zA-Z} ``.

use std::path::PathBuf;

use super::{Editor, Mark, Marks};

impl Editor {
    /// What the marks of the current buffer are filed under.
    pub(crate) fn buffer_key(&self) -> String {
        if let Some(ref path) = self.buffers[self.current_buffer_idx].path {
            path.to_string_lossy().to_string()
        } else {
            format!("__unnamed_{}", self.current_buffer_idx)
        }
    }

    /// Set a mark at the current cursor position
    pub fn set_mark(&mut self, name: char) {
        if !Marks::is_valid_mark(name) {
            self.set_status(format!("Invalid mark: {}", name));
            self.fail_command();
            return;
        }

        let buffer_key = self.buffer_key();
        let buffer = &self.buffers[self.current_buffer_idx];
        self.marks
            .set(&buffer_key, buffer, name, self.cursor.line, self.cursor.col);
        self.set_status(format!("Mark '{}' set", name));
    }

    /// Jump to the line of a mark (first non-blank character)
    pub fn goto_mark_line(&mut self, name: char) {
        self.goto_mark(name, false);
    }

    /// Jump to the exact position of a mark (line and column)
    pub fn goto_mark_exact(&mut self, name: char) {
        self.goto_mark(name, true);
    }

    fn goto_mark(&mut self, name: char, exact: bool) {
        if !Marks::is_valid_mark(name) {
            self.set_status(format!("Invalid mark: {}", name));
            self.fail_command();
            return;
        }

        if exact {
            self.note_linewise(false);
        }
        let buffer_key = self.buffer_key();
        let Some(mark) = self.marks.get(&buffer_key, name).cloned() else {
            self.report_unset_mark(name);
            return;
        };
        if name.is_uppercase() && !mark.is_in(self.buffer()) {
            match self.show_buffer_of_mark(&mark) {
                Ok(true) => self.move_to_mark(&mark, exact),
                Ok(false) => self.report_unset_mark(name),
                Err(error) => {
                    self.set_error(format!("Couldn't open the file for that mark: {}", error));
                    self.fail_command();
                }
            }
            return;
        }

        self.record_jump();
        self.move_to_mark(&mark, exact);
    }

    fn report_unset_mark(&mut self, name: char) {
        self.set_status(format!("Mark '{}' not set", name));
        self.fail_command();
    }

    /// Show the buffer or file a global mark is in. False when it was set in a
    /// buffer without a file name that is gone.
    fn show_buffer_of_mark(&mut self, mark: &Mark) -> anyhow::Result<bool> {
        if mark.buffer.is_some() {
            let index = self.buffer_index_of_mark(mark);
            return Ok(index.is_some_and(|index| self.switch_to_buffer(index)));
        }
        match &mark.path {
            Some(path) => self.open_file(path.clone()).map(|()| true),
            None => Ok(false),
        }
    }

    fn move_to_mark(&mut self, mark: &Mark, exact: bool) {
        self.note_linewise(!exact);
        let last_line = self.buffer().len_lines().saturating_sub(1);
        self.cursor.line = mark.line.min(last_line);
        self.cursor.col = if exact {
            mark.col
        } else {
            self.find_first_non_blank(self.cursor.line)
        };
        self.clamp_cursor();
        self.scroll_to_cursor();
    }

    /// The buffer a mark set without a file name is in.
    pub(super) fn buffer_index_of_mark(&self, mark: &Mark) -> Option<usize> {
        self.buffers
            .iter()
            .position(|buffer| Some(buffer.id()) == mark.buffer)
    }

    /// The file a global mark is in, if it has one by now.
    pub(super) fn file_of_mark(&self, mark: &Mark) -> Option<PathBuf> {
        mark.path.clone().or_else(|| {
            let index = self.buffer_index_of_mark(mark)?;
            self.buffers[index].path.clone()
        })
    }
}
