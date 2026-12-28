//! `gy` in Visual mode: a reference to the selection, its path, line numbers
//! and text in a fenced block, for pasting into an AI prompt.

use super::{Editor, Mode, RegisterContent};

impl Editor {
    /// Put a reference to the selection on the system clipboard, then leave
    /// Visual mode as `y` does. No register or mark changes.
    pub(crate) fn copy_visual_reference(&mut self) {
        let Some(path) = self.buffer().path.clone() else {
            self.set_status("No file path to copy");
            self.fail_command();
            self.exit_visual_mode();
            return;
        };
        let path = std::path::absolute(&path).unwrap_or(path);
        let (first_line, ..) = self.get_visual_range();
        let start_col = self.selection_start_col();
        let (last_line, selected) = self.visual_reference_text();
        let lines = if first_line == last_line {
            format!("{}", first_line + 1)
        } else {
            format!("{}-{}", first_line + 1, last_line + 1)
        };
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        let unsaved = if self.buffer().dirty {
            " (unsaved changes)"
        } else {
            ""
        };
        let language = self.syntax.language_name().unwrap_or_default();
        let fence = fence_around(&selected);
        let reference = format!(
            "{}:{lines}\n{fence}{language}\n{selected}{fence}\n",
            path.display()
        );

        self.registers
            .set_clipboard(&RegisterContent::Chars(reference));
        self.exit_visual_mode();
        self.cursor.line = first_line;
        self.cursor.col = start_col;
        self.clamp_cursor();
        self.scroll_to_cursor();
        self.set_status(format!("Copied {name}:{lines}{unsaved}"));
        self.check_clipboard_error();
    }

    /// The last line of the selection and its text, which is empty or ends
    /// with a line break.
    fn visual_reference_text(&self) -> (usize, String) {
        let (start_line, start_col, end_line, _) = self.get_visual_range();
        match self.mode {
            Mode::VisualBlock => {
                let block = self.visual_block();
                let rows = self
                    .block_text(block)
                    .into_iter()
                    .map(|row| row + "\n")
                    .collect();
                (block.bottom, rows)
            }
            Mode::Visual if self.selects_only_final_newline() => (end_line, String::new()),
            Mode::Visual => {
                let (_, _, end_line, end_col) = self.visual_character_range();
                let text = self.get_range_text(start_line, start_col, end_line, end_col);
                (end_line, ending_in_line_break(text))
            }
            _ => {
                let text = self.get_lines_text(start_line, end_line);
                (end_line, ending_in_line_break(text))
            }
        }
    }
}

fn ending_in_line_break(mut text: String) -> String {
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// A backtick fence longer than any run of backticks in `text`.
fn fence_around(text: &str) -> String {
    let longest_run = text
        .split(|ch| ch != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    "`".repeat(longest_run.saturating_add(1).max(3))
}
