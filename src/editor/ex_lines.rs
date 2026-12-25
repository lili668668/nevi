//! The Ex commands that work on whole lines. Lines count from 0 here, and a
//! range takes in its last one.

use super::shift::Shift;
use super::{Change, Editor, MarkEffect, RegisterContent};
use crate::ex::ExError;
use crate::input::Motion;

/// The first and last line of a range.
pub(crate) type Lines = (usize, usize);

/// Whether `line` is in or beside the `len` lines from `top`.
fn beside((top, len): (usize, usize), line: usize) -> bool {
    (top..=top + len + 1).contains(&(line + 1))
}

impl Editor {
    /// Line `index` without its `\n`; the `\r` of a CRLF line stays.
    pub(crate) fn raw_line(&self, index: usize) -> String {
        let mut text: String = self
            .buffer()
            .line(index)
            .map(|line| line.chunks().collect())
            .unwrap_or_default();
        if text.ends_with('\n') {
            text.pop();
        }
        text
    }

    fn raw_lines(&self, (first, last): Lines) -> Vec<String> {
        (first..=last).map(|line| self.raw_line(line)).collect()
    }

    fn lines_as_text(&self, lines: Lines) -> String {
        let mut text = String::new();
        for line in self.raw_lines(lines) {
            text.push_str(&line);
            text.push('\n');
        }
        text
    }

    /// Text from outside the buffer as a line of it.
    fn as_buffer_line(&self, mut text: String) -> String {
        if self.buffer().has_dos_cr(0) && !text.ends_with('\r') {
            text.push('\r');
        }
        text
    }

    /// Replace `count` lines from `first` with `lines`, as one change.
    pub(crate) fn splice_lines(
        &mut self,
        first: usize,
        count: usize,
        lines: &[String],
        effect: MarkEffect,
    ) {
        let total = self.buffer().addressable_line_count();
        let first = match self.buffer().is_empty() {
            true => 0,
            false => first.min(total),
        };
        let old: String = (first..(first + count).min(total))
            .filter_map(|line| self.buffer().line(line))
            .map(|line| line.chunks().collect::<String>())
            .collect();
        let mut new = lines.join("\n");
        // Recording into an empty buffer adds the line break itself.
        if !lines.is_empty() && !self.buffer().is_empty() {
            new.push('\n');
        }
        self.record_change(
            Change::new(first, 0, old.clone(), new.clone()).with_mark_effect(effect),
        );
        self.buffers[self.current_buffer_idx].apply_change(first, 0, &old, &new);
        self.mark_buffer_modified(self.current_buffer_idx);
    }

    /// Before the first change of a command: where undo returns to and what
    /// `g;` remembers.
    pub(crate) fn begin_ex_change(&mut self, line: usize, col: usize) {
        self.anchor_ex_change(line, col);
        let buffer = Some(self.buffer_key());
        self.change_list.record_in(buffer, line, col);
    }

    /// `:d`, `:>` and `:<` remember where they were run from, except in a
    /// `:g`, which has done that.
    fn record_ex_jump(&mut self) {
        if self.global_lines.is_none() {
            self.record_jump();
        }
    }

    /// Where Vim's undo goes back to: the cursor when it is in or beside the
    /// lines changed, `len` of them from `top`, and otherwise `top` in the
    /// column aimed for.
    pub(crate) fn near_change(
        &self,
        (top, len): (usize, usize),
        cursor: (usize, usize),
        curswant: usize,
    ) -> (usize, usize) {
        if beside((top, len), cursor.0) {
            return cursor;
        }
        (top, self.column_on(top, curswant))
    }

    /// The character at screen column `curswant` of `line`, or of the last
    /// line when there is no such line.
    fn column_on(&self, line: usize, curswant: usize) -> usize {
        let last = self.buffer().addressable_line_count().saturating_sub(1);
        let line = line.min(last);
        let end = self.buffer().line_len(line).saturating_sub(1);
        self.col_at_screen_column(line, curswant).min(end)
    }

    pub(crate) fn cursor_to_first_non_blank(&mut self, line: usize) {
        let last = self.buffer().addressable_line_count().saturating_sub(1);
        self.cursor.line = line.min(last);
        self.cursor.col = self.find_first_non_blank(self.cursor.line);
        self.desired_col = None;
        self.clamp_cursor();
        self.scroll_to_cursor();
    }

    /// Put the cursor on `line` in the column it was aiming for.
    pub(crate) fn cursor_to_line(&mut self, line: usize, curswant: usize) {
        let last = self.buffer().addressable_line_count().saturating_sub(1);
        self.cursor.line = line.min(last);
        self.move_to_curswant(curswant);
        self.scroll_to_cursor();
    }

    /// A range with no command goes to its last line. It keeps the column
    /// and, unlike `G`, is no jump.
    pub(crate) fn goto_ex_line(&mut self, line: usize) {
        let curswant = self.curswant();
        self.cursor_to_line(line, curswant);
    }

    /// The screen column vertical motions aim for.
    pub(crate) fn ex_column(&self) -> usize {
        self.curswant()
    }

    /// A `:g` starts each line in column 0 and keeps the column it aims for.
    pub(crate) fn go_to_global_line(&mut self, line: usize, curswant: usize) {
        self.cursor.line = line;
        self.cursor.col = 0;
        self.clamp_cursor();
        self.set_curswant(curswant);
    }

    /// `:d`
    pub(crate) fn delete_ex_lines(&mut self, lines: Lines, register: Option<char>) {
        if self.reject_read_only_edit() {
            return;
        }
        let curswant = self.curswant();
        let text = self.lines_as_text(lines);
        self.record_ex_jump();
        self.cursor_to_line(lines.0, curswant);
        let col = self.cursor.col;
        self.begin_ex_change(lines.0, col);
        self.splice_lines(lines.0, lines.1 - lines.0 + 1, &[], MarkEffect::Linewise);
        // Ctrl-r comes back to the same place while there is such a line.
        let redo = match lines.0 < self.buffer().addressable_line_count() {
            true => col,
            false => self.column_on(lines.0, curswant),
        };
        self.undo_stack.redo_to((lines.0, redo));
        self.registers
            .delete(register, RegisterContent::Lines(text), false);
        self.cursor_to_first_non_blank(lines.0);
        let line = self.cursor.line;
        // At the end of the buffer `']` is at the cursor.
        let end = if line < lines.0 { self.cursor.col } else { 0 };
        self.undo_stack.set_op_marks((line, 0), (line, end));
    }

    /// `:y`
    pub(crate) fn yank_ex_lines(&mut self, lines: Lines, register: Option<char>) {
        let text = self.lines_as_text(lines);
        self.registers.yank(register, RegisterContent::Lines(text));
        self.set_yank_marks(lines.0, 0, lines.1, 0, true);
        let count = lines.1 - lines.0 + 1;
        if count > 2 {
            self.set_status(format!("{count} lines yanked"));
        }
    }

    /// `:t`: copy the lines so that the copy starts at line `to`.
    pub(crate) fn copy_ex_lines(&mut self, lines: Lines, to: usize) {
        if self.reject_read_only_edit() {
            return;
        }
        let curswant = self.curswant();
        let copied = self.raw_lines(lines);
        let cursor = (self.cursor.line, self.cursor.col);
        let (line, col) = self.near_change((to, 0), cursor, curswant);
        self.begin_ex_change(line, col);
        // The column undo leaves the cursor in, for Ctrl-r to aim at.
        let last = self.buffer().addressable_line_count().saturating_sub(1);
        let undone = self.screen_cells(to.min(last), col).0;
        self.splice_lines(to, 0, &copied, MarkEffect::Linewise);
        let redo = self.near_change((to, copied.len()), cursor, undone);
        self.undo_stack.redo_to(redo);
        let last = to + copied.len() - 1;
        self.cursor_to_line(last, curswant);
        self.undo_stack.set_op_marks((to, 0), (last, 0));
    }

    /// `:m`: move the lines below line `below`, counted from 1; 0 is the top.
    pub(crate) fn move_ex_lines(&mut self, lines: Lines, below: usize) -> Result<(), ExError> {
        let (first, last) = lines;
        let count = last - first + 1;
        if below > first && below <= last {
            return Err(ExError::new(
                "E134: Cannot move a range of lines into itself",
            ));
        }
        let curswant = self.curswant();
        if below == first || below == last + 1 {
            self.cursor_to_line(last, curswant);
            return Ok(());
        }
        if self.reject_read_only_edit() {
            return Ok(());
        }
        let to = if below > last { below - count } else { below };
        let moved = self.raw_lines(lines);
        // Vim has put the copy in place before it takes the lines away.
        let source = if to < first { first + count } else { first };
        // Vim's move is two changes, the copy and then the deletion, and the
        // one undone or redone later counts only when it is higher up.
        let cursor = (self.cursor.line, self.cursor.col);
        let end = |(top, len): (usize, usize), (other, other_len): (usize, usize), col| {
            let higher = other < top && beside((other, other_len), cursor.0);
            match beside((top, len), cursor.0) || higher {
                true => cursor,
                false => (top, col),
            }
        };
        let column = self.column_on(source, curswant);
        let (line, col) = end((source, count), (below, 0), column);
        self.begin_ex_change(line, col);
        self.splice_lines(first, count, &[], MarkEffect::Moved { to });
        self.splice_lines(to, 0, &moved, MarkEffect::Placed);
        self.undo_stack
            .redo_to(end((below, count), (source, 0), col));
        let end = to + count - 1;
        self.cursor_to_line(end, curswant);
        self.undo_stack.set_op_marks((to, 0), (end, 0));
        Ok(())
    }

    /// `:j` and `:j!`
    pub(crate) fn join_ex_lines(&mut self, lines: Lines, spaces: bool) {
        self.join_ex_lines_as_j(lines, spaces);
        self.cursor_to_first_non_blank(lines.0);
    }

    /// Join the lines, leaving the cursor where `J` does.
    pub(crate) fn join_ex_lines_as_j(&mut self, (first, last): Lines, spaces: bool) {
        if self.reject_read_only_edit() {
            return;
        }
        self.cursor.line = first;
        self.clamp_cursor();
        self.begin_ex_change(first, self.cursor.col);
        let count = last - first + 1;
        if spaces {
            self.join_lines_count(count);
        } else {
            self.join_lines_no_space_count(count);
        }
    }

    /// `:>` and `:<`, `levels` shiftwidths.
    pub(crate) fn shift_ex_lines(&mut self, lines: Lines, right: bool, levels: usize) {
        if self.reject_read_only_edit() {
            return;
        }
        let shift = if right { Shift::Right } else { Shift::Left };
        let column = self.curswant();
        self.record_ex_jump();
        self.cursor_to_line(lines.0, column);
        self.begin_ex_change(lines.0, self.cursor.col);
        let col = self.cursor.col;
        let version = self.buffer().version();
        let last_line = self.raw_line(lines.1);
        self.shift_lines(lines.0, lines.1, shift, levels, column, Some(col));
        // Vim has changed the lines even when their indent stays.
        if self.buffer().version() == version {
            let same = self.raw_lines(lines);
            self.splice_lines(lines.0, same.len(), &same, MarkEffect::Placed);
        }
        match self.raw_line(lines.1) == last_line {
            true => self.cursor_to_line(lines.1, column),
            false => self.cursor_to_first_non_blank(lines.1),
        }
        let end = self.buffer().line_len(lines.1).saturating_sub(1);
        self.undo_stack.set_op_marks((lines.0, 0), (lines.1, end));
    }

    /// Put `lines` in place of the range, as a filter does.
    pub(crate) fn filter_ex_lines(&mut self, (first, last): Lines, lines: Vec<String>) {
        if self.reject_read_only_edit() {
            return;
        }
        let lines: Vec<_> = lines
            .into_iter()
            .map(|line| self.as_buffer_line(line))
            .collect();
        self.cursor.line = first;
        self.begin_ex_change(first, 0);
        self.splice_lines(first, last - first + 1, &lines, MarkEffect::Linewise);
        self.cursor_to_first_non_blank(first);
        // With nothing left `']` is the line above.
        let end = (first + lines.len()).saturating_sub(1);
        self.undo_stack.set_op_marks((first, 0), (end, 0));
    }

    /// `!{motion}`: type the range of the lines and wait for the command.
    pub(crate) fn begin_filter(&mut self, start: (usize, usize), end_line: usize) {
        let first = start.0;
        if self.cursor.line != first {
            self.cursor.line = first;
            self.cursor.col = start.1;
        }
        self.clamp_cursor();
        self.scroll_to_cursor();
        let last = self.buffer().addressable_line_count().saturating_sub(1);
        let end_line = end_line.min(last);
        let range = match end_line - first {
            0 => ".".to_string(),
            _ if end_line == last => ".,$".to_string(),
            below => format!(".,.+{below}"),
        };
        self.enter_command_mode_with_input(format!("{range}!"));
        self.command_line.filter_prompt = true;
        // Vim records the operator for `.` even when the prompt is left.
        self.dot_repeat.mark_operator();
    }

    pub(crate) fn filter_motion(&mut self, motion: Motion, count: usize) {
        if let Some(region) = self.motion_region(motion, count) {
            self.begin_filter((region.start.line, region.start.col), region.end.line);
        }
    }

    /// `!!`
    pub(crate) fn filter_line(&mut self, count: usize) {
        let start = (self.cursor.line, self.cursor.col);
        self.begin_filter(start, start.0.saturating_add(count.saturating_sub(1)));
    }

    /// `:r`: put `lines` so that they start at line `at`. The cursor goes to
    /// the first line of a file and to the last of a command's output.
    pub(crate) fn read_ex_lines(&mut self, at: usize, lines: Vec<String>, from_command: bool) {
        if self.reject_read_only_edit() {
            return;
        }
        let mut lines: Vec<_> = lines
            .into_iter()
            .map(|line| self.as_buffer_line(line))
            .collect();
        let count = lines.len();
        let above = at.saturating_sub(1);
        // The one empty line of an empty buffer stays.
        if self.buffer().is_empty() && count > 0 {
            let empty = if at == 0 { count } else { 0 };
            lines.insert(empty, String::new());
        }
        let first = if self.buffer().is_empty() { 0 } else { at };
        if from_command {
            // Undo returns to the line the output was put below, also when
            // there is none.
            self.begin_ex_change(above, 0);
            self.splice_lines(first, 0, &lines, MarkEffect::Linewise);
            if count == 0 {
                self.undo_stack.set_op_marks((above, 0), (above, 0));
                return;
            }
        } else {
            let cursor = (self.cursor.line, self.cursor.col);
            let indent = lines
                .get(at - first)
                .map_or(0, |line| line.len() - line.trim_start().len());
            let (line, col) = if (at..=at + 1).contains(&(cursor.0 + 1)) {
                cursor
            } else {
                (at, 0)
            };
            self.begin_ex_change(line, col);
            let redo = if (at..=at + count + 1).contains(&(cursor.0 + 1)) {
                cursor
            } else {
                (at, indent)
            };
            self.undo_stack.redo_to(redo);
            self.splice_lines(first, 0, &lines, MarkEffect::Linewise);
            if count == 0 {
                self.cursor_to_first_non_blank(at);
                self.undo_stack.set_op_marks((above, 0), (above, 0));
                return;
            }
        }
        let last = at + count - 1;
        self.cursor_to_first_non_blank(if from_command { last } else { at });
        self.undo_stack.set_op_marks((at, 0), (last, 0));
    }
}
