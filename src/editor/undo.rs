use super::line_undo::LineSave;
use super::mark_adjust::{MarkEffect, SavedPositions, replayed_block};
use super::undo_tree::{Route, UndoTree};
use std::time::{Duration, Instant};

/// Default interval for grouping edits (300ms)
const DEFAULT_GROUP_INTERVAL: Duration = Duration::from_millis(300);

/// A single change that can be undone/redone
#[derive(Debug, Clone)]
pub struct Change {
    /// Starting position (line, col) of the change
    pub start_line: usize,
    pub start_col: usize,
    /// The text that was removed (empty for pure insertions)
    pub old_text: String,
    /// The text that was inserted (empty for pure deletions)
    pub new_text: String,
    /// How remembered positions follow the lines this change moves.
    pub mark_effect: MarkEffect,
}

impl Change {
    pub fn new(start_line: usize, start_col: usize, old_text: String, new_text: String) -> Self {
        Self {
            start_line,
            start_col,
            old_text,
            new_text,
            mark_effect: MarkEffect::Auto,
        }
    }

    /// Say how marks follow a change whose text alone does not tell.
    pub fn with_mark_effect(mut self, mark_effect: MarkEffect) -> Self {
        self.mark_effect = mark_effect;
        self
    }

    /// Create a change for inserting text
    pub fn insert(line: usize, col: usize, text: String) -> Self {
        Self::new(line, col, String::new(), text)
    }

    /// Create a change for deleting text
    pub fn delete(line: usize, col: usize, text: String) -> Self {
        Self::new(line, col, text, String::new())
    }

    /// Create a change for replacing an entire line
    pub fn replace_line(line: usize, old_text: String, new_text: String) -> Self {
        Self::new(line, 0, old_text, new_text)
    }

    /// Create the inverse of this change (for undo)
    pub fn inverse(&self) -> Self {
        Self {
            start_line: self.start_line,
            start_col: self.start_col,
            old_text: self.new_text.clone(),
            new_text: self.old_text.clone(),
            mark_effect: self.mark_effect,
        }
    }

    /// Where the `'[` and `']` marks land for this change: its start and
    /// the last character of the new text. A pure delete brackets its
    /// start, and linewise text ends on the last character before its
    /// trailing newline (Vim stores "past the end" there; the jump clamps).
    pub fn mark_span(&self) -> ((usize, usize), (usize, usize)) {
        // A linewise put after a line is recorded as "\n" + text at the end
        // of that line; the marks belong to the new line it opens.
        let (start, text) = match self.new_text.strip_prefix('\n') {
            Some(rest) => ((self.start_line + 1, 0), rest),
            None => ((self.start_line, self.start_col), self.new_text.as_str()),
        };
        let text = text.strip_suffix('\n').unwrap_or(text);
        if text.is_empty() {
            return (start, start);
        }
        let newlines = text.matches('\n').count();
        let last_len = text.rsplit('\n').next().map_or(0, |s| s.chars().count());
        let end = if newlines == 0 {
            (start.0, start.1 + last_len - 1)
        } else if last_len == 0 {
            (start.0 + newlines - 1, usize::MAX)
        } else {
            (start.0 + newlines, last_len - 1)
        };
        (start, end)
    }

    /// Where `'.` and `g;` go: the place Vim last reports as changed, which
    /// after a line break is put in or taken out is the start of the line
    /// after it.
    pub(super) fn listed_position(&self) -> (usize, usize) {
        let joins = self.mark_effect == MarkEffect::Charwise && self.old_text.contains('\n');
        if joins || self.new_text.starts_with('\n') {
            (self.start_line + 1, 0)
        } else {
            (self.start_line, self.start_col)
        }
    }
}

/// A group of changes that form a single undoable action
#[derive(Debug, Clone, Default)]
pub struct UndoEntry {
    /// The changes in this entry (in order they were made)
    pub changes: Vec<Change>,
    /// The line a put in this entry was made on.
    put_line: Option<usize>,
    /// The step stands even with no change in it.
    kept: bool,
    /// The first and last line the commands of this entry saved, changed or
    /// not.
    saved_lines: Option<(usize, usize)>,
    /// Where the cursor was when the first change was saved (Vim's
    /// `uh_cursor`), which both `u` and `CTRL-R` aim for.
    pub cursor_before: (usize, usize),
    /// What undoing or redoing this entry brings back.
    pub(super) positions: Option<SavedPositions>,
}

impl UndoEntry {
    pub fn new(cursor_line: usize, cursor_col: usize) -> Self {
        Self {
            changes: Vec::new(),
            cursor_before: (cursor_line, cursor_col),
            positions: None,
            put_line: None,
            kept: false,
            saved_lines: None,
        }
    }

    /// Add a change to this entry
    pub fn push(&mut self, change: Change) {
        self.changes.push(change);
    }

    /// Check if this entry has any changes
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// First and last buffer line this entry touches when undone (`undo`)
    /// or redone, for the `'[` and `']` marks Vim sets after u and Ctrl-r.
    /// A block that goes leaves them on the line that moves up into the gap,
    /// and lines an operator saved count even where nothing changed in them.
    pub fn touched_lines(&self, undo: bool) -> (usize, usize) {
        let mut span: Option<(usize, usize)> = None;
        let mut lines_added = 0;
        for index in 0..self.changes.len() {
            let index = if undo {
                self.changes.len() - 1 - index
            } else {
                index
            };
            let (start, removed, added) = replayed_block(&self.changes[index], undo);
            lines_added += added.saturating_sub(removed);
            let end = start + added.saturating_sub(1);
            span = Some(match span {
                Some((first, last)) => {
                    let last = if last >= start + removed {
                        last + added - removed
                    } else if last >= start {
                        start
                    } else {
                        last
                    };
                    (first.min(start), last.max(end))
                }
                None => (start, end),
            });
        }
        if let Some((top, bottom)) = self.saved_lines {
            span = Some(span.map_or((top, bottom), |(first, last)| {
                (first.min(top), last.max(bottom))
            }));
        }
        let cursor_line = self.cursor_before.0;
        let (first, mut last) = span.unwrap_or((cursor_line, cursor_line));
        if let Some(line) = self.put_line {
            last = last.max(line + 1 + lines_added);
        }
        (first, last)
    }
}

/// Manages the undo/redo history
#[derive(Debug, Clone)]
pub struct UndoStack {
    /// The steps that are done, as a tree
    steps: UndoTree<UndoEntry>,
    /// What `U` brings back
    pub(super) line_save: LineSave,
    /// Current entry being built (during editing)
    current_entry: Option<UndoEntry>,
    /// Nesting depth for compound groups that should not be split by nested edit commands.
    compound_group_depth: usize,
    /// Maximum number of undo entries to keep
    max_entries: usize,
    /// Time of last edit (for grouping rapid edits)
    last_edit_time: Option<Instant>,
    /// Interval for grouping edits (edits within this interval are merged)
    group_interval: Duration,
    /// The `'[` and `']` marks: start and last character of the most recent
    /// change or yank. Changes derive it from what they record; yanks,
    /// joins, insert mode and undo set it outright like Vim's operators.
    op_marks: Option<((usize, usize), (usize, usize))>,
    /// Whether the next recorded change starts a new span. Time-based
    /// grouping can merge consecutive commands into one undo entry, but
    /// the marks still belong to the last command alone.
    op_marks_fresh: bool,
    /// Undo is to return to where the next change begins.
    anchor_next_change: bool,
}

impl Default for UndoStack {
    fn default() -> Self {
        Self {
            steps: UndoTree::default(),
            line_save: LineSave::default(),
            current_entry: None,
            compound_group_depth: 0,
            max_entries: 1000,
            last_edit_time: None,
            group_interval: DEFAULT_GROUP_INTERVAL,
            op_marks: None,
            op_marks_fresh: true,
            anchor_next_change: false,
        }
    }
}

impl UndoStack {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start a new undo group (call before making changes)
    /// If the last edit was within the group_interval, the existing group is continued
    /// Returns true if a new group was started, false if continuing existing group
    pub fn begin_undo_group(&mut self, cursor_line: usize, cursor_col: usize) -> bool {
        if std::mem::take(&mut self.anchor_next_change) {
            self.anchor_first_change_at(cursor_line, cursor_col);
        }
        self.op_marks_fresh = true;
        self.line_save.release();
        if self.compound_group_depth > 0 && self.current_entry.is_some() {
            return false;
        }

        let now = Instant::now();

        // Check if we should continue the existing group (rapid edits)
        let should_continue = self.last_edit_time.map_or(false, |last_time| {
            now.duration_since(last_time) < self.group_interval
        });

        if should_continue && self.current_entry.is_some() {
            // Continue existing group - don't finalize
            return false;
        }

        // Finalize any existing group and start a new one
        self.end_undo_group();
        self.current_entry = Some(UndoEntry::new(cursor_line, cursor_col));
        true
    }

    /// End the current undo group (call after changes are done)
    /// Also resets the edit timing so the next edit starts a fresh group
    pub fn end_undo_group(&mut self) {
        self.line_save.release();
        if self.compound_group_depth == 0 {
            self.finish_undo_group();
        }
    }

    fn finish_undo_group(&mut self) {
        if let Some(entry) = self.current_entry.take() {
            if !entry.is_empty() || entry.kept {
                self.steps.add(entry, self.max_entries);
            }
        }
        // Reset timing so next edit starts a fresh group
        self.last_edit_time = None;
    }

    /// Close whatever group is open, compound groups included. Called on the
    /// saved stack of a buffer the editor has just left, since Vim ends a
    /// buffer's undo block when it is left.
    pub fn close_open_groups(&mut self) {
        self.compound_group_depth = 0;
        self.finish_undo_group();
    }

    /// Vim's `u_sync(TRUE)`: end the step being made, inside a compound group
    /// too, whose depth stays for what follows.
    pub(crate) fn sync_step(&mut self) {
        self.finish_undo_group();
    }

    /// Start a compound undo group that nested edit commands cannot split.
    pub fn begin_compound_group(&mut self, cursor_line: usize, cursor_col: usize) {
        if self.compound_group_depth == 0 {
            self.finish_undo_group();
            self.current_entry = Some(UndoEntry::new(cursor_line, cursor_col));
        }
        self.compound_group_depth += 1;
    }

    /// End a compound undo group, finalizing it when the outermost group closes.
    pub fn end_compound_group(&mut self) {
        self.anchor_next_change = false;
        self.compound_group_depth = self.compound_group_depth.saturating_sub(1);
        self.end_undo_group();
    }

    /// Leave a compound group without ending its undo step, so that edits
    /// still to be typed join it, as after a macro that ends in Insert mode.
    pub fn release_compound_group(&mut self) {
        self.compound_group_depth = self.compound_group_depth.saturating_sub(1);
    }

    /// Keep the step being made even if nothing changes in it.
    pub(super) fn keep_step(&mut self) {
        if let Some(entry) = &mut self.current_entry {
            entry.kept = true;
        }
    }

    /// The step being made saved the lines from `first` to `last`.
    pub(super) fn note_saved_lines(&mut self, first: usize, last: usize) {
        if let Some(entry) = &mut self.current_entry {
            let (top, bottom) = entry.saved_lines.unwrap_or((first, last));
            entry.saved_lines = Some((top.min(first), bottom.max(last)));
        }
        if first < last {
            self.line_save.hold();
        }
    }

    /// The step being made holds a put on `line`.
    pub(super) fn note_put(&mut self, line: usize) {
        if let Some(entry) = &mut self.current_entry {
            entry.put_line = Some(line);
        }
    }

    /// The step just made is a put on `line`.
    pub(super) fn note_put_on_last_step(&mut self, line: usize) {
        if let Some(entry) = self.current_entry.as_mut().or(self.steps.current_mut()) {
            entry.put_line = Some(line);
        }
    }

    /// Record a change in the current undo group
    pub fn record_change(&mut self, change: Change) {
        // Update last edit time for grouping
        self.last_edit_time = Some(Instant::now());

        let (start, end) = change.mark_span();
        self.op_marks = match self.op_marks {
            Some((s, e)) if !self.op_marks_fresh => Some((s.min(start), e.max(end))),
            _ => Some((start, end)),
        };
        self.op_marks_fresh = false;

        if let Some(ref mut entry) = self.current_entry {
            entry.push(change);
        } else {
            // No group started, create a single-change entry
            let mut entry = UndoEntry::new(0, 0);
            entry.push(change);
            self.steps.add(entry, self.max_entries);
        }
    }

    /// Whether the next change is the first of its undo step.
    pub(super) fn starts_step(&self) -> bool {
        self.current_entry
            .as_ref()
            .is_none_or(|entry| entry.is_empty())
    }

    /// Whether the entry the next change joins has no positions to bring back.
    pub(super) fn needs_positions(&self) -> bool {
        self.current_entry
            .as_ref()
            .is_none_or(|entry| entry.positions.is_none())
    }

    /// Store what the entry of the change just recorded has to bring back.
    pub(super) fn keep_positions(&mut self, positions: SavedPositions) {
        if let Some(entry) = self
            .current_entry
            .as_mut()
            .or_else(|| self.steps.current_mut())
        {
            entry.positions = Some(positions);
        }
    }

    /// After an undo, what the redo of that entry has to bring back.
    pub(super) fn exchange_redo_positions(&mut self, now: SavedPositions) {
        Self::exchange_positions(self.steps.next_mut(), now);
    }

    /// After a redo, what the undo of that entry has to bring back.
    pub(super) fn exchange_undo_positions(&mut self, now: SavedPositions) {
        Self::exchange_positions(self.steps.current_mut(), now);
    }

    fn exchange_positions(entry: Option<&mut UndoEntry>, now: SavedPositions) {
        if let Some(positions) = entry.and_then(|entry| entry.positions.as_mut()) {
            *positions = positions.exchanged_for(now);
        }
    }

    /// Put `'[` and `']` back after a change that Vim does not give them.
    pub(super) fn restore_op_marks(&mut self, marks: Option<((usize, usize), (usize, usize))>) {
        self.op_marks = marks;
        self.op_marks_fresh = true;
    }

    /// Move `'[` and `']` along with their text.
    pub(super) fn move_op_marks(&mut self, start: (usize, usize), end: (usize, usize)) {
        self.op_marks = Some((start, end));
    }

    /// Start and last character of the most recent change or yank (`'[`, `']`).
    pub fn op_marks(&self) -> Option<((usize, usize), (usize, usize))> {
        self.op_marks
    }

    /// Set the `'[` and `']` marks outright, for operations whose marks are
    /// not the text they record (yanks record nothing, J and insert mode
    /// end past their last edit, undo brackets whole lines).
    pub fn set_op_marks(&mut self, start: (usize, usize), end: (usize, usize)) {
        self.op_marks = Some((start, end));
        self.op_marks_fresh = true;
    }

    /// Anchor the step where the next change begins, as for the keys of a
    /// `:normal`, which move before they change anything.
    pub(crate) fn anchor_next_change(&mut self) {
        self.anchor_next_change = true;
    }

    /// Vim's undo returns to where the first change of a step was saved, even
    /// when `.` or a macro opened the step somewhere else.
    pub fn anchor_first_change_at(&mut self, line: usize, col: usize) {
        if let Some(entry) = self.current_entry.as_mut().filter(|entry| entry.is_empty()) {
            entry.cursor_before = (line, col);
        }
    }

    /// End the step being made, even inside a compound group, before going
    /// through the history.
    fn close_step(&mut self) {
        // Reset timing - going through history breaks the edit sequence
        self.last_edit_time = None;

        if let Some(entry) = self.current_entry.take() {
            if !entry.is_empty() || entry.kept {
                self.steps.add(entry, self.max_entries);
            }
        }
    }

    /// The step to undo next
    pub fn step_back(&mut self) -> Option<UndoEntry> {
        self.close_step();
        self.steps.step_back().cloned()
    }

    /// The step to redo next
    pub fn step_forward(&mut self) -> Option<UndoEntry> {
        self.last_edit_time = None;
        self.steps.step_forward().cloned()
    }

    /// The way `g-` or `g+` with `count` has to go.
    pub(super) fn route_through_time(&mut self, newer: bool, count: usize) -> Option<Route> {
        self.close_step();
        self.steps.route(newer, count)
    }

    /// Change to the branch of step `target`, and say how many steps forward
    /// reach it.
    pub(super) fn turn_to_branch(&mut self, target: u64) -> usize {
        self.steps.turn_to(target)
    }

    /// Check if undo is available
    pub fn can_undo(&self) -> bool {
        self.steps.undo_len() > 0 || self.current_entry.as_ref().is_some_and(|e| !e.is_empty())
    }

    /// Check if redo is available
    pub fn can_redo(&self) -> bool {
        self.steps.redo_len() > 0
    }

    /// Get the number of undo entries
    pub fn undo_count(&self) -> usize {
        self.steps.undo_len()
            + if self.current_entry.as_ref().map_or(false, |e| !e.is_empty()) {
                1
            } else {
                0
            }
    }

    /// Get the number of redo entries
    pub fn redo_count(&self) -> usize {
        self.steps.redo_len()
    }

    /// Clear all history
    pub fn clear(&mut self) {
        self.steps = UndoTree::default();
        self.line_save = LineSave::default();
        self.current_entry = None;
        self.compound_group_depth = 0;
        self.last_edit_time = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_span_brackets_the_new_text() {
        // Charwise insert: last inserted character.
        assert_eq!(
            Change::insert(1, 0, "xy".into()).mark_span(),
            ((1, 0), (1, 1))
        );
        // Pure delete: both marks at the start.
        assert_eq!(
            Change::delete(0, 4, "two".into()).mark_span(),
            ((0, 4), (0, 4))
        );
        // Linewise put before: the trailing newline is not a character.
        assert_eq!(
            Change::insert(2, 0, "one two\n".into()).mark_span(),
            ((2, 0), (2, 6))
        );
        // Linewise put after: recorded at the end of the previous line.
        assert_eq!(
            Change::insert(1, 10, "\none two".into()).mark_span(),
            ((2, 0), (2, 6))
        );
        // Multi-line charwise text ends on its last line.
        assert_eq!(
            Change::insert(0, 3, "ab\ncd".into()).mark_span(),
            ((0, 3), (1, 1))
        );
        // Text ending in a blank line ends past the previous line.
        assert_eq!(
            Change::insert(0, 0, "ab\n\n".into()).mark_span(),
            ((0, 0), (0, usize::MAX))
        );
    }

    #[test]
    fn touched_lines_cover_restored_and_replayed_text() {
        let mut entry = UndoEntry::new(0, 0);
        entry.push(Change::delete(1, 0, "three four\n".into()));
        assert_eq!(entry.touched_lines(true), (1, 1));
        entry.push(Change::insert(3, 0, "a\nb\n".into()));
        assert_eq!(entry.touched_lines(false), (1, 4));
        let mut opened = UndoEntry::new(0, 0);
        opened.push(Change::insert(1, 4, "\nlow".into()).with_mark_effect(MarkEffect::Appended));
        assert_eq!(opened.touched_lines(true), (2, 2));
        assert_eq!(opened.touched_lines(false), (2, 2));
        assert_eq!(UndoEntry::new(0, 0).touched_lines(true), (0, 0));
        assert_eq!(UndoEntry::new(3, 2).touched_lines(true), (3, 3));
    }
    use super::{Change, UndoStack};

    #[test]
    fn compound_group_keeps_nested_edits_in_one_undo_entry() {
        let mut stack = UndoStack::new();

        stack.begin_compound_group(0, 0);
        stack.begin_undo_group(0, 0);
        stack.record_change(Change::insert(0, 0, "a".to_string()));
        stack.end_undo_group();

        stack.begin_undo_group(0, 1);
        stack.record_change(Change::insert(0, 1, "b".to_string()));
        stack.end_undo_group();

        assert_eq!(stack.undo_count(), 1);
        stack.end_compound_group();

        let entry = stack.step_back().expect("compound undo entry");
        assert_eq!(entry.changes.len(), 2);
        assert_eq!(entry.cursor_before, (0, 0));
    }
}
