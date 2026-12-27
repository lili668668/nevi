//! Vim's text cursor and the word and sentence motions the text objects are
//! built on, ported from Neovim's textobject.c.

use crate::editor::ClosedFolds;
use crate::editor::{Buffer, Mode};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Pos {
    pub line: usize,
    pub col: usize,
}

/// What Vim reads just past the last character of a line.
pub(crate) const NUL: char = '\0';

pub(crate) fn is_blank(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// Neovim's `utf_class` with the default `iskeyword`: 0 is white space, 1 is
/// punctuation, anything higher is one kind of word.
pub(crate) fn char_class(c: char) -> u32 {
    match c {
        ' ' | '\t' | NUL | '\u{a0}' => 0,
        _ if (c as u32) < 0x100 => {
            let word = c.is_ascii_alphanumeric() || matches!(c, '_' | 'µ' | '\u{c0}'..='\u{ff}');
            if word { 2 } else { 1 }
        }
        _ => match c as u32 {
            0x1680 | 0x2000..=0x200b | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 => 0,
            0x200c..=0x206f
            | 0x20a0..=0x27ff
            | 0x2900..=0x2998
            | 0x29d8..=0x29db
            | 0x29fc..=0x29fd
            | 0x2e00..=0x2e7f
            | 0x3001..=0x3020
            | 0x3030
            | 0x303d
            | 0xfd3e..=0xfd3f
            | 0xfe30..=0xfe6b
            | 0xff00..=0xff0f
            | 0xff1a..=0xff20
            | 0xff3b..=0xff40
            | 0xff5b..=0xff65
            | 0x1d000..=0x1d24f
            | 0x1d400..=0x1d7ff => 1,
            0x1f000..=0x1faff => 3,
            code @ (0x2070 | 0x2080 | 0x2800 | 0x3040 | 0x30a0 | 0x4e00 | 0xac00) => code,
            0x2071..=0x207f => 0x2070,
            0x2081..=0x2094 => 0x2080,
            0x2801..=0x28ff => 0x2800,
            0x3041..=0x309f => 0x3040,
            0x30a1..=0x30ff => 0x30a0,
            0x3300..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x2fa1f => 0x4e00,
            0xac01..=0xd7a3 => 0xac00,
            _ => 2,
        },
    }
}

/// Vim's `startPS`, for a line whose characters `at` gives. `first` is what a
/// boundary line starts with: NUL for a paragraph, `{` or `}` for a section,
/// which only counts 'sections' macros. `also_close` adds lines starting with
/// `}`.
pub(crate) fn opens_block(at: impl Fn(usize) -> char, first: char, also_close: bool) -> bool {
    const MACROS: [&str; 2] = ["SHNHH HUnhsh", "IPLPPPQPP TPHPLIPpLpItpplpipbp"];
    match at(0) {
        start if start == first || start == '\u{c}' => true,
        '}' if also_close => true,
        '.' => {
            let sets = if first == NUL { MACROS.len() } else { 1 };
            let (first, second) = (at(1), at(2));
            MACROS.iter().take(sets).any(|set| {
                set.as_bytes().chunks(2).any(|pair| {
                    let a = pair[0] as char;
                    let b = pair.get(1).map_or(NUL, |b| *b as char);
                    (a == first || (a == ' ' && (first == NUL || first == ' ')))
                        && (b == second
                            || ((b == NUL || b == ' ')
                                && (first == NUL || second == NUL || second == ' ')))
                })
            })
        }
        _ => false,
    }
}

pub(crate) struct Walker<'a> {
    pub buf: &'a Buffer,
    pub cursor: Pos,
    /// Vim's `VIsual`, the other end of the selection; `None` after an operator.
    pub anchor: Option<Pos>,
    pub mode: Mode,
    /// Operator-pending result: the region runs from `start` to `cursor`.
    pub start: Pos,
    pub inclusive: bool,
    pub linewise: bool,
    /// Vim's `CA_NO_ADJ_OP_END`: an exclusive end stays in column 0.
    pub keep_end: bool,
    /// The closed folds that word and paragraph motions step over.
    pub folds: ClosedFolds,
}

impl<'a> Walker<'a> {
    pub fn new(buf: &'a Buffer, cursor: Pos, anchor: Option<Pos>, mode: Mode) -> Self {
        Self {
            buf,
            cursor,
            anchor,
            mode,
            start: cursor,
            inclusive: false,
            linewise: false,
            keep_end: false,
            folds: ClosedFolds::default(),
        }
    }

    pub fn line_count(&self) -> usize {
        self.buf.addressable_line_count()
    }

    /// The characters on `line`, without its line break.
    pub fn len(&self, line: usize) -> usize {
        self.buf.line_len(line)
    }

    /// The line without its line break, read into `into`.
    pub fn read_line(&self, line: usize, into: &mut Vec<char>) {
        into.clear();
        for chunk in self.buf.line(line).iter().flat_map(|text| text.chunks()) {
            into.extend(chunk.chars());
        }
        if into.last() == Some(&'\n') {
            into.pop();
        }
    }

    /// Whether any of the `wanted` ASCII bytes is on `line`, so a long search
    /// can pass over the other lines without reading them.
    pub fn line_has_any(&self, line: usize, wanted: &[u8]) -> bool {
        self.buf.line(line).is_some_and(|text| {
            text.chunks()
                .any(|chunk| chunk.bytes().any(|byte| wanted.contains(&byte)))
        })
    }

    pub fn gchar(&self, pos: Pos) -> char {
        match self.buf.line(pos.line) {
            Some(line) if pos.col < line.len_chars() => match line.char(pos.col) {
                '\n' => NUL,
                c => c,
            },
            _ => NUL,
        }
    }

    pub fn gchar_cursor(&self) -> char {
        self.gchar(self.cursor)
    }

    /// Vim's `inc`, a character at a time: -1 at the end of the buffer, 1 on reaching the next line,
    /// 2 on reaching the end of the line, else 0.
    pub fn inc(&self, pos: &mut Pos) -> i32 {
        let len = self.len(pos.line);
        if pos.col < len {
            pos.col = self.buf.char_end(pos.line, pos.col);
            if pos.col < len { 0 } else { 2 }
        } else if pos.line + 1 < self.line_count() {
            pos.line += 1;
            pos.col = 0;
            1
        } else {
            -1
        }
    }

    /// `inc` that does not stop past the end of a non-empty line.
    pub fn incl(&self, pos: &mut Pos) -> i32 {
        let mut r = self.inc(pos);
        if r >= 1 && pos.col > 0 {
            r = self.inc(pos);
        }
        r
    }

    pub fn dec(&self, pos: &mut Pos) -> i32 {
        if pos.col > 0 {
            pos.col = self.buf.col_backward(pos.line, pos.col, 1);
            0
        } else if pos.line > 0 {
            pos.line -= 1;
            pos.col = self.len(pos.line);
            1
        } else {
            -1
        }
    }

    pub fn decl(&self, pos: &mut Pos) -> i32 {
        let mut r = self.dec(pos);
        if r == 1 && pos.col > 0 {
            r = self.dec(pos);
        }
        r
    }

    fn step(&mut self, f: fn(&Self, &mut Pos) -> i32) -> i32 {
        let mut pos = self.cursor;
        let r = f(self, &mut pos);
        self.cursor = pos;
        r
    }

    pub fn inc_cursor(&mut self) -> i32 {
        self.step(Self::inc)
    }

    pub fn incl_cursor(&mut self) -> i32 {
        self.step(Self::incl)
    }

    pub fn dec_cursor(&mut self) -> i32 {
        self.step(Self::dec)
    }

    pub fn decl_cursor(&mut self) -> i32 {
        self.step(Self::decl)
    }

    pub fn oneleft(&mut self) -> bool {
        if self.cursor.col == 0 {
            return false;
        }
        self.cursor.col = self.buf.col_backward(self.cursor.line, self.cursor.col, 1);
        true
    }

    pub fn indent(&self, line: usize) -> usize {
        self.buf
            .line(line)
            .map_or(0, |l| l.chars().take_while(|c| is_blank(*c)).count())
    }

    /// Whether the cursor is in the indent, `extra` columns short of its end.
    pub fn inindent(&self, extra: usize) -> bool {
        self.indent(self.cursor.line) >= self.cursor.col + extra
    }

    pub fn line_is_white(&self, line: usize) -> bool {
        self.indent(line) >= self.len(line)
    }

    /// Vim's `startPS` for a paragraph: an empty line, a form feed, or an
    /// nroff macro from the default 'paragraphs' and 'sections'.
    pub fn starts_paragraph(&self, line: usize) -> bool {
        self.starts_block(line, NUL, false)
    }

    /// [`opens_block`] for `line`.
    pub fn starts_block(&self, line: usize, first: char, also_close: bool) -> bool {
        opens_block(|col| self.gchar(Pos { line, col }), first, also_close)
    }

    pub fn class(&self, big: bool) -> u32 {
        match char_class(self.gchar_cursor()) {
            0 => 0,
            _ if big => 1,
            class => class,
        }
    }

    pub fn back_in_line(&mut self, big: bool) {
        let class = self.class(big);
        while self.cursor.col > 0 {
            self.dec_cursor();
            if self.class(big) != class {
                self.inc_cursor();
                break;
            }
        }
    }

    /// Neovim's `fwd_word` (`w`). With `stop_at_line_end`, as for an operator,
    /// the last word of the count does not go past the end of its line. False
    /// when the buffer ends first.
    pub fn fwd_word(&mut self, big: bool, count: usize, stop_at_line_end: bool) -> bool {
        for remaining in (0..count).rev() {
            self.leave_fold_forward();
            let class = self.class(big);
            let last_line = self.cursor.line + 1 == self.line_count();
            let stops = stop_at_line_end && remaining == 0;
            let mut i = self.inc_cursor();
            if i == -1 || (i >= 1 && last_line) {
                return false;
            }
            if i >= 1 && stops {
                return true;
            }
            if class != 0 {
                while self.class(big) == class {
                    i = self.inc_cursor();
                    if i == -1 || (i >= 1 && stops) {
                        return true;
                    }
                }
            }
            while self.class(big) == 0 && !self.on_empty_line() {
                i = self.inc_cursor();
                if i == -1 || (i >= 1 && stops) {
                    return true;
                }
            }
        }
        true
    }

    /// Neovim's `bck_word` (`b`). With `stop`, a cursor already at the start
    /// of a word uses up the first count where it is.
    pub fn bck_word(&mut self, big: bool, count: usize, mut stop: bool) -> bool {
        for _ in 0..count {
            if let Some((first, _)) = self.folds.containing(self.cursor.line) {
                self.cursor = Pos {
                    line: first,
                    col: 0,
                };
            }
            let class = self.class(big);
            if self.dec_cursor() == -1 {
                return false;
            }
            if !stop || class == self.class(big) || class == 0 {
                while self.class(big) == 0 && !self.on_empty_line() {
                    if self.dec_cursor() == -1 {
                        return true;
                    }
                }
                if !self.on_empty_line() {
                    let class = self.class(big);
                    while self.class(big) == class {
                        if self.dec_cursor() == -1 {
                            return true;
                        }
                    }
                    self.inc_cursor();
                }
            } else {
                self.inc_cursor();
            }
            stop = false;
        }
        true
    }

    /// Neovim's `end_word` (`e`). With `stop`, a cursor already at the end of
    /// a word uses up the first count where it is; `stop_on_empty` is for text
    /// objects.
    pub fn end_word(
        &mut self,
        big: bool,
        count: usize,
        mut stop: bool,
        stop_on_empty: bool,
    ) -> bool {
        for _ in 0..count {
            self.leave_fold_forward();
            let class = self.class(big);
            if self.inc_cursor() == -1 {
                return false;
            }
            let mut on_empty_stop = false;
            if self.class(big) == class && class != 0 {
                while self.class(big) == class {
                    if self.inc_cursor() == -1 {
                        return false;
                    }
                }
            } else if !stop || class == 0 {
                while self.class(big) == 0 {
                    if stop_on_empty && self.on_empty_line() {
                        on_empty_stop = true;
                        break;
                    }
                    if self.inc_cursor() == -1 {
                        return false;
                    }
                }
                if !on_empty_stop {
                    let class = self.class(big);
                    while self.class(big) == class {
                        if self.inc_cursor() == -1 {
                            return false;
                        }
                    }
                }
            }
            if !on_empty_stop {
                self.dec_cursor();
            }
            stop = false;
        }
        true
    }

    /// Neovim's `bckend_word` (`ge`). With `stop_at_line_start`, as for text
    /// objects, it does not leave the line.
    pub fn bckend_word(&mut self, big: bool, count: usize, stop_at_line_start: bool) -> bool {
        for _ in 0..count {
            let class = self.class(big);
            let mut i = self.dec_cursor();
            if i == -1 {
                return false;
            }
            if stop_at_line_start && i == 1 {
                return true;
            }
            if class != 0 {
                while self.class(big) == class {
                    i = self.dec_cursor();
                    if i == -1 || (stop_at_line_start && i == 1) {
                        return true;
                    }
                }
            }
            while self.class(big) == 0 && !self.on_empty_line() {
                i = self.dec_cursor();
                if i == -1 || (stop_at_line_start && i == 1) {
                    return true;
                }
            }
        }
        true
    }

    /// A word motion out of a closed fold starts at its last character.
    fn leave_fold_forward(&mut self) {
        if let Some((_, last)) = self.folds.containing(self.cursor.line) {
            self.cursor = Pos {
                line: last,
                col: self.buf.last_char_col(last),
            };
        }
    }

    fn on_empty_line(&self) -> bool {
        self.cursor.col == 0 && self.len(self.cursor.line) == 0
    }

    /// Vim's `findsent`: move `count` sentence starts. The cursor stays put
    /// when the buffer ends before the count does.
    pub fn findsent(&mut self, forward: bool, mut count: usize) -> bool {
        const CLOSERS: [char; 4] = [')', ']', '"', '\''];
        let step: fn(&Self, &mut Pos) -> i32 = if forward { Self::incl } else { Self::decl };
        let is_end = |c: char| matches!(c, '.' | '!' | '?');
        let is_punct = |c: char| is_end(c) || CLOSERS.contains(&c);
        let mut pos = self.cursor;
        let mut noskip = false;

        while count > 0 {
            count -= 1;
            let previous = pos;

            'search: {
                if self.gchar(pos) == NUL {
                    while step(self, &mut pos) != -1 && self.gchar(pos) == NUL {}
                    if forward {
                        break 'search;
                    }
                } else if forward && pos.col == 0 && self.starts_paragraph(pos.line) {
                    if pos.line + 1 == self.line_count() {
                        return false;
                    }
                    pos.line += 1;
                    break 'search;
                } else if !forward {
                    self.decl(&mut pos);
                }

                let mut found_dot = false;
                loop {
                    let c = self.gchar(pos);
                    if !is_blank(c) && !is_punct(c) {
                        break;
                    }
                    let mut before = pos;
                    if self.decl(&mut before) == -1 || (self.len(before.line) == 0 && forward) {
                        break;
                    }
                    if found_dot {
                        break;
                    }
                    if is_end(c) {
                        found_dot = true;
                    }
                    if CLOSERS.contains(&c) && !is_punct(self.gchar(before)) {
                        break;
                    }
                    self.decl(&mut pos);
                }

                let start_line = pos.line;
                loop {
                    let c = self.gchar(pos);
                    if c == NUL || (pos.col == 0 && self.starts_paragraph(pos.line)) {
                        if !forward && pos.line != start_line {
                            pos.line += 1;
                        }
                        break;
                    }
                    if is_end(c) {
                        let mut after = pos;
                        let mut eof = false;
                        loop {
                            if self.inc(&mut after) == -1 {
                                eof = true;
                                break;
                            }
                            if !CLOSERS.contains(&self.gchar(after)) {
                                break;
                            }
                        }
                        let c = self.gchar(after);
                        if eof || is_blank(c) || c == NUL {
                            pos = after;
                            if self.gchar(pos) == NUL {
                                self.inc(&mut pos);
                            }
                            break;
                        }
                    }
                    if step(self, &mut pos) == -1 {
                        if count > 0 {
                            return false;
                        }
                        noskip = true;
                        break;
                    }
                }
            }

            while !noskip && is_blank(self.gchar(pos)) {
                if self.incl(&mut pos) == -1 {
                    break;
                }
            }
            if previous == pos {
                if step(self, &mut pos) == -1 {
                    if count > 0 {
                        return false;
                    }
                    break;
                }
                count += 1;
            }
        }

        self.cursor = pos;
        true
    }
}
