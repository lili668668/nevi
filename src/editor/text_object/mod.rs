//! Text objects, for operators and Visual mode, following Neovim.

mod block;
mod paragraph;
mod quote;
mod sentence;
mod tag;
mod walker;
mod word;

pub(crate) use walker::{NUL, Pos, Walker, char_class, is_blank, opens_block};

use super::forced_motion::{ForcedMotion, takes_blocks};
use super::operator_motion::{MotionEnds, Region};
use super::reflow::Format;
use super::shift::Shift;
use super::surround_lines::SurroundRange;
use super::{Editor, Mode};
use crate::input::{Operator, TextObject, TextObjectModifier, TextObjectType};

impl Walker<'_> {
    fn select(&mut self, object: TextObject, count: usize) -> bool {
        let include = object.modifier == TextObjectModifier::Around;
        let count = count.max(1);
        match object.object_type {
            TextObjectType::Word => self.current_word(count, include, false),
            TextObjectType::BigWord => self.current_word(count, include, true),
            TextObjectType::DoubleQuote => self.current_quote(count, include, '"'),
            TextObjectType::SingleQuote => self.current_quote(count, include, '\''),
            TextObjectType::BackTick => self.current_quote(count, include, '`'),
            TextObjectType::Paren => self.current_block(count, include, '(', ')'),
            TextObjectType::Brace => self.current_block(count, include, '{', '}'),
            TextObjectType::Bracket => self.current_block(count, include, '[', ']'),
            TextObjectType::AngleBracket => self.current_block(count, include, '<', '>'),
            TextObjectType::Paragraph => self.current_par(count, include),
            TextObjectType::Sentence => self.current_sent(count, include),
            TextObjectType::Tag => self.current_tagblock(count, include),
        }
    }
}

impl Editor {
    pub(super) fn text_object_walker(&self, anchor: Option<(usize, usize)>) -> Walker<'_> {
        let buffer = self.buffer();
        let pos = |line: usize, col: usize| {
            let line = line.min(buffer.addressable_line_count() - 1);
            Pos {
                line,
                col: col.min(buffer.line_len(line)),
            }
        };
        Walker::new(
            buffer,
            pos(self.cursor.line, self.cursor.col),
            anchor.map(|(line, col)| pos(line, col)),
            self.mode,
        )
    }

    /// Where the object an operator takes runs. When it cannot be selected the
    /// cursor ends up where Vim's search left it. Unlike a motion, an object
    /// takes closed folds whole for a `CTRL-V` block, whose edge is then the
    /// last character.
    fn text_object_ends(&mut self, object: TextObject, count: usize) -> Option<MotionEnds> {
        let mut walker = self.text_object_walker(None);
        if !walker.select(object, count) {
            let cursor = walker.cursor;
            self.cursor.line = cursor.line;
            self.cursor.col = cursor.col;
            self.clamp_cursor();
            self.fail_command();
            return None;
        }

        // Vim's `adjust_cursor_col` after a text object.
        if walker.cursor.col > 0 && walker.gchar_cursor() == NUL {
            walker.oneleft();
        }
        let (linewise, keep_end) = (walker.linewise, walker.keep_end);
        let mut inclusive = walker.inclusive;
        let (mut start, mut end) = (
            walker.start.min(walker.cursor),
            walker.start.max(walker.cursor),
        );
        if self.forced_motion == Some(ForcedMotion::Blockwise) && (linewise || start < end) {
            (start, end, inclusive) = self.cover_folds(start, end, inclusive, linewise);
            end.col = end.col.min(self.buffer().last_char_col(end.line));
        }
        Some(MotionEnds {
            from: start,
            to: end,
            inclusive,
            linewise,
            keep_end,
            to_line_end: self.curswant() == usize::MAX,
            covers_folds: true,
        })
    }

    /// Run an operator over a text object.
    pub fn operate_text_object(
        &mut self,
        op: Operator,
        object: TextObject,
        count: usize,
        register: Option<char>,
    ) {
        // Vim's curswant, which linewise delete and shift go back to.
        let curswant = self.curswant();
        let Some(ends) = self.text_object_ends(object, count) else {
            return;
        };
        if self.forced_motion == Some(ForcedMotion::Blockwise) && takes_blocks(op) {
            self.operate_block(op, ends, register, false, None);
            return;
        }
        let region = self.region_between(ends);
        if !matches!(op, Operator::Yank | Operator::Filter | Operator::Fold) {
            self.dot_repeat.mark_operator();
        }
        let Region {
            start,
            end,
            end_adjusted,
            ..
        } = region;

        match op {
            Operator::Indent => {
                self.shift_object_lines((start.line, start.col), end.line, Shift::Right)
            }
            Operator::Dedent => {
                self.shift_object_lines((start.line, start.col), end.line, Shift::Left)
            }
            Operator::AutoIndent => self.auto_indent_lines(start.line, end.line),
            Operator::Filter => self.begin_filter((start.line, start.col), end.line),
            Operator::Delete | Operator::Change | Operator::Yank => {
                if op == Operator::Delete
                    && self.buffer().line_len(start.line) > 0
                    && self.region_last(start, end).is_none()
                {
                    self.move_to(start.line, start.col);
                    self.save_line_for_line_undo(start.line);
                }
                self.delete_change_or_yank(op, region, register, curswant)
            }
            Operator::Case(case) => {
                let (mut start, mut end) = (start, end);
                if region.linewise {
                    start.col = 0;
                    end.col = self.buffer().line_len(end.line);
                    self.move_to(start.line, 0);
                }
                if let Some((line, col)) = self.region_last(start, end) {
                    self.move_to(start.line, start.col);
                    self.transform_case(start.line, start.col, line, col, case);
                } else {
                    self.move_to(start.line, start.col);
                    self.save_line_for_line_undo(start.line);
                }
                self.move_to(start.line, start.col);
                self.expire_curswant();
            }
            Operator::Comment => {
                self.toggle_comment_lines(start.line, end.line);
                self.move_to(start.line, start.col);
            }
            Operator::Format { keep_cursor } => self.format(Format {
                first: start.line,
                last: end.line,
                start_col: start.col,
                cursor: (self.cursor.line, self.cursor.col),
                end_adjusted,
                keep_cursor,
            }),
            Operator::Fold => {
                self.create_fold(start.line, end.line);
                self.move_to(start.line, start.col);
            }
        }
    }

    /// What `ys` surrounds. White space at the end of a characterwise object
    /// stays outside the pair, as in vim-surround.
    pub(super) fn surround_text_object_range(
        &self,
        object: TextObject,
        count: usize,
    ) -> Option<SurroundRange> {
        let mut walker = self.text_object_walker(None);
        if !walker.select(object, count) {
            return None;
        }
        let (start, mut end) = (walker.start, walker.cursor);
        if walker.linewise {
            return Some(SurroundRange::Lines(start.line, end.line));
        }
        if !walker.inclusive && walker.decl(&mut end) == -1 {
            return None;
        }
        while end > start && (is_blank(walker.gchar(end)) || walker.gchar(end) == NUL) {
            walker.decl(&mut end);
        }
        (end >= start && walker.gchar(end) != NUL).then_some(SurroundRange::Chars(
            (start.line, start.col),
            (end.line, end.col),
        ))
    }

    /// Select a text object in Visual mode. Repeating it extends the selection
    /// (`:h v_iw`), so the current Visual area and mode are inputs. `count`
    /// extends by that many objects. A failed search keeps what it reached,
    /// which for brackets, tags, quotes and paragraphs is usually nothing.
    pub fn select_text_object(&mut self, object: TextObject, count: usize) {
        if !self.mode.is_visual() {
            self.visual.anchor_line = self.cursor.line;
            self.visual.anchor_col = self.cursor.col;
            self.mode = Mode::Visual;
        }
        let mut walker =
            self.text_object_walker(Some((self.visual.anchor_line, self.visual.anchor_col)));
        let selected = walker.select(object, count);
        let (anchor, cursor, mode) = (walker.anchor, walker.cursor, walker.mode);
        if !selected {
            self.fail_command();
        }

        if let Some(anchor) = anchor {
            self.visual.anchor_line = anchor.line;
            self.visual.anchor_col = anchor.col;
        }
        self.cursor.line = cursor.line;
        self.cursor.col = cursor.col;
        self.mode = mode;
        self.reset_curswant_to_cursor();
        self.render_damage.mark_full();
        self.scroll_to_cursor();
    }
}
