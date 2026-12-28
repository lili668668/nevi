//! Blockwise Visual areas (`:h blockwise-visual`). A block is a rectangle of
//! screen cells, and each line is cut as Vim's `block_prep` cuts it: a tab or
//! wide character only partly inside is split into spaces by the operators
//! that change the text's shape.

use std::ops::Range;

use super::{Change, Cursor, Editor, MarkEffect, RegisterContent};
use crate::grapheme;
use crate::screen_column;

/// Lines `top..=bottom` between the screen columns `left` and `right`, both
/// included. `right` is `usize::MAX` when `$` runs the block to each line's end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Block {
    pub top: usize,
    pub bottom: usize,
    pub left: usize,
    pub right: usize,
}

/// The part of one line that a block covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BlockLine {
    /// The characters with a cell in the block, `start..end`. Both are the
    /// line's length when it ends at or before the left edge.
    pub start: usize,
    pub end: usize,
    /// Cells of the first and of the last of them that are outside the block.
    pub before: usize,
    pub after: usize,
    /// The characters wholly inside the block.
    pub inside: Range<usize>,
    /// Block cells taken by a character cut on the left, and on the right.
    lead: usize,
    trail: usize,
    /// Where the last character starts in the line, and its width.
    pub last: usize,
    pub last_width: usize,
    /// The screen width of the line, counted no further than past the block.
    pub width: usize,
}

/// The block `.` lays out again, whose edges its ends alone do not give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RedoneBlock {
    pub anchor: Cursor,
    pub cursor: Cursor,
    pub left: usize,
    pub right: usize,
}

impl Editor {
    /// The Visual block on screen.
    pub(crate) fn visual_block(&self) -> Block {
        let anchor = Cursor {
            line: self.visual.anchor_line,
            col: self.visual.anchor_col,
        };
        let cursor = self.cursor;
        let (left, right) = match self.redone_block {
            Some(redone) if redone.anchor == anchor && redone.cursor == cursor => {
                (redone.left, redone.right)
            }
            _ => {
                let (anchor_start, anchor_end) = self.screen_cells(anchor.line, anchor.col);
                let (start, end) = self.screen_cells(cursor.line, cursor.col);
                (anchor_start.min(start), anchor_end.max(end) - 1)
            }
        };
        let right = if self.selection_runs_to_line_end() {
            usize::MAX
        } else {
            right
        };
        Block {
            top: anchor.line.min(cursor.line),
            bottom: anchor.line.max(cursor.line),
            left,
            right,
        }
    }

    /// `O` on a block goes to the other side of the cursor's line, and the
    /// other end to the other side of its own (Vim's `v_swap_corners`).
    pub(crate) fn swap_block_corners(&mut self) {
        let old = self.cursor;
        let anchor_line = self.visual.anchor_line;
        let (anchor_start, anchor_end) = self.screen_cells(anchor_line, self.visual.anchor_col);
        let (start, end) = self.screen_cells(old.line, old.col);
        let (left, right) = (anchor_start.min(start), anchor_end.max(end) - 1);

        self.visual.anchor_col = self.col_at_screen_column(anchor_line, left);
        self.cursor.col = self.col_at_screen_column(old.line, right);
        let mut curswant = right;
        if self.cursor.col == old.col {
            self.visual.anchor_col = self.col_at_screen_column(anchor_line, right);
            self.cursor.col = self.col_at_screen_column(old.line, left);
            curswant = left;
        }
        self.set_curswant(curswant);
    }

    /// The cells across `block`. After `$` it is as wide as its longest line,
    /// with the cell of the line break.
    pub(super) fn block_width(&self, block: Block) -> usize {
        let right = if block.right == usize::MAX {
            let tab_width = self.get_effective_tab_width();
            (block.top..=block.bottom)
                .map(|line| screen_column::column_after(0, self.block_chars(line), tab_width))
                .max()
                .unwrap_or(0)
        } else {
            block.right
        };
        (right + 1).saturating_sub(block.left)
    }

    /// The characters a block can take: not the line break.
    pub(super) fn block_chars(&self, line: usize) -> impl Iterator<Item = char> + '_ {
        self.text_chars(line).take(self.buffer().line_len(line))
    }

    pub(super) fn block_line(&self, line: usize, block: Block) -> BlockLine {
        let tab_width = self.get_effective_tab_width();
        let past = block.right.saturating_add(1);
        let mut first: Option<(usize, usize)> = None;
        let mut first_end = (0, 0);
        let mut last = (0, 0);
        let (mut column, mut len, mut end) = (0, 0, 0);
        let mut in_block = false;
        let cells = screen_column::cells(self.block_chars(line), 0, tab_width);
        for (index, cell) in cells.enumerate() {
            let width = cell.width;
            if width > 0 {
                if column >= past {
                    break;
                }
                in_block = column + width > block.left;
                if in_block {
                    first.get_or_insert((index, column));
                    last = (index, column);
                }
                column += width;
            }
            len = index + 1;
            if in_block {
                end = index + 1;
                if first.is_some_and(|(_, start)| start == last.1) {
                    first_end = (end, column);
                }
            }
        }
        let width = column;
        let Some((start, start_column)) = first else {
            return BlockLine {
                start: len,
                end: len,
                before: 0,
                after: 0,
                inside: len..len,
                lead: 0,
                trail: 0,
                last: len,
                last_width: 0,
                width,
            };
        };
        let (last, last_column) = last;
        let end_column = width;
        let before = block.left.saturating_sub(start_column);
        let after = end_column.saturating_sub(past);
        let inner_start = if before > 0 { first_end.0 } else { start };
        let inner_end = if after > 0 { last } else { end };
        let lead = if before > 0 {
            first_end.1.min(past) - block.left
        } else {
            0
        };
        let trail = if after > 0 && !(before > 0 && last == start) {
            past - last_column
        } else {
            0
        };
        BlockLine {
            start,
            end,
            before,
            after,
            inside: inner_start..inner_end.max(inner_start),
            lead,
            trail,
            last,
            last_width: end_column - last_column,
            width,
        }
    }

    fn line_range(&self, line: usize, range: Range<usize>) -> String {
        self.block_chars(line)
            .skip(range.start)
            .take(range.len())
            .collect()
    }

    /// Replace the characters `range` of `line` with `text`.
    pub(super) fn splice_line(&mut self, line: usize, range: Range<usize>, text: &str) {
        let removed = self.line_range(line, range.clone());
        if removed == text {
            return;
        }
        self.record_change(Change::new(
            line,
            range.start,
            removed.clone(),
            text.to_string(),
        ));
        self.buffers[self.current_buffer_idx].apply_change(line, range.start, &removed, text);
    }

    /// The block's text, one string per line, as a yank takes it: the cells
    /// of a cut character are spaces, and so is a line ending left of the
    /// block.
    pub(super) fn block_text(&self, block: Block) -> Vec<String> {
        let block_width = self.block_width(block);
        (block.top..=block.bottom)
            .map(|line| {
                let part = self.block_line(line, block);
                if part.width < block.left {
                    return " ".repeat(block_width);
                }
                format!(
                    "{}{}{}",
                    " ".repeat(part.lead),
                    self.line_range(line, part.inside),
                    " ".repeat(part.trail)
                )
            })
            .collect()
    }

    /// The block as a yank or delete keeps it in a register. After `$` its
    /// width stops at the longest line's last cell.
    pub(super) fn block_register(&self, block: Block) -> RegisterContent {
        let cells = self.block_width(block);
        let width = if block.right == usize::MAX {
            cells.saturating_sub(1)
        } else {
            cells
        };
        RegisterContent::Block {
            text: self.block_text(block).join("\n"),
            width: width.max(1),
        }
    }

    /// Delete the block inside an open undo group. The cells of a cut
    /// character outside the block stay as spaces. Returns the column the
    /// cursor goes to on the top line.
    pub(super) fn delete_block(&mut self, block: Block) -> usize {
        let top = self.block_line(block.top, block);
        let mut cursor_col = self.col_at_screen_column(block.top, block.left);
        if top.start < top.end {
            cursor_col = top.start + top.before;
        }
        self.hold_line_undo_over(block.top, block.bottom);
        for line in (block.top..=block.bottom).rev() {
            let part = self.block_line(line, block);
            if part.start < part.end {
                let spaces = " ".repeat(part.before + part.after);
                self.splice_line(line, part.start..part.end, &spaces);
            }
        }
        cursor_col
    }

    /// Put characterwise `text` over the block, as one undo step. It goes in
    /// on every line at the screen column the cursor is left in on the top
    /// line once the block is deleted, and lines ending left of that column
    /// are skipped. That column is never past the spaces a cut character
    /// leaves. Returns where the text starts on the top line.
    pub(super) fn put_characters_over_block(&mut self, block: Block, text: &str) -> usize {
        let top = self.block_line(block.top, block);
        let ends_line = top.after == 0 && top.end == self.buffer().line_len(block.top);
        let col = (top.start + top.before).saturating_sub(usize::from(top.before > 0 && ends_line));

        self.cursor.line = block.top;
        self.cursor.col = self.col_at_screen_column(block.top, block.left);
        self.begin_change();
        self.delete_block(block);
        self.save_put_line_for_line_undo(block.top, col);
        let column = self.screen_cells(block.top, col).0;
        let tab_width = self.get_effective_tab_width();
        for line in (block.top..=block.bottom).rev() {
            let width = screen_column::column_after(0, self.block_chars(line), tab_width);
            if width >= column {
                let at = self.col_at_screen_column(line, column);
                self.splice_line(line, at..at, text);
            }
        }
        self.cursor.line = block.top;
        self.cursor.col = col;
        self.undo_stack.end_undo_group();
        col
    }

    /// `{Visual}r` on a block: every cell the text reaches becomes `ch`.
    pub(super) fn replace_block(&mut self, block: Block, ch: char) {
        let tab_width = self.get_effective_tab_width();
        let wide = !ch.is_control() && screen_column::char_width(ch, 1, tab_width) > 1;
        for line in (block.top..=block.bottom).rev() {
            let part = self.block_line(line, block);
            if part.start == part.end {
                continue;
            }
            let ends_inside = part.width <= block.right;
            let mut cells = part.width.min(block.right.saturating_add(1)) - block.left;
            let mut after = part.after;
            if wide {
                after += usize::from(cells % 2 == 1 && !ends_inside);
                cells /= 2;
            }
            let text = format!(
                "{}{}{}",
                " ".repeat(part.before),
                ch.to_string().repeat(cells),
                " ".repeat(after)
            );
            self.splice_line(line, part.start..part.end, &text);
        }
    }

    /// `{Visual}r<CR>` on a block: each line loses its part and breaks there.
    /// A line that ends before the block stays as it is.
    pub(super) fn break_lines_at_block(&mut self, block: Block) -> bool {
        let mut changed = false;
        for line in (block.top..=block.bottom).rev() {
            let part = self.block_line(line, block);
            if part.start == part.end {
                continue;
            }
            let removed = self.line_range(line, part.start..part.end);
            let added = format!("{}\n", " ".repeat(part.before));
            self.record_change(
                Change::new(line, part.start, removed.clone(), added.clone())
                    .with_mark_effect(MarkEffect::Charwise),
            );
            self.buffers[self.current_buffer_idx].apply_change(line, part.start, &removed, &added);
            changed = true;
        }
        changed
    }

    /// `>` on a block: each line that reaches it gets `columns` blanks at its
    /// left edge. The blanks around the edge are rebuilt as one run. A wide
    /// character cut by the edge moves whole, but as in Neovim a control
    /// character cut by it stays and the blanks go after it.
    pub(super) fn indent_block(&mut self, block: Block, columns: usize) {
        let tab_width = self.get_effective_tab_width();
        for line in block.top..=block.bottom {
            let part = self.block_line(line, block);
            if part.width < block.left || self.buffer().line_len(line) == 0 {
                continue;
            }
            let chars: Vec<char> = self.block_chars(line).collect();
            let blank = |ch: &char| matches!(ch, ' ' | '\t');
            let (before_edge, from_edge) = match chars.get(part.start) {
                Some(ch) if part.before > 0 && !blank(ch) => {
                    let at = part.start + usize::from(ch.is_ascii());
                    (at, at)
                }
                _ => {
                    let at = part.start + usize::from(part.before > 0);
                    let run = chars[..at].iter().rev().take_while(|ch| blank(ch)).count();
                    (at - run, at)
                }
            };
            let end = from_edge + chars[from_edge..].iter().take_while(|ch| blank(ch)).count();
            let from =
                screen_column::column_after(0, chars[..before_edge].iter().copied(), tab_width);
            let to = screen_column::column_after(
                from,
                chars[before_edge..end].iter().copied(),
                tab_width,
            );
            self.splice_line(line, before_edge..end, &" ".repeat(to - from + columns));
        }
    }

    /// `<` on a block: up to `columns` blank cells right of its left edge go.
    /// As in Neovim, a tab or wide character cut by the edge can turn into
    /// spaces.
    pub(super) fn dedent_block(&mut self, block: Block, columns: usize) {
        let tab_width = self.get_effective_tab_width();
        for line in block.top..=block.bottom {
            let part = self.block_line(line, block);
            if part.width < block.left || self.buffer().line_len(line) == 0 {
                continue;
            }
            let chars: Vec<char> = self.block_chars(line).collect();
            let mut column =
                screen_column::column_after(0, chars[..part.start].iter().copied(), tab_width);
            let mut text = part.start;
            let mut text_column = column;
            if part.before > 0 {
                let next = grapheme::end(chars.as_slice(), text);
                let cut = chars[text..next].iter().copied();
                text_column = screen_column::column_after(column, cut, tab_width);
                text = next;
            }
            while let Some(&ch) = chars.get(text).filter(|ch| matches!(ch, ' ' | '\t')) {
                text_column = screen_column::advance_column(text_column, ch, tab_width);
                text += 1;
            }
            let destination = text_column - (text_column - block.left).min(columns);
            let mut kept = part.start;
            while kept < chars.len() {
                let past = grapheme::end(chars.as_slice(), kept);
                let character = chars[kept..past].iter().copied();
                let next = screen_column::column_after(column, character, tab_width);
                if next > destination {
                    break;
                }
                column = next;
                kept = past;
            }
            if kept < text {
                self.splice_line(line, kept..text, &" ".repeat(destination - column));
            }
        }
    }
}
