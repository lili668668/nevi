//! `{Visual}K`: the man page of the selected text, in a read-only window of its
//! own that `q` or `:q` closes.

use super::{Buffer, Cursor, Editor, SplitLayout, UndoStack};
use crate::man_page::{self, ManPage};

impl Editor {
    /// Open the man page the selection names; a count names the section. Text
    /// on several lines is no name, and Visual mode stays.
    pub(crate) fn visual_man_page(&mut self, count: Option<usize>) {
        let (first, _, last, _) = self.get_visual_range();
        if first != last {
            self.fail_command();
            return;
        }
        let selection: String = self
            .selected_line_ranges()
            .first()
            .and_then(|(line, range)| {
                let text = self.buffer().line(*line)?;
                Some(text.chars().skip(range.start).take(range.len()).collect())
            })
            .unwrap_or_default();
        self.leave_visual_mode();

        let program = self.man_program;
        let width = self.man_window_width();
        let loaded = man_page::load(program, &selection, count, width, &mut || {
            self.interrupt_typed()
        });
        match loaded {
            Ok(page) => self.show_man_page(page),
            Err(message) => self.set_error(message),
        }
    }

    fn man_pane(&self) -> Option<usize> {
        let shows_man_page = |pane: usize| {
            self.panes
                .get(pane)
                .and_then(|pane| self.buffers.get(pane.buffer_idx))
                .is_some_and(Buffer::is_man_page)
        };
        Some(self.active_pane)
            .filter(|&pane| shows_man_page(pane))
            .or_else(|| (0..self.panes.len()).find(|&pane| shows_man_page(pane)))
    }

    /// The columns of text the man window has, or will have once it opens.
    fn man_window_width(&self) -> usize {
        if let Some(pane) = self.man_pane() {
            return self.pane_text_area_width(pane);
        }
        let explorer = if self.explorer.visible {
            self.explorer.width + 1
        } else {
            0
        };
        usize::from(self.term_width.saturating_sub(explorer))
            .saturating_sub(self.gutter_width(self.current_buffer_idx))
    }

    /// Show `page` in the man window, opening one if there is none.
    fn show_man_page(&mut self, page: ManPage) {
        let buffer = Buffer::virtual_read_only(page.title, &page.text, None);
        let pane = self.man_pane();
        if let Some(pane) = pane {
            self.switch_to_pane(pane);
        }
        let existing = match pane {
            Some(_) => Some(self.current_buffer_idx),
            None => self.buffers.iter().position(Buffer::is_man_page),
        };
        let index = match existing {
            Some(index) => {
                self.buffers[index] = buffer;
                self.reset_undo_stack_for_buffer(index);
                index
            }
            None => {
                self.buffers.push(buffer);
                self.undo_stacks.push(UndoStack::new());
                self.buffers.len() - 1
            }
        };
        if pane.is_none() {
            self.split_pane_showing(index, SplitLayout::Horizontal);
        }
        self.cursor = Cursor::default();
        self.desired_col = None;
        self.viewport_offset = 0;
        self.h_offset = 0;
        self.reset_previous_context();
        self.save_pane_state();
        self.sync_syntax_to_current_buffer();
        self.clear_status();
        self.mark_bufferline_damage();
        self.render_damage.mark_full();
    }

    /// A man page goes away with its window.
    pub(super) fn drop_hidden_man_pages(&mut self) {
        let mut index = 0;
        while index < self.buffers.len() {
            let hidden = self.buffers[index].is_man_page()
                && self.panes.iter().all(|pane| pane.buffer_idx != index);
            if !hidden || index == self.current_buffer_idx {
                index += 1;
                continue;
            }
            self.buffers.remove(index);
            self.undo_stacks.remove(index);
            if self.current_buffer_idx > index {
                self.current_buffer_idx -= 1;
            }
            for pane in &mut self.panes {
                if pane.buffer_idx > index {
                    pane.buffer_idx -= 1;
                }
            }
            self.mark_bufferline_damage();
        }
    }
}
