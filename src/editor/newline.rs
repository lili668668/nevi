//! A line break typed in Insert or Replace mode. With 'autoindent' the new
//! line copies the indent in front of the cursor and the blanks behind it go
//! (`:h 'autoindent'`). Nevi adds a level after `{` and between brackets.

use super::{Change, Editor};

/// Where a line break comes from, which decides what Nevi adds to Vim's
/// indent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LineBreak {
    Typed,
    /// In Replace mode, where a bracket is not moved to a line of its own.
    Replacing,
    /// Part of a register's text, which gets the copied indent only.
    Register,
}

/// What a line break did besides splitting the line.
#[derive(Debug, Default)]
pub(super) struct Broken {
    pub(super) dropped_blanks: String,
    pub(super) indent_len: usize,
}

impl Editor {
    pub(super) fn break_line(&mut self, kind: LineBreak) -> Broken {
        if !self.settings.editor.auto_indent {
            self.insert_text_at_cursor("\n");
            return Broken::default();
        }
        let unused = self.has_unused_autoindent();
        let between_brackets = kind == LineBreak::Typed && self.is_cursor_between_brackets();
        let before: String = self
            .text_chars(self.cursor.line)
            .take(self.cursor.col)
            .collect();
        let copied: String = before
            .chars()
            .take_while(|c| matches!(c, ' ' | '\t'))
            .collect();
        let indent = match kind {
            LineBreak::Register => copied.clone(),
            _ => self.language_indent(&before, &copied, between_brackets),
        };
        let dropped_blanks = self.delete_blanks_at_cursor();

        let line = self.cursor.line;
        if between_brackets {
            self.insert_text_at_cursor(&format!("\n{indent}\n{copied}"));
            self.cursor.line = line + 1;
        } else {
            self.insert_text_at_cursor(&format!("\n{indent}"));
        }
        let indent_len = indent.chars().count();
        self.cursor.col = indent_len;
        if unused {
            self.empty_blank_line(line);
        }
        self.note_autoindent();
        Broken {
            dropped_blanks,
            indent_len,
        }
    }

    /// The copied indent, or what the language asks for.
    fn language_indent(&self, before: &str, copied: &str, between_brackets: bool) -> String {
        let tab_width = self.get_effective_tab_width();
        if matches!(
            self.syntax.language_name(),
            Some("javascript" | "typescript" | "tsx" | "css" | "json" | "toml" | "html")
        ) && let Some((tree, source)) = self.syntax.get_tree_and_source()
            && let Some(cursor_byte) = self
                .syntax
                .position_to_byte(self.cursor.line, self.cursor.col)
        {
            let width = crate::indent::calculate_indent(tree, source, cursor_byte, tab_width);
            return " ".repeat(width);
        }
        let mut indent = copied.to_string();
        if before.trim_end().ends_with('{') || between_brackets {
            indent.push_str(&" ".repeat(tab_width));
        }
        indent
    }

    fn delete_blanks_at_cursor(&mut self) -> String {
        let (line, col) = (self.cursor.line, self.cursor.col);
        let blanks: String = self
            .text_chars(line)
            .skip(col)
            .take_while(|c| matches!(c, ' ' | '\t'))
            .collect();
        if !blanks.is_empty() {
            self.record_change(Change::delete(line, col, blanks.clone()));
            self.buffers[self.current_buffer_idx].apply_change(line, col, &blanks, "");
        }
        blanks
    }

    /// Whether the cursor is inside `{}`, `[]` or `()` with nothing between.
    fn is_cursor_between_brackets(&self) -> bool {
        let col = self.cursor.col;
        let char_at = |col| self.buffer().char_at(self.cursor.line, col);
        col > 0
            && matches!(
                (char_at(col - 1), char_at(col)),
                (Some('{'), Some('}')) | (Some('['), Some(']')) | (Some('('), Some(')'))
            )
    }
}
