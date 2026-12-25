//! Text objects, for operators and Visual mode, following Neovim.

mod block;
mod paragraph;
mod quote;
mod sentence;
mod tag;
mod walker;
mod word;

use walker::{Pos, Walker, is_blank};

use super::shift::Shift;
use super::{CaseOperator, Editor, Mode, RegisterContent};
use crate::input::{Operator, TextObject, TextObjectModifier, TextObjectType};

/// What an operator covers: `start..end`, or those whole lines.
struct Region {
    start: Pos,
    end: Pos,
    linewise: bool,
    /// The exclusive end was pulled back from column 0 (`:h exclusive-linewise`).
    end_adjusted: bool,
}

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
    fn text_object_walker(&self, anchor: Option<(usize, usize)>) -> Walker<'_> {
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

    /// The region an operator takes. When the object cannot be selected the
    /// cursor ends up where Vim's search left it.
    fn text_object_region(&mut self, object: TextObject, count: usize) -> Option<Region> {
        let mut walker = self.text_object_walker(None);
        if !walker.select(object, count) {
            let cursor = walker.cursor;
            self.cursor.line = cursor.line;
            self.cursor.col = cursor.col;
            self.clamp_cursor();
            return None;
        }

        // Vim's `adjust_cursor_col` after a text object.
        if walker.cursor.col > 0 && walker.gchar_cursor() == walker::NUL {
            walker.cursor.col -= 1;
        }
        let (mut start, mut end) = (walker.start, walker.cursor);
        if end < start {
            std::mem::swap(&mut start, &mut end);
        }
        let mut inclusive = walker.inclusive;
        let mut linewise = walker.linewise;
        let mut end_adjusted = false;
        if !walker.keep_end && !linewise && !inclusive && end.col == 0 && end.line > start.line {
            end_adjusted = true;
            end.line -= 1;
            if start.col <= walker.indent(start.line) {
                linewise = true;
            } else {
                end.col = walker.len(end.line);
                if end.col > 0 {
                    end.col -= 1;
                    inclusive = true;
                }
            }
        }
        if inclusive && end.col < walker.len(end.line) {
            end.col += 1;
        }
        Some(Region {
            start,
            end,
            linewise,
            end_adjusted,
        })
    }

    /// The last position inside `start..end`, or `None` if it is empty.
    fn region_last(&self, start: Pos, end: Pos) -> Option<(usize, usize)> {
        if end <= start {
            None
        } else if end.col > 0 {
            Some((end.line, end.col - 1))
        } else {
            Some((end.line - 1, self.buffer().line_len(end.line - 1)))
        }
    }

    fn move_to(&mut self, line: usize, col: usize) {
        self.cursor.line = line;
        self.cursor.col = col;
        self.clamp_cursor();
        self.scroll_to_cursor();
    }

    /// Run `d`, `c`, `y`, `>`, `<` or `=` over a text object.
    pub fn operate_text_object(
        &mut self,
        op: Operator,
        object: TextObject,
        count: usize,
        register: Option<char>,
    ) {
        // Vim's curswant, which linewise delete and shift go back to.
        let curswant = self.curswant();
        let Some(mut region) = self.text_object_region(object, count) else {
            return;
        };

        // `:h d-special`: deleting all but white space takes the whole lines.
        if op == Operator::Delete && !region.linewise && region.end.line > region.start.line {
            let white = |pos: Pos, after: bool| {
                self.buffer().line(pos.line).is_none_or(|line| {
                    let mut chars = line.chars().take(self.buffer().line_len(pos.line));
                    if after {
                        chars.skip(pos.col).all(is_blank)
                    } else {
                        chars.by_ref().take(pos.col).all(is_blank)
                    }
                })
            };
            region.linewise = white(region.end, true) && white(region.start, false);
        }

        let Region {
            start,
            end,
            linewise,
            end_adjusted,
        } = region;
        let lines = end.line - start.line + 1;

        match op {
            Operator::Indent => {
                self.shift_object_lines((start.line, start.col), end.line, Shift::Right)
            }
            Operator::Dedent => {
                self.shift_object_lines((start.line, start.col), end.line, Shift::Left)
            }
            Operator::AutoIndent => {
                self.auto_indent_lines(start.line, end.line);
                self.cursor.line = start.line;
                self.restore_curswant(curswant);
            }
            Operator::Delete if linewise => {
                self.cursor.line = start.line;
                self.cursor.col = 0;
                self.delete_line(lines, register);
                if end_adjusted {
                    let line = self.cursor.line;
                    let indent = self.text_object_walker(None).indent(line);
                    self.move_to(line, indent);
                } else {
                    self.restore_curswant(curswant);
                }
            }
            Operator::Change if linewise => {
                self.change_whole_lines(start.line, end.line, 0, register);
            }
            Operator::Yank if linewise => {
                self.cursor.line = start.line;
                self.yank_line(lines, register);
                self.move_to(start.line, start.col);
            }
            Operator::Delete => {
                if let Some(last) = self.region_last(start, end) {
                    self.cursor.line = start.line;
                    self.cursor.col = start.col;
                    self.delete_span((start.line, start.col), last, register);
                    self.registers.keep_unnamed_charwise(register);
                }
                self.move_to(start.line, start.col);
            }
            Operator::Change => {
                self.cursor.line = start.line;
                self.cursor.col = start.col;
                if let Some(last) = self.region_last(start, end) {
                    self.change_span((start.line, start.col), last, register);
                    self.registers.keep_unnamed_charwise(register);
                } else {
                    self.begin_change();
                    self.enter_insert_mode_at_change(start.line, start.col);
                }
            }
            Operator::Yank => {
                if let Some(last) = self.region_last(start, end) {
                    self.yank_span((start.line, start.col), last, register);
                    self.registers.keep_unnamed_charwise(register);
                } else {
                    self.registers
                        .yank(register, RegisterContent::Chars(String::new()));
                }
                self.move_to(start.line, start.col);
            }
        }
    }

    /// `gu`, `gU` or `g~` over a text object.
    pub fn case_text_object(&mut self, op: CaseOperator, object: TextObject, count: usize) {
        let Some(region) = self.text_object_region(object, count) else {
            return;
        };
        let (mut start, mut end) = (region.start, region.end);
        if region.linewise {
            start.col = 0;
            end.col = self.buffer().line_len(end.line);
        }
        if let Some((line, col)) = self.region_last(start, end) {
            self.transform_case(start.line, start.col, line, col, op);
        }
        self.move_to(start.line, start.col);
    }

    /// `gc` over a text object.
    pub fn toggle_comment_text_object(&mut self, object: TextObject, count: usize) {
        let Some(region) = self.text_object_region(object, count) else {
            return;
        };
        self.toggle_comment_lines(region.start.line, region.end.line);
        self.move_to(region.start.line, region.start.col);
    }

    /// The inclusive range `ys` surrounds. White space at the end of the
    /// object stays outside the pair, as in vim-surround.
    pub(super) fn surround_text_object_range(
        &self,
        object: TextObject,
        count: usize,
    ) -> Option<(usize, usize, usize, usize)> {
        let mut walker = self.text_object_walker(None);
        if !walker.select(object, count) {
            return None;
        }
        let (start, mut end) = (walker.start, walker.cursor);
        if walker.linewise {
            end.col = walker.len(end.line);
        } else if !walker.inclusive && walker.decl(&mut end) == -1 {
            return None;
        }
        while end > start && (is_blank(walker.gchar(end)) || walker.gchar(end) == walker::NUL) {
            walker.decl(&mut end);
        }
        (end >= start && walker.gchar(end) != walker::NUL)
            .then_some((start.line, start.col, end.line, end.col))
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
        walker.select(object, count);
        let (anchor, cursor, mode) = (walker.anchor, walker.cursor, walker.mode);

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
