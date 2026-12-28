//! `u`, `CTRL-R`, `g-` and `g+`: taking steps through the undo history, and
//! leaving the cursor where Neovim's `u_undoredo` does.

use super::{Change, Editor, UndoEntry};
use crate::input::motion::last_addressable_line;

fn already_there(newest: bool) -> &'static str {
    if newest {
        "Already at newest change"
    } else {
        "Already at oldest change"
    }
}

/// The lines one change of a step wrote: where they start, and how many there
/// were before and are now.
struct WrittenLines {
    first: usize,
    removed: usize,
    restored: usize,
}

/// The choice of a cursor line while a step is applied: the line above it, in
/// Vim's terms, and the line itself.
#[derive(Clone, Copy)]
struct CursorLine {
    above: usize,
    line: usize,
}

impl Editor {
    /// Undo the last change
    pub fn undo(&mut self) {
        self.travel_history(true, 1);
    }

    /// Redo the last undone change
    pub fn redo(&mut self) {
        self.travel_history(false, 1);
    }

    /// Vim saves for undo before an operator knows whether it changes
    /// anything, so `u` still comes back here.
    pub(super) fn keep_undo_step(&mut self) {
        self.keep_undo_step_at(self.cursor.line, self.cursor.col);
    }

    /// [`Editor::keep_undo_step`] for an operator over the lines from `first`
    /// to `last`, which `'[` and `']` then bracket after `u`.
    pub(super) fn keep_undo_step_over(&mut self, first: usize, last: usize) {
        self.undo_stack
            .begin_undo_group(self.cursor.line, self.cursor.col);
        self.undo_stack.keep_step();
        self.undo_stack.note_saved_lines(first, last);
        self.undo_stack.end_undo_group();
    }

    /// [`Editor::keep_undo_step`] for an operator that starts at another
    /// place than the cursor.
    pub(super) fn keep_undo_step_at(&mut self, line: usize, col: usize) {
        self.undo_stack.begin_undo_group(line, col);
        self.undo_stack.keep_step();
        self.save_line_for_line_undo(line);
        self.undo_stack.end_undo_group();
    }

    /// `{count}u` and `{count}CTRL-R`. Running out of history part way takes
    /// the steps there are and fails.
    pub(crate) fn travel_history(&mut self, undo: bool, count: usize) {
        self.undo_stack.end_undo_group();
        let curswant = self.curswant();
        for step in 0..count.max(1) {
            if !self.take_history_step(undo, curswant) {
                if step == 0 {
                    self.set_status(already_there(!undo));
                }
                self.fail_command();
                return;
            }
        }
    }

    /// `{count}g-` and `{count}g+`: to the text as it was `count` changes
    /// earlier or later, on whichever branch (`:h g-`). Running out of states
    /// is no failure, and unlike `u` they keep curswant.
    pub(crate) fn travel_time(&mut self, newer: bool, count: usize) {
        self.undo_stack.end_undo_group();
        let curswant = self.curswant();
        let Some(route) = self.undo_stack.route_through_time(newer, count.max(1)) else {
            self.set_status(already_there(newer));
            return;
        };
        for _ in 0..route.back {
            self.take_history_step(true, curswant);
        }
        if let Some(target) = route.target {
            for _ in 0..self.undo_stack.turn_to_branch(target) {
                self.take_history_step(false, curswant);
            }
        }
        self.set_curswant(curswant);
    }

    /// Undo or redo one step, if there is one. Vim sets `''` before each.
    fn take_history_step(&mut self, undo: bool, curswant: usize) -> bool {
        let positions_now = self.positions_to_save();
        let entry = if undo {
            self.undo_stack.step_back()
        } else {
            self.undo_stack.step_forward()
        };
        let Some(entry) = entry else {
            return false;
        };
        self.record_jump();
        let last_line_before = self.buffer().addressable_line_count().saturating_sub(1);
        let cursor_line = self.apply_history_entry(&entry, undo);
        if let Some(saved) = &entry.positions {
            self.restore_saved_positions(saved);
            if undo {
                self.undo_stack.exchange_redo_positions(positions_now);
            } else {
                self.undo_stack.exchange_undo_positions(positions_now);
            }
        }

        // '[ and '] bracket the restored lines at column zero, like Vim.
        let (first, last) = entry.touched_lines(undo);
        self.undo_stack
            .set_op_marks((first.min(last_line_before), 0), (last, 0));
        self.place_cursor_after_history(&entry, cursor_line, curswant);

        if undo {
            let count = self.undo_stack.undo_count();
            self.set_status(format!("Undo: {count} change(s) remaining"));
        } else {
            let count = self.undo_stack.redo_count();
            self.set_status(format!("Redo: {count} change(s) remaining"));
        }
        true
    }

    /// Apply the changes of `entry`, and give the line the cursor belongs on:
    /// the saved one when it is in or beside the topmost block of changed
    /// lines, and otherwise the first line of that block that differs.
    fn apply_history_entry(&mut self, entry: &UndoEntry, undo: bool) -> usize {
        let saved_line = entry.cursor_before.0;
        let mut chosen: Option<CursorLine> = None;
        let count = entry.changes.len();
        for index in 0..count {
            let change = &entry.changes[if undo { count - 1 - index } else { index }];
            let (removed, restored) = if undo {
                (&change.new_text, &change.old_text)
            } else {
                (&change.old_text, &change.new_text)
            };
            let before = self.buffer().snapshot();
            self.buffers[self.current_buffer_idx].apply_change(
                change.start_line,
                change.start_col,
                removed,
                restored,
            );
            self.follow_replayed_change(change, undo);

            let written = self.changed_lines(change, removed, restored);
            self.list_change_at(written.first);
            if chosen.is_some_and(|chosen| written.first >= chosen.above) {
                continue;
            }
            let beside = written.first..=written.first + written.restored + 1;
            if beside.contains(&(saved_line + 1)) {
                chosen = Some(CursorLine {
                    above: saved_line,
                    line: saved_line,
                });
                continue;
            }
            let shared = written.restored.min(written.removed);
            let differs = (0..shared)
                .find(|&line| {
                    let line = written.first + line;
                    before.get_line(line) != self.buffer().line(line)
                })
                .unwrap_or(shared);
            if differs < written.restored {
                let line = written.first + differs;
                chosen = Some(CursorLine { above: line, line });
            } else if chosen.is_none() {
                chosen = Some(CursorLine {
                    above: written.first,
                    line: written.first,
                });
            }
        }
        chosen.map_or(saved_line, |chosen| chosen.line)
    }

    /// The lines `change` wrote, once `restored` has taken the place of
    /// `removed`.
    fn changed_lines(&self, change: &Change, removed: &str, restored: &str) -> WrittenLines {
        let start = change.start_line;
        let newlines = |text: &str| text.matches('\n').count();
        let whole_lines = |text: &str| text.is_empty() || text.ends_with('\n');
        if change.start_col == 0 && whole_lines(removed) && whole_lines(restored) {
            return WrittenLines {
                first: start,
                removed: newlines(removed),
                restored: newlines(restored),
            };
        }
        let below = |text: &str| text.is_empty() || text.starts_with('\n');
        let ends_at = |line: usize, len: usize| self.buffer().line_len(line) == len;
        let appended = below(removed)
            && below(restored)
            && match restored.rsplit_once('\n') {
                Some((_, tail)) => ends_at(start + newlines(restored), tail.chars().count()),
                None => ends_at(start, change.start_col),
            };
        let (first, rows_of_start) = if appended { (start + 1, 0) } else { (start, 1) };
        WrittenLines {
            first,
            removed: newlines(removed) + rows_of_start,
            restored: newlines(restored) + rows_of_start,
        }
    }

    /// The saved column on the saved line, and elsewhere the remembered one.
    fn place_cursor_after_history(&mut self, entry: &UndoEntry, line: usize, curswant: usize) {
        let (saved_line, saved_col) = entry.cursor_before;
        self.cursor.line = line.min(last_addressable_line(self.buffer()));
        self.cursor.col = if self.cursor.line == saved_line {
            saved_col
        } else {
            self.col_at_screen_column(self.cursor.line, curswant)
        };
        self.clamp_cursor();
        self.scroll_to_cursor();
    }
}
