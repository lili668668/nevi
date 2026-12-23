use super::{CompletionState, Editor};
use crate::input::Motion;

impl Editor {
    /// Page the view in Insert or Replace mode
    pub(crate) fn scroll_page_while_typing(&mut self, motion: Motion) {
        let previous = self.cursor;
        self.apply_page_motion(motion, None);
        if self.cursor.line == previous.line && self.cursor.col != previous.col {
            self.cursor.col = previous.col;
            if let Some(pane) = self.panes.get_mut(self.active_pane) {
                pane.cursor = self.cursor;
            }
        }
    }
}

impl CompletionState {
    /// Rows the popup shows for the current list
    pub(crate) fn shown_rows(&self) -> usize {
        Self::VISIBLE_ROWS.min(self.filtered.len())
    }

    /// Move the selection a page up, stopping at the first entry
    pub(crate) fn select_page_up(&mut self) {
        self.selected = self.selected.saturating_sub(self.page_step());
        self.update_visible_match_indices();
    }

    /// Move the selection a page down, stopping at the last entry
    pub(crate) fn select_page_down(&mut self) {
        let last = self.filtered.len().saturating_sub(1);
        self.selected = self.selected.saturating_add(self.page_step()).min(last);
        self.update_visible_match_indices();
    }

    fn page_step(&self) -> usize {
        match self.shown_rows() {
            rows @ 0..=3 => rows,
            rows => rows - 2,
        }
    }
}
