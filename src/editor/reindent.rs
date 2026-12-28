//! The `=` operator: give lines the indent their language calls for.

use super::{Change, Editor};
use crate::indent::{Indenting, TagHints, indent_of_width, reindented_widths};

impl Editor {
    /// How `=` indents the current buffer.
    pub(super) fn indenting(&self) -> Indenting {
        Indenting::of(self.syntax.language_name(), self.buffer().path.as_deref())
    }

    /// Re-indent the lines and put the cursor on the first of them, in the
    /// remembered column.
    pub fn auto_indent_lines(&mut self, start_line: usize, end_line: usize) {
        let curswant = self.curswant();
        let buffer = &self.buffers[self.current_buffer_idx];
        if buffer.len_lines() == 0 {
            return;
        }

        let max_line = buffer.len_lines().saturating_sub(1);
        let start_line = start_line.min(max_line);
        let end_line = end_line.min(max_line);
        if start_line > end_line {
            return;
        }

        let widths = self.reindented_lines(start_line, end_line);
        let tab_width = self.get_effective_tab_width();

        self.begin_change();
        self.undo_stack.keep_step();
        self.undo_stack.note_saved_lines(start_line, end_line);
        self.hold_line_undo();

        for &(line_num, width) in &widths {
            let old_indent = self.buffer().get_line_indent(line_num);
            let new_indent = indent_of_width(&old_indent, width, tab_width);
            if !old_indent.is_empty() {
                self.record_change(Change::delete(line_num, 0, old_indent.clone()));
                self.buffers[self.current_buffer_idx].delete_range(
                    line_num,
                    0,
                    line_num,
                    old_indent.chars().count(),
                );
            }
            if !new_indent.is_empty() {
                self.record_change(Change::insert(line_num, 0, new_indent.clone()));
                self.buffers[self.current_buffer_idx].insert_str(line_num, 0, &new_indent);
            }
        }

        self.undo_stack.end_undo_group();

        if !widths.is_empty() {
            self.mark_buffer_modified(self.current_buffer_idx);
            self.parse_current_buffer();
        }

        self.cursor.line = start_line;
        self.move_to_curswant(curswant);
        self.undo_stack.set_op_marks((start_line, 0), (end_line, 0));
    }

    /// The lines of `start_line..=end_line` that `=` changes, with their
    /// new indent in columns.
    fn reindented_lines(&mut self, start_line: usize, end_line: usize) -> Vec<(usize, usize)> {
        let indenting = self.indenting();
        let tab_width = self.get_effective_tab_width();
        if indenting == Indenting::Keep || tab_width == 0 {
            return Vec::new();
        }
        let lines: Vec<String> = (0..self.buffer().len_lines())
            .map(|line| self.text_chars(line).collect())
            .collect();

        let hints = match indenting {
            Indenting::Syntax(dialect) if dialect.has_tags() => {
                let hints = self.tag_hints();
                let has_markup = self.syntax.language_name() == Some("html")
                    || lines
                        .iter()
                        .any(|line| line.contains("</") || line.contains("/>"));
                if hints.is_none() && has_markup {
                    return Vec::new();
                }
                hints
            }
            _ => None,
        };

        reindented_widths(
            &lines,
            start_line,
            end_line,
            indenting,
            hints.as_ref(),
            tab_width,
        )
    }

    /// The tags of the buffer, unless it has no syntax tree of its text.
    fn tag_hints(&mut self) -> Option<TagHints> {
        if self.buffer().version() != self.last_syntax_version {
            self.parse_current_buffer();
        }
        if self.buffer().version() != self.last_syntax_version {
            return None;
        }
        let markup_only = self.syntax.language_name() == Some("html");
        self.syntax
            .get_tree_and_source()
            .map(|(tree, source)| TagHints::collect(tree, source, markup_only))
    }
}
