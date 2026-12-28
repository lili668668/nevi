//! `gq` and `gw` (:h gq, :h gw): reflow lines with Neovim's internal formatter,
//! to the width of the window less one and at most 79 columns.

mod comments;
mod lines;

use super::text_object::is_blank;
use super::{Change, Editor, MarkEffect};
use crate::input::Motion;
use crate::input::motion::last_addressable_line;
pub(super) use comments::Comments;
use lines::{Layout, reflow};

pub(crate) use lines::Reflow;

/// What a format command covers and where it was given.
pub(super) struct Format {
    pub(super) first: usize,
    pub(super) last: usize,
    /// The column of `first` that `'[` goes to. Unlike marks it does not move
    /// along its line with the text.
    pub(super) start_col: usize,
    /// The cursor of the command, which undo and `gw` go back to.
    pub(super) cursor: (usize, usize),
    /// An exclusive motion ended in column 0 of the line after `last`.
    pub(super) end_adjusted: bool,
    /// `gw`
    pub(super) keep_cursor: bool,
}

impl Editor {
    pub(super) fn format_motion(&mut self, motion: Motion, count: usize, keep_cursor: bool) {
        let cursor = (self.cursor.line, self.cursor.col);
        let Some(region) = self.motion_region(motion, count) else {
            return;
        };
        self.dot_repeat.mark_operator();
        self.format(Format {
            first: region.start.line,
            last: region.end.line,
            start_col: region.start.col,
            cursor,
            end_adjusted: region.end_adjusted,
            keep_cursor,
        });
    }

    /// `gqq` and `gww` over `count` lines, given in column `given_col`.
    pub(super) fn format_counted_lines(
        &mut self,
        count: usize,
        given_col: usize,
        keep_cursor: bool,
    ) {
        let first = self.cursor.line;
        self.format(Format {
            first,
            last: first.saturating_add(count.saturating_sub(1)),
            start_col: self.cursor.col,
            cursor: (first, given_col),
            end_adjusted: false,
            keep_cursor,
        });
    }

    /// `{Visual}gq` and `{Visual}gw`, which format whole lines. As in Vim, `.`
    /// gives the command from where its selection starts.
    pub(crate) fn format_selection(&mut self, keep_cursor: bool) {
        self.dot_repeat.mark_operator();
        let (first, _, last, _) = self.get_visual_range();
        let start_col = self.selection_start_col();
        let cursor = if self.dot_repeat.is_replaying() {
            (self.visual.anchor_line, self.visual.anchor_col)
        } else {
            (self.cursor.line, self.cursor.col)
        };
        self.exit_visual_mode();
        self.format(Format {
            first,
            last,
            start_col,
            cursor,
            end_adjusted: false,
            keep_cursor,
        });
    }

    /// Reflow the lines of `command` and leave the cursor on the first
    /// non-blank of the last of them, or for `gw` on the text it was on.
    pub(super) fn format(&mut self, command: Format) {
        let Format {
            first,
            last,
            start_col,
            cursor,
            end_adjusted,
            keep_cursor,
        } = command;
        if self.reject_read_only_edit() {
            return;
        }
        let last = last.min(last_addressable_line(self.buffer()));
        (self.cursor.line, self.cursor.col) = cursor;
        let reflow = self.reflow_of(first, last);
        let moved = reflow.map(cursor.0, cursor.1);
        let formatted_last = first + reflow.new_len().saturating_sub(1);
        if reflow.changed_at.is_some() {
            self.put_reflow(&reflow);
        } else {
            self.save_line_range_for_line_undo(first, last);
            self.keep_undo_step_over(first, last);
        }

        let below = usize::from(end_adjusted);
        let line = (formatted_last + below).min(last_addressable_line(self.buffer()));
        let end = (line, self.non_blank_or_last(line));
        self.undo_stack.set_op_marks((first, start_col), end);
        (self.cursor.line, self.cursor.col) = if keep_cursor { moved } else { end };
        self.clamp_cursor();
        self.expire_curswant();
        self.scroll_to_cursor();
    }

    /// The width `gq` breaks lines at: `:h 'textwidth'` zero.
    fn format_width(&self) -> usize {
        let pane = self
            .panes
            .get(self.active_pane)
            .map(|pane| pane.rect.width)
            .filter(|width| *width > 0)
            .unwrap_or(self.term_width);
        usize::from(pane).saturating_sub(1).min(79)
    }

    /// Lines `first` to `last` formatted, the buffer left as it is.
    fn reflow_of(&self, first: usize, last: usize) -> Reflow {
        let lines: Vec<Vec<char>> = (first..=last)
            .map(|line| self.raw_line(line).chars().collect())
            .collect();
        let layout = Layout {
            width: self.format_width(),
            tab_width: self.get_effective_tab_width(),
            auto_indent: self.settings.editor.auto_indent,
        };
        let comments = self.comments_of_buffer();
        let above = |distance| first.checked_sub(distance).map(|line| self.raw_line(line));
        reflow(&lines, first, &comments, layout, &above)
    }

    /// The 'comments' of the current buffer, which `gq` and joins go by.
    pub(super) fn comments_of_buffer(&self) -> Comments {
        Comments::for_file(self.syntax.language_name(), self.buffer().path.as_deref())
    }

    /// Replace the lines `reflow` was made from, as one change.
    fn put_reflow(&mut self, reflow: &Reflow) {
        let first = reflow.first;
        let old: String = (first..first + reflow.old_len())
            .filter_map(|line| self.buffer().line(line))
            .flat_map(|line| line.chunks())
            .collect();
        let new: String = reflow
            .lines
            .iter()
            .flat_map(|line| [line.as_str(), "\n"])
            .collect();

        self.begin_change();
        let starts_step = self.undo_stack.starts_step();
        let muted = std::mem::replace(&mut self.change_list.muted, true);
        let change =
            Change::new(first, 0, old.clone(), new.clone()).with_mark_effect(MarkEffect::Reflowed);
        let positions = self
            .undo_stack
            .needs_positions()
            .then(|| self.positions_to_save());
        self.record_change(change);
        if let Some(positions) = positions {
            self.undo_stack.keep_positions(positions);
        }
        self.change_list.muted = muted;
        self.buffers[self.current_buffer_idx].apply_change(first, 0, &old, &new);
        self.follow_reflow(reflow);
        if reflow.breaks_lines() {
            self.forget_line_undo();
        }
        if let Some((line, col)) = reflow.changed_at {
            if starts_step {
                self.change_list.begin_step();
            }
            let line = (first + line).min(last_addressable_line(self.buffer()));
            self.list_change(line, col);
        }
        self.undo_stack.end_undo_group();
        self.mark_buffer_modified(self.current_buffer_idx);
    }
}
