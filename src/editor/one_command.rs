//! `CTRL-O` in Insert and Replace mode (`:h i_CTRL-O`): one Normal mode
//! command runs where the cursor is, then typing goes on.

use super::{Cursor, Editor, Mode, RegisterContent};
use crate::input::Motion;

/// What is needed to go back to typing once the command is done.
#[derive(Debug, Clone, Copy)]
pub struct InsertRestart {
    replace: bool,
    /// The line whose end the cursor stood at when `CTRL-O` was typed.
    end_of_line: Option<usize>,
    /// Visual `I` and `A` enter Insert mode and still come back.
    through_insert: bool,
}

impl InsertRestart {
    /// The key that typed in front of what follows gets the mode back.
    pub(crate) fn start_key(self) -> char {
        if self.replace { 'R' } else { 'i' }
    }

    pub(crate) fn label(self) -> &'static str {
        if self.replace {
            "(REPLACE)"
        } else {
            "(INSERT)"
        }
    }

    pub(crate) fn survives_insert(self) -> bool {
        self.through_insert
    }
}

impl Editor {
    /// Leave Insert or Replace mode for one command. A count of the insert is
    /// dropped, and the cursor only moves when it stood past the last
    /// character.
    pub(crate) fn start_one_command(&mut self) {
        let replace = self.mode == Mode::Replace;
        let curswant = self.curswant();
        let line = self.cursor.line;
        let at_end = self.cursor.col >= self.buffer().line_len(line);
        self.pending_insert_register = false;
        self.insert_session.count = 1;

        let block_start = self.end_typing();
        self.insert_restart = Some(InsertRestart {
            replace,
            end_of_line: at_end.then_some(line),
            through_insert: false,
        });
        if let Some((line, col)) = block_start {
            self.cursor.line = line;
            self.cursor.col = col;
        }
        let Cursor { line, col } = self.cursor;
        let last = self.buffer().last_char_col(line);
        self.cursor.col = self.buffer().char_start(line, col.min(last));
        self.set_curswant(curswant);
        let version = self.buffer().version();
        let buffer_idx = self.current_buffer_idx;
        self.dot_repeat.end_by_one_command(version, buffer_idx);
    }

    /// The command is done. The cursor goes past the last character again if
    /// it was there before, or if the column it wants lies further right.
    pub(crate) fn finish_one_command(&mut self) {
        let Some(restart) = self.insert_restart.take() else {
            return;
        };
        let curswant = self.curswant();
        let line = self.cursor.line;
        let len = self.buffer().line_len(line);
        if len > 0 && self.buffer().char_end(line, self.cursor.col) == len {
            let (start, end) = self.screen_cells(line, self.cursor.col);
            let shown_at = if self.buffer().char_at(line, self.cursor.col) == Some('\t') {
                end - 1
            } else {
                start
            };
            if restart.end_of_line == Some(line) || curswant > shown_at {
                self.cursor.col = len;
            }
        }

        if restart.replace {
            self.enter_replace_mode(1);
        } else {
            self.resume_insert_mode();
        }
        self.insert_session.resumed = true;
        self.clamp_cursor();
        self.set_curswant(curswant);
        self.scroll_to_cursor();
        let version = self.buffer().version();
        let buffer_idx = self.current_buffer_idx;
        self.dot_repeat.resume_session(version, buffer_idx, 'i');
    }

    /// `0`, `^`, `g0` and `g^` forget that the cursor was at the end of the
    /// line, so it is not put back there.
    pub(crate) fn note_one_command_motion(&mut self, motion: Motion) {
        let to_a_column = matches!(
            motion,
            Motion::LineStart
                | Motion::FirstNonBlank
                | Motion::DisplayLineStart
                | Motion::DisplayLineFirstNonBlank
        );
        if to_a_column && let Some(restart) = &mut self.insert_restart {
            restart.end_of_line = None;
        }
    }

    /// After `i_CTRL-O`, `p` and `P` leave the cursor behind characterwise
    /// text, as `gp` and `gP` do.
    pub(super) fn puts_behind_text(&mut self, register: Option<char>) -> bool {
        self.insert_restart.is_some()
            && matches!(
                self.content_to_paste(register),
                Some(RegisterContent::Chars(_))
            )
    }

    /// After an operator Vim takes the wanted column from where it left the
    /// cursor.
    pub(crate) fn note_one_command_operator(&mut self) {
        if self.insert_restart.is_some() {
            self.expire_curswant();
        }
    }

    /// The command entered Insert mode through Visual `I` or `A`, after which
    /// the first insert is still to be resumed.
    pub(crate) fn keep_restart_through_insert(&mut self) {
        if let Some(restart) = &mut self.insert_restart {
            restart.through_insert = true;
        }
    }
}
