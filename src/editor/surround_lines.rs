//! `ys` over lines (vim-surround): `yss` puts the pair around the text of the
//! lines, a linewise motion or text object puts each half on its own line.

use super::{Change, Editor};

/// What `ys` surrounds for a text object.
pub(super) enum SurroundRange {
    /// Whole lines, first and last.
    Lines(usize, usize),
    /// Characters, the last one included.
    Chars((usize, usize), (usize, usize)),
}

/// Whether `=` has brackets to indent this language by. Where indentation
/// carries meaning, or there is no language, the lines are left as typed.
fn reindents(language: &str) -> bool {
    matches!(
        language,
        "rust"
            | "javascript"
            | "typescript"
            | "tsx"
            | "css"
            | "scss"
            | "json"
            | "toml"
            | "html"
            | "go"
            | "php"
            | "swift"
    )
}

impl Editor {
    /// `yss`: surround the text of lines `first..=last`, from the first
    /// non-blank to the last, and leave the cursor on the opening half.
    pub(super) fn surround_line_text(
        &mut self,
        first: usize,
        last: usize,
        open: char,
        close: char,
    ) {
        let start_col = self.find_first_non_blank(first);
        let (end_line, end_col) = (first..=last)
            .rev()
            .find_map(|line| {
                let chars: Vec<char> = self.text_chars(line).collect();
                chars
                    .iter()
                    .rposition(|ch| !matches!(ch, ' ' | '\t'))
                    .map(|col| (line, col + 1))
            })
            .unwrap_or((first, start_col));

        self.begin_change();
        self.record_change(Change::insert(end_line, end_col, close.to_string()));
        self.buffers[self.current_buffer_idx].insert_char(end_line, end_col, close);
        self.record_change(Change::insert(first, start_col, open.to_string()));
        self.buffers[self.current_buffer_idx].insert_char(first, start_col, open);
        self.undo_stack.end_undo_group();
        self.cursor.line = first;
        self.cursor.col = start_col;
        self.clamp_cursor();
        self.scroll_to_cursor();
    }

    /// Put `open` on a line above lines `first..=last` and `close` on one below,
    /// both at the indent of the first. An empty first line becomes the opening
    /// line, and a blank last line the closing one. The new lines are indented
    /// as by `=` where the language allows, and the cursor goes to the opening
    /// line.
    pub(super) fn surround_on_own_lines(
        &mut self,
        first: usize,
        last: usize,
        open: char,
        close: char,
    ) {
        let indent = self.buffer().get_line_indent(first);
        let first_is_empty = self.buffer().line_len(first) == 0;
        let last_len = self.buffer().line_len(last);
        let takes_last_line =
            last > first && self.buffer().get_line_indent(last).chars().count() == last_len;

        self.undo_stack.begin_compound_group(first, 0);
        let closing = if takes_last_line {
            format!("{indent}{close}")
        } else {
            format!("\n{indent}{close}")
        };
        self.insert_recorded(last, last_len, &closing);
        let opening = if first_is_empty {
            open.to_string()
        } else {
            format!("{indent}{open}\n")
        };
        self.insert_recorded(first, 0, &opening);

        let close_line = last + usize::from(!first_is_empty) + usize::from(!takes_last_line);
        let reindent = self.syntax.language_name().is_some_and(reindents);
        if reindent {
            self.auto_indent_lines(first, close_line);
        }
        self.undo_stack
            .set_op_marks((first, 0), (close_line, self.buffer().line_len(close_line)));
        self.undo_stack.end_compound_group();

        self.cursor.line = first;
        self.cursor.col = if reindent {
            self.find_first_non_blank(first)
        } else {
            0
        };
        self.expire_curswant();
        self.clamp_cursor();
        self.scroll_to_cursor();
    }

    fn insert_recorded(&mut self, line: usize, col: usize, text: &str) {
        self.record_change(Change::insert(line, col, text.to_string()));
        self.buffers[self.current_buffer_idx].insert_str(line, col, text);
    }
}
