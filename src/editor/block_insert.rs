//! What Visual Block `I`, `A` and `c` put on the other lines of the block once
//! the insert ends. Vim does not replay the keys: it compares the first line
//! before and after (:h v_b_I).

use super::block::{Block, BlockLine};
use super::{Change, Editor, Mode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BlockInsert {
    Insert,
    Append,
    /// `A` after `$`.
    AppendAtLineEnds,
    Change,
}

/// Pending Visual Block insert, append or change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualBlockEdit {
    pub(super) block: Block,
    pub(super) kind: BlockInsert,
    /// Where the block's text starts on the first line, and for `A` how many
    /// characters it has there.
    text_col: usize,
    text_len: usize,
    /// How much of the first line follows the typed text, and for a change the
    /// length of the whole line.
    kept_len: usize,
    /// The block's right screen column, the longest line's width after `$`.
    end_column: usize,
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
    /// at `start_col`. `part` is the block on that line, and `padding` the
    /// spaces `A` added to it.
    pub(super) fn begin_block_insert(
        &mut self,
        kind: BlockInsert,
        block: Block,
        part: BlockLine,
        padding: usize,
        start_col: usize,
    ) {
        let len = self.buffer().line_len(block.top);
        let text_col = part.start;
        let text_len = part.end - part.start + padding;
        let kept_len = match kind {
            BlockInsert::Insert => len.saturating_sub(text_col),
            BlockInsert::Append | BlockInsert::AppendAtLineEnds => {
                len.saturating_sub(text_col + text_len)
            }
            BlockInsert::Change => len,
        };
        self.pending_visual_block_edit = Some(VisualBlockEdit {
            block,
            kind,
            text_col,
            text_len,
            kept_len,
            end_column: (block.left + self.block_width(block)).saturating_sub(1),
            indent: self.indent_len(block.top),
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
        if edit.origin_fixed && !change.old_text.is_empty() && cursor_line == edit.block.top {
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
            && edit.block.top == line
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
        let Block { top, bottom, .. } = edit.block;
        if top == bottom {
            return;
        }
        let (mut from, mut kept_len) = (edit.start_col, edit.kept_len);
        let indent = self.indent_len(top);
        if from > edit.indent {
            from = (from + indent).saturating_sub(edit.indent);
            kept_len = (kept_len + indent).saturating_sub(edit.indent);
        }
        let typed_len = self.buffer().line_len(top).saturating_sub(kept_len);
        let typed = self.line_part(top, from, typed_len);
        if typed.is_empty() {
            return;
        }
        for line in (top + 1..=bottom).rev() {
            let part = self.block_line(line, edit.block);
            if part.width >= edit.block.left {
                self.insert_block_text(line, part.start, &typed);
            }
        }
        self.undo_stack
            .set_op_marks((top, from), (top, from + typed.chars().count()));
    }

    /// Moving the cursor before typing moves the block with it, so the column
    /// the other lines are written at is not always the one selected.
    fn copy_block_insert(&mut self, edit: &VisualBlockEdit) -> Option<(usize, usize)> {
        let top = edit.block.top;
        if self.cursor.line != top {
            return None;
        }
        let len = self.buffer().line_len(top);
        let mut block = edit.block;
        let to_line_ends = block.right == usize::MAX;
        let mut append = edit.kind != BlockInsert::Insert;
        let indented = if edit.restart_col > edit.indent {
            self.indent_len(top).saturating_sub(edit.indent)
        } else {
            0
        };
        let origin = edit.origin_col;
        let mut cursor_col = edit.text_col.min(origin);
        let mut kept_len = edit.kept_len as isize;

        if !to_line_ends && indented == 0 {
            let moved = if append {
                cursor_col >= origin
            } else {
                cursor_col != origin
            };
            if moved {
                let column = self.screen_cells(top, origin).0;
                if append {
                    kept_len += edit.text_len as isize;
                }
                kept_len -= column as isize - block.left as isize;
                block.left = column;
                block.right = block.right.max(column);
                cursor_col = origin;
                append = false;
            }
        }

        let on_top = if indented > 0 && edit.text_col > edit.indent {
            Block {
                left: block.left + indented,
                right: block.right.saturating_add(indented),
                ..block
            }
        } else {
            block
        };
        let part = self.block_line(top, on_top);
        let mut text_col = edit.text_col;
        let mut text_len = edit.text_len;
        if !to_line_ends || part.end - part.start < text_len {
            let mut covered = part.end - part.start;
            if append {
                kept_len += covered as isize - text_len as isize;
                if part.after > 0 {
                    covered = covered.saturating_sub(part.end - part.last);
                }
            }
            (text_col, text_len) = (part.start, covered);
        }

        let offset = if append && to_line_ends {
            edit.start_col.saturating_sub(edit.restart_col)
        } else {
            0
        };
        let after_block = if append { text_len } else { 0 };
        let typed_at = (text_col + after_block).saturating_sub(offset).min(len);
        let typed_len = len as isize - typed_at as isize - kept_len - offset as isize;
        if kept_len < 0 || typed_len <= 0 {
            return None;
        }
        if offset > 0 {
            if edit.end_column <= offset {
                return None;
            }
            block.right = edit.end_column - offset - 1;
        }
        let typed = self.line_part(top, typed_at, typed_len as usize);

        if block.bottom > top {
            self.save_line_range_for_line_undo(top + 1, block.bottom);
        }
        for line in (top + 1..=block.bottom).rev() {
            if append {
                self.append_to_block_line(line, block, to_line_ends, &typed);
            } else {
                self.insert_in_block_line(line, block, &typed);
            }
        }
        if block.bottom > top {
            let end = typed_at + typed_len as usize;
            self.undo_stack
                .set_op_marks((top, typed_at), (block.bottom, end));
        }
        Some((top, cursor_col))
    }

    /// `I` on a line below the first: a line ending left of the block is
    /// skipped, and a tab cut by the edge is split around the text.
    fn insert_in_block_line(&mut self, line: usize, block: Block, typed: &str) {
        let part = self.block_line(line, block);
        if part.width >= block.left {
            self.insert_around_cut(line, part.start, part.before, typed);
        }
    }

    /// `A` on a line below the first, which is padded to the block's right
    /// edge unless `$` ran it to the line's end.
    fn append_to_block_line(&mut self, line: usize, block: Block, to_line_ends: bool, typed: &str) {
        let part = self.block_line(line, block);
        if part.width <= block.right {
            let spaces = if to_line_ends {
                0
            } else {
                block.right + 1 - part.width
            };
            let end = self.buffer().line_len(line);
            self.insert_around_cut(line, end, spaces, typed);
        } else if part.after > 0 {
            self.insert_around_cut(line, part.last, part.last_width - part.after, typed);
        } else {
            self.insert_block_text(line, part.end, typed);
        }
    }

    /// Put `typed` `spaces` cells into the character at `col`. A tab there
    /// turns into spaces on both sides, anything else moves right.
    fn insert_around_cut(&mut self, line: usize, col: usize, spaces: usize, typed: &str) {
        let padded = format!("{}{typed}", " ".repeat(spaces));
        if spaces > 0 && self.buffer().char_at(line, col) == Some('\t') {
            let (start, end) = self.screen_cells(line, col);
            let rest = " ".repeat((end - start).saturating_sub(spaces));
            self.splice_line(line, col..col + 1, &format!("{padded}{rest}"));
        } else {
            self.insert_block_text(line, col, &padded);
        }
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
