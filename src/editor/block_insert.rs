//! What Visual Block `I`, `A` and `c` put on the other lines of the block once
//! the insert ends. Vim does not replay the keys: it compares the first line
//! before and after (:h v_b_I).

use super::{Change, Editor, Mode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BlockInsert {
    Insert,
    /// `A` types `width` columns right of the block's left edge.
    Append {
        width: usize,
    },
    /// `A` after `$`. `longest` is the longest line of the block.
    AppendAtLineEnds {
        longest: usize,
    },
    Change,
}

/// Pending Visual Block insert, append or change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualBlockEdit {
    pub(super) top: usize,
    pub(super) bottom: usize,
    pub(super) left_col: usize,
    pub(super) kind: BlockInsert,
    /// How much of the first line follows the typed text, and for a change the
    /// length of the whole line.
    kept_len: usize,
    indent: usize,
    /// Where typing began.
    start_col: usize,
    /// Where typing last began, after a cursor key (Vim's Insstart).
    restart_col: usize,
    /// Where the insert counts as having begun (Vim's Insstart_orig). It
    /// follows `restart_col` until typing resumes further right.
    origin_col: usize,
    origin_fixed: bool,
    cursor_moved: bool,
    changed: bool,
}

impl Editor {
    /// Remember how the first line of the block looks before anything is typed
    /// at `start_col`.
    pub(super) fn begin_block_insert(
        &mut self,
        kind: BlockInsert,
        (top, bottom): (usize, usize),
        left_col: usize,
        start_col: usize,
    ) {
        let len = self.buffer().line_len(top);
        let kept_len = match kind {
            BlockInsert::Insert => len.saturating_sub(left_col),
            BlockInsert::Append { width } => len.saturating_sub(left_col + width),
            BlockInsert::AppendAtLineEnds { .. } => 0,
            BlockInsert::Change => len,
        };
        self.pending_visual_block_edit = Some(VisualBlockEdit {
            top,
            bottom,
            left_col,
            kind,
            kept_len,
            indent: self.indent_len(top),
            start_col,
            restart_col: start_col,
            origin_col: start_col,
            origin_fixed: false,
            cursor_moved: false,
            changed: false,
        });
    }

    pub(super) fn note_block_insert_change(&mut self, change: &Change) {
        if self.mode != Mode::Insert {
            return;
        }
        let cursor_line = self.cursor.line;
        let Some(edit) = &mut self.pending_visual_block_edit else {
            return;
        };
        if std::mem::take(&mut edit.cursor_moved) && !edit.origin_fixed {
            if edit.restart_col > edit.origin_col && edit.changed {
                edit.origin_fixed = true;
            } else {
                edit.origin_col = edit.restart_col;
            }
        }
        // A fixed origin still moves left when text before it is deleted.
        if edit.origin_fixed && !change.old_text.is_empty() && cursor_line == edit.top {
            edit.origin_col = edit.origin_col.min(change.start_col);
        }
        edit.changed = true;
    }

    pub(crate) fn note_block_insert_cursor_move(&mut self) {
        if let Some(edit) = &mut self.pending_visual_block_edit {
            edit.restart_col = self.cursor.col;
            edit.cursor_moved = true;
        }
    }

    /// `CTRL-T` and `CTRL-D` move where the insert began along with the text.
    pub(super) fn note_block_insert_indent(&mut self, line: usize, added: isize) {
        if let Some(edit) = &mut self.pending_visual_block_edit
            && edit.top == line
            && edit.restart_col != 0
        {
            edit.restart_col = edit.restart_col.saturating_add_signed(added);
            if !edit.origin_fixed {
                edit.origin_col = edit.restart_col;
            }
        }
    }

    /// Returns where the cursor goes, if `I` or `A` reached the other lines.
    pub(super) fn finish_block_insert(&mut self) -> Option<(usize, usize)> {
        let edit = self.pending_visual_block_edit.take()?;
        if edit.kind == BlockInsert::Change {
            self.copy_block_change(&edit);
            return None;
        }
        self.copy_block_insert(&edit)
    }

    fn copy_block_change(&mut self, edit: &VisualBlockEdit) {
        if edit.top == edit.bottom {
            return;
        }
        let (mut from, mut kept_len) = (edit.start_col, edit.kept_len);
        let indent = self.indent_len(edit.top);
        if from > edit.indent {
            from = (from + indent).saturating_sub(edit.indent);
            kept_len = (kept_len + indent).saturating_sub(edit.indent);
        }
        let typed_len = self.buffer().line_len(edit.top).saturating_sub(kept_len);
        let typed = self.line_part(edit.top, from, typed_len);
        if typed.is_empty() {
            return;
        }
        for line in (edit.top + 1..=edit.bottom).rev() {
            if self.buffer().line_len(line) >= edit.left_col {
                self.insert_block_text(line, edit.left_col, &typed);
            }
        }
    }

    /// Moving the cursor before typing moves the block with it, so the column
    /// the other lines are written at is not always the one selected.
    fn copy_block_insert(&mut self, edit: &VisualBlockEdit) -> Option<(usize, usize)> {
        if self.cursor.line != edit.top {
            return None;
        }
        let len = self.buffer().line_len(edit.top);
        let left = edit.left_col;
        let typed_from = edit.origin_col;
        let indented = self.indent_len(edit.top).saturating_sub(edit.indent);
        let indented = if edit.restart_col > edit.indent {
            indented
        } else {
            0
        };
        let mut cursor_col = left.min(typed_from);
        let mut block_col = left;
        let mut kept_len = edit.kept_len as isize;
        let mut width = match edit.kind {
            BlockInsert::Append { width } => Some(width),
            _ => None,
        };

        let at_line_ends = matches!(edit.kind, BlockInsert::AppendAtLineEnds { .. });
        if !at_line_ends && indented == 0 {
            let moved = typed_from as isize - block_col as isize;
            match width {
                None if typed_from != cursor_col => {
                    kept_len -= moved;
                    (cursor_col, block_col) = (typed_from, typed_from);
                }
                Some(columns) if cursor_col >= typed_from => {
                    kept_len += columns as isize - moved;
                    (cursor_col, block_col) = (typed_from, typed_from);
                    width = None;
                }
                _ => {}
            }
        }

        let first_col = if indented > 0 && left > edit.indent {
            block_col + indented
        } else {
            block_col
        };
        let text_col = first_col.min(len);
        let mut offset = 0;
        let typed_at = if at_line_ends {
            offset = edit.start_col.saturating_sub(edit.restart_col);
            edit.start_col.min(len).saturating_sub(offset)
        } else if let Some(columns) = width {
            let mut covered = (first_col + columns).min(len) - text_col;
            kept_len += covered as isize - columns as isize;
            if first_col + columns > len {
                covered = covered.saturating_sub(1);
            }
            text_col + covered
        } else {
            text_col
        };

        let typed_len = len as isize - typed_at as isize - kept_len - offset as isize;
        if kept_len < 0 || typed_len <= 0 {
            return None;
        }
        if let BlockInsert::AppendAtLineEnds { longest } = edit.kind
            && offset > 0
            && longest <= offset
        {
            return None;
        }
        let typed = self.line_part(edit.top, typed_at, typed_len as usize);

        for line in (edit.top + 1..=edit.bottom).rev() {
            let line_len = self.buffer().line_len(line);
            let col = match edit.kind {
                BlockInsert::AppendAtLineEnds { longest } if offset > 0 => {
                    line_len.min(longest - offset)
                }
                BlockInsert::AppendAtLineEnds { .. } => line_len,
                BlockInsert::Append { width: columns } if width.is_some() => {
                    self.pad_line_to_column(line, left + columns);
                    left + columns
                }
                _ if line_len < block_col => continue,
                _ => block_col,
            };
            self.insert_block_text(line, col, &typed);
        }
        Some((edit.top, cursor_col))
    }

    pub(super) fn pad_line_to_column(&mut self, line: usize, col: usize) {
        let len = self.buffer().line_len(line);
        if len < col {
            self.insert_block_text(line, len, &" ".repeat(col - len));
        }
    }

    fn insert_block_text(&mut self, line: usize, col: usize, text: &str) {
        self.record_change(Change::insert(line, col, text.to_string()));
        self.buffers[self.current_buffer_idx].insert_str(line, col, text);
    }

    fn line_part(&self, line: usize, from: usize, len: usize) -> String {
        (from..from + len)
            .filter_map(|col| self.buffer().char_at(line, col))
            .filter(|&ch| ch != '\n')
            .collect()
    }

    fn indent_len(&self, line: usize) -> usize {
        (0..self.buffer().line_len(line))
            .take_while(|&col| matches!(self.buffer().char_at(line, col), Some(' ' | '\t')))
            .count()
    }
}
