//! Where the cursor has been: the jump list (`:h jumplist`), the change list
//! (`:h changelist`) and the previous context mark `''`.

use std::collections::HashSet;

use super::{Change, Editor, Mode};
use crate::input::Motion;

/// Whether `motion` is one of Vim's `:h jump-motions`.
pub(super) fn is_jump_motion(motion: Motion) -> bool {
    matches!(
        motion,
        Motion::FileStart
            | Motion::FileEnd
            | Motion::GotoLine(_)
            | Motion::BufferEnd(_)
            | Motion::NextMark { .. }
            | Motion::GotoPercent(..=100)
            | Motion::GoToByte
            | Motion::ScreenTop
            | Motion::ScreenMiddle
            | Motion::ScreenBottom
            | Motion::ParagraphForward
            | Motion::ParagraphBackward
            | Motion::SentenceForward
            | Motion::SentenceBackward
            | Motion::SectionForward
            | Motion::SectionBackward
            | Motion::SectionEndForward
            | Motion::SectionEndBackward
            | Motion::MatchingBracket
            | Motion::NextFold
            | Motion::PreviousFold
            | Motion::FoldStart
            | Motion::FoldEnd
    )
}

/// A position in the jump list
#[derive(Debug, Clone)]
pub struct JumpLocation {
    /// Path to the file (None for scratch buffers)
    pub path: Option<std::path::PathBuf>,
    /// Line number
    pub line: usize,
    /// Column number
    pub col: usize,
}

/// Jump list for navigation history (like Vim's Ctrl+o/Ctrl+i)
#[derive(Debug, Clone, Default)]
pub struct JumpList {
    /// List of jump locations
    pub(super) jumps: Vec<JumpLocation>,
    /// Current position in the jump list
    /// When position == jumps.len(), we're "at the end" (current location, not navigating)
    position: usize,
}

impl JumpList {
    const MAX_JUMPS: usize = 100;

    /// Check if we're at the end (not navigating history)
    fn is_at_end(&self) -> bool {
        self.position >= self.jumps.len()
    }

    /// Record a jump (before jumping to a new location). The entries newer
    /// than the one navigated to stay.
    pub fn record(&mut self, path: Option<std::path::PathBuf>, line: usize, col: usize) {
        self.jumps.push(JumpLocation { path, line, col });
        if self.jumps.len() > Self::MAX_JUMPS {
            self.jumps.remove(0);
        }
        self.position = self.jumps.len();
    }

    /// All recorded jumps, oldest first (for shada export).
    pub fn entries(&self) -> &[JumpLocation] {
        &self.jumps
    }

    /// Replace the list with a previous session's jumps, positioned at the
    /// end so the first Ctrl+o walks back from the current location.
    pub fn restore(&mut self, jumps: Vec<JumpLocation>) {
        self.position = jumps.len();
        self.jumps = jumps;
    }

    /// Vim keeps only the newest of the jumps that share a line.
    pub(super) fn drop_older_duplicates(&mut self) {
        let mut lines = HashSet::new();
        let mut keep = vec![true; self.jumps.len()];
        for (idx, jump) in self.jumps.iter().enumerate().rev() {
            keep[idx] = lines.insert((jump.path.clone(), jump.line));
        }
        let dropped_before_position = keep.iter().take(self.position).filter(|kept| !**kept);
        self.position -= dropped_before_position.count();
        let mut keep = keep.into_iter();
        self.jumps.retain(|_| keep.next().unwrap_or(true));
    }

    /// Go back one entry (Ctrl+o)
    pub fn go_back(
        &mut self,
        current_path: Option<std::path::PathBuf>,
        current_line: usize,
        current_col: usize,
    ) -> Option<&JumpLocation> {
        self.go_back_steps(current_path, current_line, current_col, 1)
    }

    /// `[count]` Ctrl+o, which does nothing when the list is too short. Leaving
    /// the end of the list adds the cursor, so that Ctrl+i can come back, in
    /// place of an entry for its own line.
    pub fn go_back_steps(
        &mut self,
        current_path: Option<std::path::PathBuf>,
        current_line: usize,
        current_col: usize,
        steps: usize,
    ) -> Option<&JumpLocation> {
        self.drop_older_duplicates();
        let leaving_end = self.is_at_end();
        if leaving_end
            && self
                .jumps
                .last()
                .is_some_and(|last| last.path == current_path && last.line == current_line)
        {
            self.jumps.pop();
            self.position -= 1;
        }
        let target = self.position.checked_sub(steps)?;
        if leaving_end {
            self.record(current_path, current_line, current_col);
        }
        self.position = target;
        self.jumps.get(target)
    }

    /// Go forward one entry (Ctrl+i)
    pub fn go_forward(&mut self) -> Option<&JumpLocation> {
        self.go_forward_steps(1)
    }

    /// `[count]` Ctrl+i, with the same rule for a short list.
    pub fn go_forward_steps(&mut self, steps: usize) -> Option<&JumpLocation> {
        self.drop_older_duplicates();
        let target = self.position.saturating_add(steps);
        if target >= self.jumps.len() {
            return None;
        }
        self.position = target;
        self.jumps.get(target)
    }
}

/// A position in the change list (where edits occurred)
#[derive(Debug, Clone)]
pub struct ChangeLocation {
    /// Line number
    pub line: usize,
    /// Column number
    pub col: usize,
    /// The [`Editor::buffer_key`] of the changed buffer
    pub buffer: Option<String>,
}

/// Change list for navigating to previous edit positions (g; and g,)
#[derive(Debug, Default)]
pub struct ChangeList {
    /// List of change locations
    pub(super) changes: Vec<ChangeLocation>,
    /// Current position in the change list
    /// When position == changes.len(), we're "at the end" (not navigating)
    pub(super) position: usize,
    /// Set while another buffer is edited, whose changes are not listed
    pub(super) muted: bool,
    /// An undo step began and has no entry of its own yet.
    new_step: bool,
    /// Where the text being typed ends.
    typed_to: Option<(usize, usize)>,
}

impl ChangeList {
    /// Maximum number of changes to track
    const MAX_CHANGES: usize = 100;

    /// Vim's `'textwidth'` stand-in: nearer changes on a line share an entry.
    const NEAR_COLUMNS: usize = 79;

    /// Record the change of a new undo step.
    pub fn record(&mut self, line: usize, col: usize) {
        self.begin_step();
        self.note(None, line, col);
    }

    /// The next change may get an entry of its own.
    pub(super) fn begin_step(&mut self) {
        self.new_step = true;
    }

    /// Vim's `changed_common`: the newest entry follows every change, and only
    /// the first change of an undo step, away from it, adds one.
    pub(super) fn note(&mut self, buffer: Option<String>, line: usize, col: usize) {
        if self.muted {
            return;
        }
        self.typed_to = None;
        let location = ChangeLocation { line, col, buffer };
        let adds = self.changes.last().is_none_or(|last| {
            self.new_step
                && (last.line != line
                    || last.buffer != location.buffer
                    || last.col.abs_diff(col) > Self::NEAR_COLUMNS)
        });
        match self.changes.last_mut() {
            Some(last) if !adds => *last = location,
            _ => {
                self.changes.push(location);
                self.new_step = false;
                if self.changes.len() > Self::MAX_CHANGES {
                    self.changes.remove(0);
                }
            }
        }
        self.position = self.changes.len();
    }

    /// `g;`: a count past the oldest change stops there, and it fails only
    /// when already on it.
    pub fn go_older(&mut self, count: usize) -> Option<&ChangeLocation> {
        if self.position > 0 {
            self.position = self.position.saturating_sub(count);
            self.changes.get(self.position)
        } else {
            None
        }
    }

    /// `g,`, which stops at the newest change in the same way.
    pub fn go_newer(&mut self, count: usize) -> Option<&ChangeLocation> {
        let newest = self.changes.len().checked_sub(1)?;
        if self.position == newest {
            return None;
        }
        self.position = self.position.saturating_add(count).min(newest);
        self.changes.get(self.position)
    }

    /// Get the most recent change position without changing list navigation.
    pub fn latest(&self) -> Option<&ChangeLocation> {
        self.changes.last()
    }

    /// Check if we have any changes recorded
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }
}

/// Where `''` is in a buffer before any jump. Neovim starts it on the first
/// non-blank of line 1 of the text it loaded, and from then on moves and
/// deletes it like any other mark.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) enum LoadedContext {
    /// The text is as it was loaded, so its first line says where that is.
    #[default]
    Unchanged,
    At(usize, usize),
    Deleted,
}

impl Editor {
    /// Keep `'.` and the change list on the change being made. Neovim takes
    /// what is typed in one go as one change, at its first character.
    pub(super) fn note_change_position(&mut self, change: &Change) {
        let typed = self.mode == Mode::Insert
            && change.old_text.is_empty()
            && !change.new_text.contains('\n');
        let start = (change.start_line, change.start_col);
        let end = (start.0, start.1 + change.new_text.chars().count());
        if self.change_list.muted {
            return;
        }
        if typed && self.change_list.typed_to == Some(start) {
            self.change_list.typed_to = Some(end);
            return;
        }
        if self.undo_stack.starts_step() {
            self.change_list.begin_step();
        }
        let (line, col) = change.listed_position();
        let buffer = Some(self.buffer_key());
        self.change_list.note(buffer, line, col);
        self.change_list.typed_to = typed.then_some(end);
    }

    /// Move `'.` to the start of `line`, for what Vim reports as a change of
    /// whole lines.
    pub(super) fn list_change_at(&mut self, line: usize) {
        self.list_change(line, 0);
    }

    /// Move `'.` and the newest entry of the change list.
    pub(super) fn list_change(&mut self, line: usize, col: usize) {
        let buffer = Some(self.buffer_key());
        self.change_list.note(buffer, line, col);
    }

    /// Record current position in jump list (call before jumping)
    pub fn record_jump(&mut self) {
        self.record_jump_at(self.cursor.line, self.cursor.col);
    }

    /// Record a jump from `line`/`col` in the current buffer, for motions
    /// that only count as a jump once they have moved the cursor.
    pub(super) fn record_jump_at(&mut self, line: usize, col: usize) {
        let path = self.buffer().path.clone();
        let replaced = self.previous_jump_position.replace((line, col));
        let was_deleted = std::mem::take(&mut self.previous_jump_deleted)
            || matches!(self.buffer().loaded_context, LoadedContext::Deleted);
        self.replaced_previous_context = (replaced.is_some() || !was_deleted).then_some(replaced);
        self.jump_list.record(path, line, col);
    }

    /// Give `''` its place in the loaded text, before that text first changes.
    pub(super) fn settle_loaded_context(&mut self) {
        if let Some((line, col)) = self.loaded_context() {
            self.buffers[self.current_buffer_idx].loaded_context = LoadedContext::At(line, col);
        }
    }

    fn loaded_context(&self) -> Option<(usize, usize)> {
        match self.buffer().loaded_context {
            LoadedContext::Unchanged => Some((0, self.find_first_non_blank(0))),
            LoadedContext::At(line, col) => Some((line, col)),
            LoadedContext::Deleted => None,
        }
    }

    /// Vim's `checkpcmark`, after each command: a jump that did not move the
    /// cursor, or whose command deleted the line it left, leaves `''` where it
    /// was.
    pub(crate) fn check_previous_context(&mut self) {
        let Some(replaced) = self.replaced_previous_context.take() else {
            return;
        };
        let here = (self.cursor.line, self.cursor.col);
        let deleted = self.previous_jump_position.is_none() && self.previous_jump_deleted;
        if deleted || self.previous_jump_position == Some(here) {
            self.previous_jump_position = replaced;
            self.previous_jump_deleted = false;
        }
    }

    /// Where `''` leads in this window, where the loaded text put it until
    /// there has been a jump. Vim keeps it as a position without a file, and
    /// one below the last line of the text shown now fails.
    pub(super) fn previous_context(&self) -> Option<(usize, usize)> {
        let position = match self.previous_jump_position {
            Some(position) => Some(position),
            None if self.previous_jump_deleted => None,
            None => self.loaded_context(),
        };
        position.filter(|(line, _)| *line < self.buffer().addressable_line_count())
    }

    /// Put `''` of a window that came to show another buffer at `line` and
    /// `col` of that buffer.
    pub(super) fn set_previous_context(&mut self, line: usize, col: usize) {
        self.previous_jump_position = Some((line, col));
        self.previous_jump_deleted = false;
        self.replaced_previous_context = None;
    }

    /// Editing a file puts `''` on its first line. Only `:bnext`, `:buffer`
    /// and the like keep the position that was left.
    pub(crate) fn reset_previous_context(&mut self) {
        self.set_previous_context(0, 0);
    }

    /// The same for a text that takes the place of an empty buffer. Until
    /// there has been a jump, as at startup, `''` stays where the loaded text
    /// puts it.
    pub(super) fn reset_previous_context_after_jumps(&mut self) {
        if self.previous_jump_position.is_some() || self.previous_jump_deleted {
            self.reset_previous_context();
        }
    }

    /// Go back in the jump list (Ctrl+o). A count goes back that many entries;
    /// if the count exceeds the list, the cursor stays put (:h CTRL-O).
    pub fn jump_back(&mut self, count: usize) -> bool {
        let path = self.buffer().path.clone();
        let (line, col) = (self.cursor.line, self.cursor.col);
        let leaving_end = self.jump_list.is_at_end();
        let Some(location) = self
            .jump_list
            .go_back_steps(path, line, col, count.max(1))
            .cloned()
        else {
            return false;
        };
        if leaving_end {
            self.replaced_previous_context = Some(self.previous_jump_position.replace((line, col)));
        }
        self.jump_to_list_location(location)
    }

    /// Go forward in the jump list (Ctrl+i). Same count rules as jump_back.
    pub fn jump_forward(&mut self, count: usize) -> bool {
        let Some(location) = self.jump_list.go_forward_steps(count.max(1)).cloned() else {
            return false;
        };
        self.jump_to_list_location(location)
    }

    fn jump_to_list_location(&mut self, location: JumpLocation) -> bool {
        if location.path != self.buffer().path {
            if let Some(path) = location.path {
                if self.open_file(path).is_err() {
                    return false;
                }
            }
        }
        self.note_linewise(false);
        self.cursor.line = location.line;
        self.cursor.col = location.col;
        self.clamp_cursor();
        self.scroll_to_cursor();
        true
    }

    /// Jump to the line of the previous position ('' command).
    pub fn jump_to_previous_position_line(&mut self) -> bool {
        self.jump_to_previous_position(false)
    }

    /// Jump to the exact previous position (`` command).
    pub fn jump_to_previous_position_exact(&mut self) -> bool {
        self.jump_to_previous_position(true)
    }

    /// Going to `''` is a jump itself, so doing it again comes back.
    fn jump_to_previous_position(&mut self, exact: bool) -> bool {
        let Some((line, col)) = self.previous_context() else {
            self.fail_command();
            return false;
        };
        self.note_linewise(!exact);
        self.record_jump();
        self.cursor.line = line;
        self.cursor.col = if exact {
            col
        } else {
            self.find_first_non_blank(line)
        };
        self.clamp_cursor();
        self.scroll_to_cursor();
        true
    }
}
