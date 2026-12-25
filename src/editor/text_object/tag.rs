//! `it` and `at`. Tags are read outwards from the cursor, so a large buffer is
//! only scanned as far as the answer lies.

use std::collections::HashMap;

use super::walker::{Pos, Walker, is_blank};
use crate::editor::{Buffer, Mode};

struct Tag {
    /// The `<`.
    at: Pos,
    closing: bool,
    /// Index into `Tags::names`.
    name: usize,
    /// Matches the pattern Vim uses for a nested tag of the same name.
    nests: bool,
}

/// What a search knows about the tags of one name.
#[derive(Default)]
struct Name {
    /// Closing tags behind the search that have not met their opening tag.
    pending: Vec<Pos>,
    /// Nesting opening tags behind the search still open where it began.
    open: usize,
    /// Nesting opening tags ahead that are not closed yet.
    depth: usize,
    /// Closing tags ahead that close something opened before the search began.
    closers: Vec<Pos>,
}

/// The tags of one search, split where it started. Both sides only ever move
/// away from there, so each line is read once however many tags are tried.
struct Tags<'a> {
    lines: Walker<'a>,
    before: Side,
    after: Side,
    names: Vec<Name>,
    /// Tag names are matched ignoring case, so they are kept lowercased.
    ids: HashMap<String, usize>,
    lowercased: String,
    /// Where the last search for a `>` started, and what it found.
    bracket: Option<(Pos, Option<bool>)>,
}

struct Side {
    line: usize,
    col: usize,
    chars: Vec<char>,
}

impl<'a> Tags<'a> {
    fn new(buf: &'a Buffer, from: Pos) -> Self {
        let lines = Walker::new(buf, from, None, Mode::Normal);
        let side = || {
            let mut chars = Vec::new();
            lines.read_line(from.line, &mut chars);
            Side {
                line: from.line,
                col: from.col.min(chars.len()),
                chars,
            }
        };
        Self {
            before: side(),
            after: side(),
            lines,
            names: Vec::new(),
            ids: HashMap::new(),
            lowercased: String::new(),
            bracket: None,
        }
    }

    /// The `count`th unclosed opening tag further out, and its closing tag.
    fn enclosing(&mut self, count: usize) -> Option<(Pos, Option<Pos>)> {
        let mut found = None;
        for _ in 0..count {
            let mut level = 1usize;
            while level > 0 {
                let tag = self.previous()?;
                let name = &mut self.names[tag.name];
                if tag.closing {
                    level += 1;
                    name.pending.push(tag.at);
                    continue;
                }
                level -= 1;
                let open = name.open;
                let closer = name.pending.last().copied();
                if tag.nests && name.pending.pop().is_none() {
                    name.open += 1;
                }
                if level == 0 {
                    found = Some((tag, closer, open));
                }
            }
        }
        let (tag, closer, open) = found?;
        let closer = closer.or_else(|| self.closer_ahead(tag.name, open));
        Some((tag.at, closer))
    }

    /// The closing tag ahead that is left over after `skip` others.
    fn closer_ahead(&mut self, name: usize, skip: usize) -> Option<Pos> {
        loop {
            if let Some(&at) = self.names[name].closers.get(skip) {
                return Some(at);
            }
            let tag = self.next()?;
            let name = &mut self.names[tag.name];
            if tag.closing {
                if name.depth > 0 {
                    name.depth -= 1;
                } else {
                    name.closers.push(tag.at);
                }
            } else if tag.nests {
                name.depth += 1;
            }
        }
    }

    fn intern(&mut self, name: &[char]) -> usize {
        self.lowercased.clear();
        self.lowercased
            .extend(name.iter().flat_map(|c| c.to_lowercase()));
        if let Some(&id) = self.ids.get(&self.lowercased) {
            return id;
        }
        let id = self.names.len();
        self.ids.insert(self.lowercased.clone(), id);
        self.names.push(Name::default());
        id
    }

    fn previous(&mut self) -> Option<Tag> {
        loop {
            while self.before.col > 0 {
                self.before.col -= 1;
                let (line, col) = (self.before.line, self.before.col);
                if self.before.chars[col] == '<' {
                    let chars = std::mem::take(&mut self.before.chars);
                    let tag = self.parse(&chars, Pos { line, col });
                    self.before.chars = chars;
                    if tag.is_some() {
                        return tag;
                    }
                }
            }
            self.before.line = self.before.line.checked_sub(1)?;
            while !self.lines.line_has_any(self.before.line, b"<") {
                self.before.line = self.before.line.checked_sub(1)?;
            }
            self.lines
                .read_line(self.before.line, &mut self.before.chars);
            self.before.col = self.before.chars.len();
        }
    }

    fn next(&mut self) -> Option<Tag> {
        loop {
            while self.after.col < self.after.chars.len() {
                let (line, col) = (self.after.line, self.after.col);
                self.after.col += 1;
                if self.after.chars[col] == '<' {
                    let chars = std::mem::take(&mut self.after.chars);
                    let tag = self.parse(&chars, Pos { line, col });
                    self.after.chars = chars;
                    if tag.is_some() {
                        return tag;
                    }
                }
            }
            self.after.line += 1;
            while self.after.line < self.lines.line_count()
                && !self.lines.line_has_any(self.after.line, b"<")
            {
                self.after.line += 1;
            }
            if self.after.line >= self.lines.line_count() {
                return None;
            }
            self.lines.read_line(self.after.line, &mut self.after.chars);
            self.after.col = 0;
        }
    }

    /// The tag starting at the `<` at `at`, on the line `chars`.
    fn parse(&mut self, chars: &[char], at: Pos) -> Option<Tag> {
        if chars.get(at.col + 1) == Some(&'/') {
            let body = &chars[at.col + 2..];
            let len = body.iter().position(|&c| c == '>')?;
            return Some(Tag {
                at,
                closing: true,
                name: self.intern(&body[..len]),
                nests: false,
            });
        }
        let len = chars[at.col + 1..]
            .iter()
            .take_while(|&&c| !is_blank(c) && !matches!(c, '>' | '/' | '!'))
            .count();
        if len == 0 {
            return None;
        }
        let end = at.col + 1 + len;
        let next = chars.get(end).copied();
        let closed = match next {
            Some('>') => true,
            Some(' ' | '\t') => self.has_unslashed_bracket(Pos {
                line: at.line,
                col: end + 1,
            }),
            None => self.has_unslashed_bracket(Pos {
                line: at.line + 1,
                col: 0,
            }),
            _ => false,
        };
        if !closed && next.is_some() {
            return None;
        }
        let word = chars[end - 1].is_alphanumeric() || chars[end - 1] == '_';
        Some(Tag {
            at,
            closing: false,
            name: self.intern(&chars[at.col + 1..end]),
            nests: closed && word,
        })
    }

    /// Whether the next `>` from `from` on is there and not part of `/>`.
    fn has_unslashed_bracket(&mut self, from: Pos) -> bool {
        let mut pos = from;
        let mut chars = Vec::new();
        let found = loop {
            if pos.line >= self.lines.line_count() {
                break None;
            }
            self.lines.read_line(pos.line, &mut chars);
            // Stop where the previous search began; the answer is the same.
            let known = self
                .bracket
                .filter(|(since, _)| since.line == pos.line && pos.col <= since.col);
            let until = known.map_or(chars.len(), |(since, _)| since.col.min(chars.len()));
            if let Some(col) = (pos.col..until).find(|&col| chars[col] == '>') {
                break Some(col == 0 || chars[col - 1] != '/');
            }
            if let Some((_, found)) = known {
                break found;
            }
            pos = Pos {
                line: pos.line + 1,
                col: 0,
            };
        };
        self.bracket = Some((from, found));
        found == Some(true)
    }
}

impl Walker<'_> {
    /// Whether the cursor is on an opening tag, or with `closing` on a closing one.
    fn in_html_tag(&self, closing: bool) -> bool {
        let line = self.cursor.line;
        let at = |col| self.gchar(Pos { line, col });
        let mut col = self.cursor.col;
        while col > 0 {
            if at(col) == '<' {
                break;
            }
            col -= 1;
            if at(col) == '>' {
                break;
            }
        }
        if at(col) != '<' {
            return false;
        }
        if closing {
            return at(col + 1) == '/';
        }
        if at(col + 1) == '/' {
            return false;
        }
        let mut pos = Pos { line, col: col + 1 };
        let mut last = '<';
        loop {
            if self.inc(&mut pos) < 0 {
                return false;
            }
            let c = self.gchar(pos);
            if c == '>' {
                return last != '/';
            }
            last = c;
        }
    }

    /// `it` and `at` (Neovim's `current_tagblock`).
    pub(super) fn current_tagblock(&mut self, count_arg: usize, include: bool) -> bool {
        let mut count = count_arg;
        let mut include_tags = include;
        let old_pos = self.cursor;
        let mut old_start = self.cursor;
        let mut old_end = self.cursor;
        let visual = self.anchor.is_some();
        if !visual {
            let mut pos = old_end;
            self.decl(&mut pos);
            old_end = pos;
        }

        match self.anchor {
            Some(anchor) if anchor < self.cursor => {
                old_start = anchor;
                self.cursor = anchor;
            }
            Some(anchor) if anchor > self.cursor => old_end = anchor,
            _ => {
                while self.inindent(1) {
                    if self.inc_cursor() != 0 {
                        break;
                    }
                }
                if self.in_html_tag(false) {
                    while self.gchar_cursor() != '>' {
                        if self.inc_cursor() < 0 {
                            break;
                        }
                    }
                } else if self.in_html_tag(true) {
                    while self.gchar_cursor() != '<' {
                        if self.dec_cursor() < 0 {
                            break;
                        }
                    }
                    self.dec_cursor();
                    old_end = self.cursor;
                }
            }
        }

        loop {
            let mut tags = Tags::new(self.buf, self.cursor);
            let (start, end_at) = loop {
                let Some((start, end)) = tags.enclosing(count) else {
                    self.cursor = old_pos;
                    return false;
                };
                match end {
                    Some(end) if end >= old_end => break (start, end),
                    // Unclosed, or closed before the area: look further out.
                    _ => count = 1,
                }
            };

            self.cursor = end_at;
            let mut inclusive = true;
            if include_tags {
                while self.gchar_cursor() != '>' {
                    if self.inc_cursor() < 0 {
                        break;
                    }
                }
            } else if self.gchar_cursor() == '<' {
                if !visual && self.cursor.col == 0 {
                    inclusive = false;
                } else {
                    self.dec_cursor();
                }
            }
            let end = self.cursor;
            let mut start = start;

            if !include_tags {
                let mut quoted = false;
                self.cursor = start;
                while self.inc_cursor() >= 0 {
                    match self.gchar_cursor() {
                        '>' if !quoted => {
                            self.inc_cursor();
                            start = self.cursor;
                            break;
                        }
                        '"' | '\'' => quoted = !quoted,
                        _ => {}
                    }
                }
                self.cursor = end;
                // Already exactly the inner text: take the tags too.
                if visual && start == old_start && end == old_end {
                    include_tags = true;
                    self.cursor = old_start;
                    count = count_arg;
                    continue;
                }
            }

            if visual {
                if end < start {
                    self.cursor = start;
                }
                self.anchor = Some(start);
                self.mode = Mode::Visual;
            } else {
                self.start = start;
                self.keep_end = true;
                if end < start {
                    self.cursor = start;
                    self.inclusive = false;
                } else {
                    self.inclusive = inclusive;
                }
            }
            return true;
        }
    }
}
