//! Scrolling a window sideways with 'wrap' off. `h_offset` is then the first
//! screen column shown (Vim's `leftcol`).

use ropey::RopeSlice;

use super::{Buffer, Editor, last_addressable_line};
use crate::screen_column;

/// The text of `line` without its line break.
fn line_slice(buffer: &Buffer, line: usize) -> Option<RopeSlice<'_>> {
    buffer
        .line(line)
        .map(|text| text.slice(..buffer.line_len(line)))
}

/// The first column shown, moved as little as possible from `left` to have the
/// cells `start..end` within `width`.
fn left_showing(left: usize, (start, end): (usize, usize), width: usize) -> usize {
    left.max(end.saturating_sub(width)).min(start)
}

/// The character covering `column`, or the last one.
fn col_covering(buffer: &Buffer, line: usize, column: usize, tab_width: usize) -> usize {
    line_slice(buffer, line).map_or(0, |text| {
        let view = screen_column::line_view(text, column, 1, tab_width);
        buffer.char_start(line, view.start.min(buffer.last_char_col(line)))
    })
}

/// Vim's `set_leftcol`: the column the cursor moves to when the window shows
/// `width` columns from `left`. A character that does not fit is stepped over.
/// `into_char` is the cell of its character the cursor is on.
fn col_within(
    buffer: &Buffer,
    line: usize,
    col: usize,
    into_char: usize,
    (left, width): (usize, usize),
    tab_width: usize,
) -> usize {
    let Some(text) = line_slice(buffer, line) else {
        return col;
    };
    let cells = |col| screen_column::cells_in_line(text, col, tab_width);
    let last = left + width - 1;
    let column = cells(col).0 + into_char;
    let mut col = if column > last {
        col_covering(buffer, line, last, tab_width)
    } else if column < left {
        col_covering(buffer, line, left, tab_width)
    } else {
        col
    };
    let (start, end) = cells(col);
    if end - 1 > last {
        col = col_covering(buffer, line, start.saturating_sub(1), tab_width);
    } else if start < left && end < screen_column::column_of(text, text.len_chars(), tab_width) {
        col = col_covering(buffer, line, end, tab_width);
    }
    col
}

impl Editor {
    /// The screen columns of the character under the cursor.
    pub(crate) fn cursor_cells(&self) -> (usize, usize) {
        let tab_width = self.get_effective_tab_width();
        line_slice(self.buffer(), self.cursor.line).map_or((0, 1), |text| {
            screen_column::cells_in_line(text, self.cursor.col, tab_width)
        })
    }

    /// Scroll sideways for a cursor that moved past the end of its line, which
    /// `a` and `A` do before anything is typed.
    pub(super) fn show_cursor_column(&mut self) {
        if !self.settings.editor.wrap {
            self.follow_cursor_sideways();
            self.sync_active_pane_view();
        }
    }

    /// Scroll as little as needed to show the cursor's character.
    pub(super) fn follow_cursor_sideways(&mut self) {
        let width = self.text_area_width();
        if width > 0 && !self.cursor_is_folded() {
            self.h_offset = left_showing(self.h_offset, self.cursor_cells(), width);
        }
    }

    /// As [`Self::follow_cursor_sideways`] after a page motion, which leaves a
    /// cursor that was left of the view at its right edge.
    pub(super) fn follow_cursor_sideways_after_page(&mut self) {
        let width = self.text_area_width();
        if width == 0 || self.cursor_is_folded() {
            return;
        }
        let cells = self.cursor_cells();
        self.h_offset = if cells.0 < self.h_offset {
            cells.1.saturating_sub(width).min(cells.0)
        } else {
            left_showing(self.h_offset, cells, width)
        };
    }

    /// The column that has the cursor's character at the right edge.
    pub(super) fn h_offset_ending_at_cursor(&self) -> usize {
        let width = self.text_area_width().max(1);
        self.cursor_cells().1.saturating_sub(width)
    }

    /// `zh` / `zl`: scroll the view `delta` columns (negative = left) with
    /// 'wrap' off. Like Vim's `set_leftcol`, the cursor is pulled into view,
    /// and when its line ends before the new offset the view stops at that last
    /// character instead.
    pub fn scroll_columns(&mut self, delta: isize) {
        if self.settings.editor.wrap {
            return;
        }
        let width = self.text_area_width().max(1);
        self.h_offset = self.h_offset.saturating_add_signed(delta);
        let col = col_within(
            &self.buffers[self.current_buffer_idx],
            self.cursor.line,
            self.cursor.col,
            self.cursor_cell_in_char(),
            (self.h_offset, width),
            self.get_effective_tab_width(),
        );
        if col != self.cursor.col && !self.cursor_is_folded() {
            self.cursor.col = col;
            self.expire_curswant();
        }
        // Pulls h_offset back to the cursor when the line was too short,
        // and syncs the pane mirror.
        self.scroll_to_cursor();
    }

    /// `zH` / `zL`: scroll half a text width per count, left when negative.
    pub fn scroll_half_screen_columns(&mut self, count: isize) {
        let half = (self.text_area_width() / 2).max(1) as isize;
        self.scroll_columns(count.saturating_mul(half));
    }

    /// `zs`: scroll so the cursor column is the left edge of the screen.
    pub fn scroll_cursor_to_screen_start(&mut self) {
        if self.settings.editor.wrap || self.cursor_is_folded() {
            return;
        }
        self.h_offset = self.cursor_cells().0;
        self.scroll_to_cursor();
    }

    /// `ze`: scroll so the cursor column is the right edge of the screen.
    pub fn scroll_cursor_to_screen_end(&mut self) {
        if self.settings.editor.wrap || self.cursor_is_folded() {
            return;
        }
        self.h_offset = self.h_offset_ending_at_cursor();
        self.scroll_to_cursor();
    }

    /// Scroll one pane's view horizontally by `delta` columns (horizontal
    /// wheel). No-op with wrap on. The cursor is dragged along only when it
    /// would leave the visible columns; the view clamps to the longest
    /// visible line so it cannot scroll into permanently blank space.
    pub fn scroll_pane_columns(&mut self, pane_idx: usize, delta: isize) {
        if pane_idx >= self.panes.len() || self.settings.editor.wrap {
            return;
        }
        let width = self.pane_text_area_width(pane_idx).max(1);
        let tab_width = self.get_effective_tab_width();
        let buffer_idx = self.panes[pane_idx].buffer_idx;
        let rows = (self.panes[pane_idx].rect.height as usize).max(1);
        let top = self.panes[pane_idx].viewport_offset;
        let folds = self.pane_closed_folds(&self.panes[pane_idx]);
        let buffer = &self.buffers[buffer_idx];
        let count = last_addressable_line(buffer) + 1;
        // Bounded scan: visible rows only, per the hot-path rules.
        let longest_visible = folds
            .shown_runs(top, rows, count)
            .into_iter()
            .flatten()
            .filter_map(|line| line_slice(buffer, line))
            .map(|text| screen_column::column_of(text, text.len_chars(), tab_width))
            .max()
            .unwrap_or(0);
        let offset = self.panes[pane_idx]
            .h_offset
            .saturating_add_signed(delta)
            .min(longest_visible.saturating_sub(1));

        if pane_idx == self.active_pane {
            self.h_offset = offset;
            let col = col_within(
                &self.buffers[buffer_idx],
                self.cursor.line,
                self.cursor.col,
                self.cursor_cell_in_char(),
                (offset, width),
                tab_width,
            );
            if col != self.cursor.col && folds.containing(self.cursor.line).is_none() {
                self.cursor.col = col;
                self.expire_curswant();
            }
            // finish_page_scroll would re-derive h_offset from the cursor,
            // undoing the scroll; sync the pane mirror directly instead.
            self.panes[pane_idx].h_offset = self.h_offset;
            self.panes[pane_idx].cursor = self.cursor;
        } else {
            let cursor = self.panes[pane_idx].cursor;
            let col = col_within(
                &self.buffers[buffer_idx],
                cursor.line,
                cursor.col,
                0,
                (offset, width),
                tab_width,
            );
            let pane = &mut self.panes[pane_idx];
            pane.h_offset = offset;
            pane.cursor.col = col;
        }
    }
}
