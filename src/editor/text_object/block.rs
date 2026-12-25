use super::walker::{NUL, Pos, Walker};
use crate::editor::Mode;

impl Walker<'_> {
    /// Vim's `findmatch`: the nearest unmatched `target` strictly before or
    /// after `from`, skipping backslash-escaped brackets. `smart` is the default
    /// 'cpoptions' without "%", where brackets inside quotes do not count.
    fn find_unmatched(
        &self,
        from: Pos,
        target: char,
        nest: char,
        forward: bool,
        smart: bool,
    ) -> Option<Pos> {
        let escaped = |chars: &[char], col: usize| {
            chars[..col]
                .iter()
                .rev()
                .take_while(|&&c| c == '\\')
                .count()
                % 2
                == 1
        };
        let Pos { mut line, mut col } = from;
        let mut chars = Vec::new();
        self.read_line(line, &mut chars);
        let mut previous = Vec::new();
        // Whether quotes pair up on the current line; unknown until counted.
        let mut paired_quotes = None;
        let mut in_quote = false;
        let mut started_in_quote = None;
        let mut depth = 0usize;
        // Lines without any of these cannot change the outcome.
        let wanted = [target as u8, nest as u8, b'"', b'\'', b'\\'];
        loop {
            if !forward {
                if col > 0 {
                    col -= 1;
                } else {
                    line = line.checked_sub(1)?;
                    while !self.line_has_any(line, &wanted) {
                        line = line.checked_sub(1)?;
                        (in_quote, started_in_quote) = (false, Some(false));
                    }
                    self.read_line(line, &mut chars);
                    col = chars.len();
                    paired_quotes = None;
                }
            } else if col < chars.len() {
                col += 1;
            } else {
                line += 1;
                while line < self.line_count() && !self.line_has_any(line, &wanted) {
                    line += 1;
                    (in_quote, started_in_quote) = (false, Some(false));
                }
                if line >= self.line_count() {
                    return None;
                }
                self.read_line(line, &mut chars);
                col = 0;
                paired_quotes = None;
            }

            let at = |i: usize| chars.get(i).copied().unwrap_or(NUL);
            if smart && paired_quotes.is_none() {
                let start = col + usize::from(!forward);
                let mut quotes = 0;
                let mut outside_at_start = true;
                let mut i = 0;
                while i < chars.len() {
                    if i == start {
                        outside_at_start = quotes % 2 == 0;
                    }
                    if chars[i] == '"' && !(i > 0 && chars[i - 1] == '\'' && at(i + 1) == '\'') {
                        quotes += 1;
                    }
                    i += if chars[i] == '\\' { 2 } else { 1 };
                }
                let mut paired = quotes % 2 == 0;
                if !paired {
                    // A string continued over lines with a trailing backslash.
                    in_quote = false;
                    if chars.last() == Some(&'\\') {
                        paired = true;
                        if started_in_quote.is_none() {
                            in_quote = true;
                            started_in_quote = Some(true);
                        } else if !forward {
                            in_quote = true;
                        }
                    }
                    previous.clear();
                    if line > 0 {
                        self.read_line(line - 1, &mut previous);
                    }
                    if previous.last() == Some(&'\\') {
                        paired = true;
                        if started_in_quote.is_none() {
                            in_quote = outside_at_start;
                            if in_quote {
                                started_in_quote = Some(true);
                            }
                        } else if forward {
                            in_quote = true;
                        }
                    }
                }
                paired_quotes = Some(paired);
            }
            started_in_quote.get_or_insert(false);

            match at(col) {
                NUL => {
                    if col == 0 || chars[col - 1] != '\\' {
                        in_quote = false;
                        started_in_quote = Some(false);
                    }
                }
                '"' => {
                    if paired_quotes == Some(true) && !escaped(&chars, col) {
                        in_quote = !in_quote;
                        started_in_quote = Some(false);
                    }
                }
                // Step over a character literal such as '('.
                '\'' if smart => {
                    if forward {
                        if at(col + 1) == '\\' && at(col + 2) != NUL && at(col + 3) == '\'' {
                            col += 3;
                        } else if at(col + 1) != NUL && at(col + 2) == '\'' {
                            col += 2;
                        }
                    } else if col > 1 && at(col - 2) == '\'' {
                        col -= 2;
                    } else if col > 2 && at(col - 2) == '\\' && at(col - 3) == '\'' {
                        col -= 3;
                    }
                }
                c if (c == target || c == nest)
                    && (!in_quote || started_in_quote == Some(true))
                    && !escaped(&chars, col) =>
                {
                    if c == nest {
                        depth += 1;
                    } else if depth == 0 {
                        return Some(Pos { line, col });
                    } else {
                        depth -= 1;
                    }
                }
                _ => {}
            }
        }
    }

    /// `i(`, `a{` and the other bracket objects (Neovim's `current_block`).
    pub(super) fn current_block(
        &mut self,
        count: usize,
        include: bool,
        what: char,
        other: char,
    ) -> bool {
        let old_pos = self.cursor;
        let mut old_start = self.cursor;
        let mut old_end = self.cursor;
        let visual = self.anchor.is_some();

        match self.anchor {
            Some(anchor) if anchor < self.cursor => {
                old_start = anchor;
                self.cursor = anchor;
            }
            Some(anchor) if anchor > self.cursor => old_end = anchor,
            _ => {
                if what == '{' {
                    while self.inindent(1) {
                        if self.inc_cursor() != 0 {
                            break;
                        }
                    }
                }
                if self.gchar_cursor() == what {
                    self.cursor.col += 1;
                }
            }
        }

        // Inside a block, walk outwards; otherwise seek the next one forward.
        let forward = self
            .find_unmatched(self.cursor, what, other, false, false)
            .is_none();
        for _ in 0..count {
            match self.find_unmatched(self.cursor, what, other, forward, false) {
                Some(pos) => self.cursor = pos,
                None => {
                    self.cursor = old_pos;
                    return false;
                }
            }
        }
        let mut start = self.cursor;
        let Some(mut end) = self.find_unmatched(start, other, what, true, true) else {
            self.cursor = old_pos;
            return false;
        };
        self.cursor = end;

        let mut at_line_start = false;
        if !include {
            loop {
                self.incl(&mut start);
                at_line_start = self.cursor.col == 0;
                self.decl_cursor();
                // A closing bracket preceded only by indent leaves the indent out.
                while self.inindent(1) {
                    at_line_start = true;
                    if self.decl_cursor() != 0 {
                        break;
                    }
                }
                if visual && start == end {
                    self.cursor = old_pos;
                    return false;
                }
                // Visual mode: an area no bigger than the selection means the next
                // enclosing block.
                if !(visual && start >= old_start && old_end >= self.cursor && start != self.cursor)
                {
                    break;
                }
                self.cursor = old_start;
                self.decl_cursor();
                let Some(open) = self.find_unmatched(self.cursor, what, other, false, true) else {
                    self.cursor = old_pos;
                    return false;
                };
                start = open;
                let Some(close) = self.find_unmatched(open, other, what, true, true) else {
                    self.cursor = old_pos;
                    return false;
                };
                end = close;
                self.cursor = close;
            }
        }

        if visual {
            if at_line_start && self.gchar_cursor() != NUL {
                self.inc_cursor();
            }
            self.anchor = Some(start);
            self.mode = Mode::Visual;
        } else {
            self.start = start;
            self.inclusive = false;
            if at_line_start {
                self.incl_cursor();
            } else if start <= self.cursor {
                self.inclusive = true;
            } else {
                self.cursor = start;
            }
        }
        true
    }
}
