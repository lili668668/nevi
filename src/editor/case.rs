//! `gu`, `gU`, `g~`, `g?` and `~`, and where the cursor ends after the doubled
//! `guu`, `g??` and `gcc`.

use super::{CaseOperator, Change, Editor, last_addressable_line};

impl CaseOperator {
    /// What the operator turns `c` into. `g?` rotates ASCII letters only.
    pub(crate) fn apply(self, c: char) -> char {
        match self {
            CaseOperator::Lowercase => c.to_lowercase().next().unwrap_or(c),
            CaseOperator::Uppercase => uppercase(c),
            CaseOperator::ToggleCase => match uppercase(c) {
                upper if upper != c => upper,
                _ => c.to_lowercase().next().unwrap_or(c),
            },
            CaseOperator::Rot13 => match c {
                'a'..='m' | 'A'..='M' => char::from(c as u8 + 13),
                'n'..='z' | 'N'..='Z' => char::from(c as u8 - 13),
                _ => c,
            },
        }
    }
}

/// The one-character capital of `c`, as Vim's `toupper()` has it.
fn uppercase(c: char) -> char {
    if c == 'ß' {
        return 'ẞ';
    }
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(upper), None) => upper,
        _ => c,
    }
}

impl Editor {
    /// Transform the case of text in a range
    pub fn transform_case(
        &mut self,
        start_line: usize,
        start_col: usize,
        end_line: usize,
        end_col: usize,
        op: CaseOperator,
    ) {
        self.undo_stack
            .set_op_marks((start_line, start_col), (end_line, end_col));
        let text = self.get_range_text(start_line, start_col, end_line, end_col);
        let transformed: String = text.chars().map(|c| op.apply(c)).collect();
        if text == transformed {
            self.save_line_range_for_line_undo(start_line, end_line);
            self.keep_undo_step_over(start_line, end_line);
            return;
        }

        self.begin_change();
        self.undo_stack.note_saved_lines(start_line, end_line);

        // Record one replacement. As a delete plus an insert, a range that
        // covers the whole buffer would hand the insert an empty buffer,
        // and record_change would add a second final newline (#294).
        self.record_change(Change::new(
            start_line,
            start_col,
            text,
            transformed.clone(),
        ));

        self.buffers[self.current_buffer_idx].delete_range(
            start_line,
            start_col,
            end_line,
            end_col + 1,
        );
        self.buffers[self.current_buffer_idx].insert_str(start_line, start_col, &transformed);

        self.undo_stack.end_undo_group();
        self.mark_buffer_modified(self.current_buffer_idx);
        self.clamp_cursor();
    }

    /// Toggle case for count characters from cursor (~ command).
    pub fn toggle_case_chars(&mut self, count: usize) {
        let line_len = self.buffers[self.current_buffer_idx].line_len(self.cursor.line);
        if line_len == 0 || self.cursor.col >= line_len {
            self.fail_command();
            return;
        }
        self.dot_repeat.mark_operator();

        let start_col = self.cursor.col;
        let line = self.cursor.line;
        let past = self.buffer().col_forward(line, start_col, count.max(1));
        let end_col = past - 1;
        self.transform_case(
            self.cursor.line,
            start_col,
            self.cursor.line,
            end_col,
            CaseOperator::ToggleCase,
        );
        // Vim advances the cursor one past the last toggled char, clamped
        // to the line's last character (:h ~).
        self.cursor.col = past.min(line_len.saturating_sub(1));
        self.clamp_cursor();
        self.expire_curswant();
    }

    /// `guu`, `gUU`, `g~~` and `g??` over `count` lines.
    pub(super) fn case_lines(&mut self, op: CaseOperator, count: usize) {
        let (start, col) = (self.cursor.line, self.cursor.col);
        let last = start
            .saturating_add(count.saturating_sub(1))
            .min(last_addressable_line(self.buffer()));
        let past_last = self.buffer().line_len_including_newline(last);
        if past_last > 0 || last > start {
            self.transform_case(start, 0, last, past_last.saturating_sub(1), op);
        }
        self.move_to(start, col);
        self.expire_curswant();
    }

    /// `gcc` over `count` lines.
    pub(super) fn comment_counted_lines(&mut self, count: usize) {
        let (start, col) = (self.cursor.line, self.cursor.col);
        let last = start
            .saturating_add(count.saturating_sub(1))
            .min(last_addressable_line(self.buffer()));
        self.toggle_comment_lines(start, last);
        if let Some((first, _)) = self.undo_stack.op_marks() {
            self.undo_stack.set_op_marks(first, (last, 0));
        }
        self.move_to(start, col);
        self.expire_curswant();
    }

    /// Case transformation on visual selection
    pub fn case_visual(&mut self, op: CaseOperator) {
        self.dot_repeat.mark_operator();
        self.map_visual_selection_chars(|character| {
            character.chars().map(|c| op.apply(c)).collect()
        });
    }
}
