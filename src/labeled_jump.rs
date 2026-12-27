//! Incremental labeled jump: type any text, then press the letter drawn over
//! the match to move there.

use crate::grapheme;
use std::collections::{HashMap, HashSet};

use ropey::RopeSlice;
use unicode_width::UnicodeWidthChar;

use crate::editor::{Editor, Pane, SplitLayout};

pub const LABEL_ALPHABET: &str = "asdfghjklqwertyuiopzxcvbnm";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabeledJumpTarget {
    pub label: Option<char>,
    pub line: usize,
    pub col: usize,
    /// Characters the match covers, starting at `col`.
    pub len: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LabeledJumpState {
    pub query: String,
    /// Visible matches, ordered by position.
    pub targets: Vec<LabeledJumpTarget>,
    /// The last non-empty set of matches, so a match keeps its letter while
    /// the query changes, also across a typo that matches nothing.
    assigned: Vec<LabeledJumpTarget>,
}

impl LabeledJumpState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn target_for_label(&self, label: char) -> Option<&LabeledJumpTarget> {
        self.targets
            .iter()
            .find(|target| target.label == Some(label))
    }
}

/// The part of a buffer line shown on one screen row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VisibleRow {
    line: usize,
    start_col: usize,
    visible_len: usize,
    /// The line from `start_col`, running past the row far enough to hold a
    /// match that starts in its last column and the character after it.
    chars: Vec<char>,
}

impl VisibleRow {
    fn new(
        text: RopeSlice<'_>,
        line: usize,
        start_col: usize,
        visible_len: usize,
        query_len: usize,
    ) -> Self {
        let chars = text
            .chars_at(start_col.min(text.len_chars()))
            .take(visible_len + query_len)
            .take_while(|&ch| ch != '\n')
            .collect();
        Self {
            line,
            start_col,
            visible_len,
            chars,
        }
    }
}

/// Matches of `query` that start on screen, with their labels.
///
/// A letter that follows any visible occurrence of the query is never a
/// label, so a typed character is either a label or more query.
pub(crate) fn find_targets(
    rows: &[VisibleRow],
    query: &str,
    cursor: (usize, usize),
    previous: &[LabeledJumpTarget],
) -> Vec<LabeledJumpTarget> {
    let needle: Vec<char> = query.chars().collect();
    let len = needle.len();
    if len == 0 {
        return Vec::new();
    }

    let mut targets = Vec::new();
    let mut unlabelable = HashSet::new();
    let mut continuations = HashSet::new();
    let mut taken_until = (0, 0);

    for row in rows {
        for idx in 0..row.visible_len.min(row.chars.len()) {
            if row.chars.get(idx..idx + len) != Some(needle.as_slice()) {
                continue;
            }
            if let Some(&next) = row.chars.get(idx + len) {
                continuations.insert(next);
            }
            let col = row.start_col + idx;
            if (row.line, col) < taken_until {
                continue;
            }
            taken_until = (row.line, col + len);
            let first = row.chars[idx];
            let inside_character = !grapheme::is_start(row.chars.as_slice(), idx);
            if inside_character || (first != '\t' && UnicodeWidthChar::width(first) == Some(0)) {
                unlabelable.insert((row.line, col));
            }
            targets.push(LabeledJumpTarget {
                label: None,
                line: row.line,
                col,
                len,
            });
        }
    }

    unlabelable.insert(cursor);
    assign_labels(&mut targets, cursor, previous, &continuations, &unlabelable);
    targets
}

fn assign_labels(
    targets: &mut [LabeledJumpTarget],
    cursor: (usize, usize),
    previous: &[LabeledJumpTarget],
    continuations: &HashSet<char>,
    unlabelable: &HashSet<(usize, usize)>,
) {
    let previous: HashMap<(usize, usize), char> = previous
        .iter()
        .filter_map(|target| Some(((target.line, target.col), target.label?)))
        .collect();
    let mut used = HashSet::new();
    let mut unassigned = Vec::new();

    for (idx, target) in targets.iter_mut().enumerate() {
        let position = (target.line, target.col);
        if unlabelable.contains(&position) {
            continue;
        }
        match previous.get(&position) {
            Some(&label) if !continuations.contains(&label) => {
                target.label = Some(label);
                used.insert(label);
            }
            _ => unassigned.push(idx),
        }
    }

    unassigned.sort_by_key(|&idx| {
        let target = &targets[idx];
        (
            target.line.abs_diff(cursor.0),
            target.col.abs_diff(cursor.1),
            target.line,
            target.col,
        )
    });

    let labels = LABEL_ALPHABET
        .chars()
        .chain(LABEL_ALPHABET.chars().map(|ch| ch.to_ascii_uppercase()))
        .filter(|label| !continuations.contains(label) && !used.contains(label));
    for (idx, label) in unassigned.into_iter().zip(labels) {
        targets[idx].label = Some(label);
    }
}

impl Editor {
    /// Start a labeled jump over the text visible in the active window.
    /// Does nothing but report it while a macro is recorded or played back.
    pub fn start_labeled_jump(&mut self) {
        if self.macros.is_recording() || self.replay.playing() {
            self.set_status("Jump is off while recording or replaying");
            self.fail_command();
            return;
        }
        self.hover = None;
        self.show_diagnostic_float = false;
        self.labeled_jump = Some(LabeledJumpState::new());
        self.render_damage.mark_full();
        self.set_labeled_jump_status();
    }

    /// Leave the labeled jump without moving.
    pub fn cancel_labeled_jump(&mut self) {
        self.labeled_jump = None;
        self.render_damage.mark_full();
        self.set_status("Jump cancelled");
    }

    /// Add one character to the labeled jump query and refresh the matches.
    pub fn push_labeled_jump_query_char(&mut self, ch: char) {
        let Some(state) = self.labeled_jump.as_mut() else {
            return;
        };
        state.query.push(ch);
        self.refresh_labeled_jump();
    }

    /// Remove one character from the labeled jump query, leaving the jump when
    /// there is none to remove.
    pub fn pop_labeled_jump_query_char(&mut self) {
        let Some(state) = self.labeled_jump.as_mut() else {
            return;
        };
        if state.query.pop().is_none() {
            self.cancel_labeled_jump();
            return;
        }
        self.refresh_labeled_jump();
    }

    /// Jump to the match wearing `label`. Returns false when there is none.
    pub fn select_labeled_jump_label(&mut self, label: char) -> bool {
        let Some(target) = self
            .labeled_jump
            .as_ref()
            .and_then(|state| state.target_for_label(label).cloned())
        else {
            return false;
        };

        self.record_jump();
        self.cursor.line = target.line;
        self.cursor.col = target.col;
        self.desired_col = None;
        self.clamp_cursor();
        self.scroll_to_cursor();
        self.labeled_jump = None;
        self.clear_search_highlights();
        self.render_damage.mark_full();
        self.set_status("Jumped");
        true
    }

    /// The matches on one line, or None when no labeled jump is active.
    pub fn labeled_jump_targets_for_line(&self, line: usize) -> Option<&[LabeledJumpTarget]> {
        let targets = &self.labeled_jump.as_ref()?.targets;
        let start = targets.partition_point(|target| target.line < line);
        let end = targets.partition_point(|target| target.line <= line);
        Some(&targets[start..end])
    }

    /// Recompute the matches for the current query and view.
    pub(crate) fn refresh_labeled_jump(&mut self) {
        let Some(state) = self.labeled_jump.as_ref() else {
            return;
        };
        let rows = self.labeled_jump_rows(state.query.chars().count());
        let targets = find_targets(
            &rows,
            &state.query,
            (self.cursor.line, self.cursor.col),
            &state.assigned,
        );

        if let Some(state) = self.labeled_jump.as_mut() {
            if state.query.is_empty() {
                state.assigned.clear();
            } else if !targets.is_empty() {
                state.assigned = targets.clone();
            }
            state.targets = targets;
        }
        self.render_damage.mark_full();
        self.set_labeled_jump_status();
    }

    /// The screen rows of the active window, laid out as the renderer does.
    fn labeled_jump_rows(&self, query_len: usize) -> Vec<VisibleRow> {
        let mut visible = Vec::new();
        let Some(pane) = self.panes().get(self.active_pane_idx()) else {
            return visible;
        };

        let buffer = self.buffer();
        let rows = match pane.rect.height {
            0 => self.text_rows(),
            height => usize::from(height),
        };
        let pane_width = match pane.rect.width {
            0 => usize::from(self.term_width),
            width => usize::from(width),
        };
        let text_width = pane_width.saturating_sub(self.gutter_width(pane.buffer_idx));
        let tab_width = self.tab_width_for_buffer(pane.buffer_idx);
        let covered = self.separator_covers_text(pane);
        let line_count = buffer.addressable_line_count();
        let wrap = self.settings.editor.wrap;
        let wrap_width = self.settings.editor.wrap_width.resolve(text_width);
        let folds = self.pane_closed_folds(pane);
        let mut line_idx = folds.start(self.viewport_offset);

        while visible.len() < rows && line_idx < line_count {
            let Some(line) = buffer.line(line_idx) else {
                break;
            };
            if let Some((_, last)) = folds.containing(line_idx) {
                visible.push(VisibleRow::new(line, line_idx, 0, 0, 0));
                line_idx = last + 1;
                continue;
            }
            if wrap {
                let segments = crate::terminal::calculate_wrap_segments(
                    &line.to_string(),
                    wrap_width,
                    true,
                    tab_width,
                );
                let skip = if line_idx == self.viewport_offset {
                    self.h_offset.min(segments.len().saturating_sub(1))
                } else {
                    0
                };
                let room = rows - visible.len();
                for segment in segments.iter().skip(skip).take(room) {
                    let len = segment.text.trim_end_matches('\n').chars().count()
                        - segment.virtual_prefix_chars;
                    let end = segment.start_col + len;
                    let from = if segment.virtual_prefix_chars == 0 && covered {
                        buffer.char_end(line_idx, segment.start_col)
                    } else {
                        segment.start_col
                    };
                    visible.push(VisibleRow::new(
                        line,
                        line_idx,
                        from,
                        end.saturating_sub(from),
                        query_len,
                    ));
                }
            } else {
                let view =
                    crate::screen_column::line_view(line, self.h_offset, text_width, tab_width);
                // A character cut by either edge cannot show a label.
                let mut end = view.start + view.text.chars().count();
                if view.clipped {
                    end = buffer.col_backward(line_idx, end, 1);
                }
                let from = if view.hidden > 0 || covered {
                    buffer.char_end(line_idx, view.start)
                } else {
                    view.start
                };
                visible.push(VisibleRow::new(
                    line,
                    line_idx,
                    from,
                    end.saturating_sub(from),
                    query_len,
                ));
            }
            line_idx += 1;
        }

        visible
    }

    /// A vertical split draws its separator over the first cell of the pane on
    /// its right, which is text when that pane has no gutter.
    fn separator_covers_text(&self, pane: &Pane) -> bool {
        self.split_layout() == SplitLayout::Vertical
            && self.gutter_width(pane.buffer_idx) == 0
            && self
                .panes()
                .first()
                .is_some_and(|first| pane.rect.x > first.rect.x)
    }

    fn set_labeled_jump_status(&mut self) {
        let Some(state) = self.labeled_jump.as_ref() else {
            return;
        };

        let status = if state.query.is_empty() {
            "Jump: type to search, Esc cancels".to_string()
        } else if state.targets.is_empty() {
            format!("Jump: no matches for `{}`, Backspace to edit", state.query)
        } else {
            format!(
                "Jump: `{}` {} match(es), press a label or keep typing",
                state.query,
                state.targets.len()
            )
        };
        self.set_status(status);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(lines: &[&str], query: &str) -> Vec<VisibleRow> {
        lines
            .iter()
            .enumerate()
            .map(|(idx, line)| {
                let rope = ropey::Rope::from_str(line);
                VisibleRow::new(
                    rope.slice(..),
                    idx,
                    0,
                    line.chars().count(),
                    query.chars().count(),
                )
            })
            .collect()
    }

    fn find(lines: &[&str], query: &str, cursor: (usize, usize)) -> Vec<LabeledJumpTarget> {
        find_targets(&rows(lines, query), query, cursor, &[])
    }

    fn labels(targets: &[LabeledJumpTarget]) -> Vec<(usize, usize, Option<char>)> {
        targets
            .iter()
            .map(|target| (target.line, target.col, target.label))
            .collect()
    }

    const NOWHERE: (usize, usize) = (usize::MAX, usize::MAX);

    #[test]
    fn empty_query_has_no_targets() {
        assert!(find(&["alpha beta"], "", (0, 0)).is_empty());
    }

    #[test]
    fn one_character_is_enough_to_label_matches() {
        let targets = find(&["x.x"], "x", NOWHERE);

        assert_eq!(targets.len(), 2);
        assert!(targets.iter().all(|target| target.label.is_some()));
    }

    #[test]
    fn matching_is_case_sensitive_and_accepts_spaces_and_wide_text() {
        assert_eq!(find(&["Foo foo"], "Foo", NOWHERE).len(), 1);
        assert_eq!(find(&["a b a b"], "a b", NOWHERE).len(), 2);
        assert_eq!(
            labels(&find(&["中文 中文"], "文", (0, 0))),
            vec![(0, 1, Some('a')), (0, 4, Some('s'))]
        );
    }

    #[test]
    fn matches_nearest_the_cursor_are_labeled_first() {
        let targets = find(&["ab  ab", "ab ab   ab", "ab"], "ab", (1, 4));

        assert_eq!(
            labels(&targets),
            vec![
                (0, 0, Some('g')),
                (0, 4, Some('f')),
                (1, 0, Some('s')),
                (1, 3, Some('a')),
                (1, 8, Some('d')),
                (2, 0, Some('h')),
            ]
        );
    }

    #[test]
    fn equal_distances_are_broken_by_position() {
        assert_eq!(
            labels(&find(&["x", "--", "x"], "x", (1, 0))),
            vec![(0, 0, Some('a')), (2, 0, Some('s'))]
        );
    }

    #[test]
    fn a_letter_that_continues_a_match_is_not_a_label() {
        let targets = find(&["xa xs xd x."], "x", NOWHERE);
        let used: Vec<char> = targets.iter().filter_map(|target| target.label).collect();

        assert!(!used.contains(&'a') && !used.contains(&'s') && !used.contains(&'d'));
        assert_eq!(used.len(), 4);
    }

    #[test]
    fn excluding_a_lowercase_letter_keeps_its_uppercase_label() {
        let line = format!("qa {}", "q ".repeat(LABEL_ALPHABET.len()));
        let targets = find(&[&line], "q", NOWHERE);
        let used: Vec<char> = targets.iter().filter_map(|target| target.label).collect();

        assert!(!used.contains(&'a'));
        assert!(used.contains(&'A'));
    }

    #[test]
    fn overlapping_occurrences_exclude_letters_without_becoming_targets() {
        let targets = find(&["aaab aa aa aa"], "aa", NOWHERE);
        let used: Vec<char> = targets.iter().filter_map(|target| target.label).collect();

        assert_eq!(
            targets.iter().map(|target| target.col).collect::<Vec<_>>(),
            vec![0, 5, 8, 11]
        );
        assert!(!used.contains(&'a'), "{used:?}");
        assert!(!used.contains(&'b'), "{used:?}");
    }

    #[test]
    fn the_match_at_the_cursor_gets_no_label() {
        assert_eq!(
            labels(&find(&["ab ab"], "ab", (0, 0))),
            vec![(0, 0, None), (0, 3, Some('a'))]
        );
    }

    #[test]
    fn a_match_that_starts_with_a_zero_width_character_gets_no_label() {
        assert_eq!(
            labels(&find(&["e\u{301}"], "\u{301}", NOWHERE)),
            vec![(0, 1, None)]
        );
    }

    #[test]
    fn uppercase_labels_follow_when_lowercase_run_out_and_the_rest_stay_bare() {
        let line = ".".repeat(LABEL_ALPHABET.len() * 2 + 3);
        let targets = find(&[&line], ".", NOWHERE);

        let mut used: Vec<char> = targets.iter().filter_map(|target| target.label).collect();
        assert_eq!(used.len(), LABEL_ALPHABET.len() * 2);
        assert_eq!(targets.len() - used.len(), 3);
        used.sort_unstable();
        used.dedup();
        assert_eq!(used.len(), LABEL_ALPHABET.len() * 2);
    }

    #[test]
    fn lowercase_labels_are_used_before_uppercase() {
        let line = ".".repeat(LABEL_ALPHABET.len() + 1);
        let targets = find(&[&line], ".", (0, 100));

        assert_eq!(targets[0].label, Some('A'));
        assert!(
            targets[1..]
                .iter()
                .all(|target| target.label.is_some_and(|label| label.is_ascii_lowercase()))
        );
    }

    #[test]
    fn a_surviving_match_keeps_its_letter() {
        let lines = ["fa fo fo"];
        let first = find(&lines, "f", NOWHERE);
        let narrowed = find_targets(&rows(&lines, "fo"), "fo", (0, 8), &first);

        assert_eq!(narrowed.len(), 2);
        assert_eq!(narrowed[0].label, first[1].label);
        assert_eq!(narrowed[1].label, first[2].label);
    }

    #[test]
    fn a_surviving_match_gets_a_new_letter_when_its_own_continues_the_query() {
        let previous = [LabeledJumpTarget {
            label: Some('a'),
            line: 0,
            col: 0,
            len: 1,
        }];
        let lines = ["xya"];
        let targets = find_targets(&rows(&lines, "xy"), "xy", NOWHERE, &previous);

        assert_eq!(targets[0].label, Some('s'));
    }

    #[test]
    fn matches_start_inside_the_row_but_may_end_past_it() {
        let rope = ropey::Rope::from_str("abcdef");
        let row = VisibleRow::new(rope.slice(..), 0, 1, 2, 3);
        let targets = find_targets(&[row], "cde", NOWHERE, &[]);
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].col, 2);

        let row = VisibleRow::new(rope.slice(..), 0, 1, 2, 1);
        assert!(find_targets(&[row], "d", NOWHERE, &[]).is_empty());
    }
}
