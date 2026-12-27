use super::walker::{NUL, Walker, is_blank};
use crate::editor::Mode;

struct Line(Vec<char>);

impl Line {
    fn at(&self, col: usize) -> char {
        self.0.get(col).copied().unwrap_or(NUL)
    }

    /// The next `quote` at or after `col`; with `escape`, one behind a
    /// backslash does not count ('quoteescape').
    fn next(&self, mut col: usize, quote: char, escape: bool) -> Option<usize> {
        while col < self.0.len() {
            if escape && self.0[col] == '\\' {
                col += 1;
            } else if self.0[col] == quote {
                return Some(col);
            }
            col += 1;
        }
        None
    }

    /// The previous `quote` before `col`, or wherever the search stopped.
    fn prev(&self, mut col: usize, quote: char, escape: bool) -> usize {
        while col > 0 {
            col -= 1;
            let mut backslashes = 0;
            while escape && col > backslashes && self.0[col - backslashes - 1] == '\\' {
                backslashes += 1;
            }
            if backslashes % 2 == 1 {
                col -= backslashes;
            } else if self.at(col) == quote {
                break;
            }
        }
        col
    }
}

impl Walker<'_> {
    /// `i"`, `a'` and friends (Neovim's `current_quote`).
    pub(super) fn current_quote(&mut self, count: usize, include: bool, quote: char) -> bool {
        if self.anchor.is_some_and(|a| a.line != self.cursor.line) {
            return false;
        }
        let line = Line(
            self.buf
                .line(self.cursor.line)
                .map(|l| l.chars().take(self.len(self.cursor.line)).collect())
                .unwrap_or_default(),
        );
        let cursor = self.cursor.col;
        // The other end of a Visual area larger than one character.
        let other = self.anchor.map(|a| a.col).filter(|&col| col != cursor);
        let before_cursor = other.is_some_and(|col| col < cursor);
        let mut inside_quotes = false;
        let mut selected_quote = false;

        if let Some(other) = other {
            let (from, to) = (other.min(cursor), other.max(cursor));
            let after = self.buf.char_end(self.cursor.line, to);
            inside_quotes = from > 0 && line.at(from - 1) == quote && line.at(after) == quote;
            selected_quote = (from..=to).any(|col| line.at(col) == quote);
        }

        let found = if other.is_some() && line.at(cursor) == quote {
            // On a quote while selecting: take the next quoted string.
            if before_cursor {
                line.next(cursor + 1, quote, false).map(|open| {
                    match line.next(open + 1, quote, true) {
                        Some(close) => (open, close),
                        None => (cursor, open),
                    }
                })
            } else {
                let close = line.prev(cursor, quote, false);
                (line.at(close) == quote).then(|| {
                    let open = line.prev(close, quote, true);
                    if line.at(open) == quote {
                        (open, close)
                    } else {
                        (close, cursor)
                    }
                })
            }
        } else if line.at(cursor) == quote || other.is_some() {
            let first = match other {
                None => Some(cursor),
                Some(_) if before_cursor => line.next(cursor, quote, false),
                Some(_) => Some(line.prev(cursor, quote, false)),
            };
            // Pair the quotes from the start of the line to tell which is which.
            first.and_then(|first| {
                let mut from = 0;
                loop {
                    let open = line
                        .next(from, quote, false)
                        .filter(|&open| open <= first)?;
                    let close = line.next(open + 1, quote, true)?;
                    if first <= close {
                        return Some((open, close));
                    }
                    from = close + 1;
                }
            })
        } else {
            let mut open = Some(line.prev(cursor, quote, true));
            if open.is_some_and(|col| line.at(col) != quote) {
                open = open.and_then(|col| line.next(col, quote, false));
            }
            open.and_then(|open| Some((open, line.next(open + 1, quote, true)?)))
        };
        let Some((mut start, mut end)) = found else {
            return false;
        };

        if include {
            if is_blank(line.at(end + 1)) {
                while is_blank(line.at(end + 1)) {
                    end += 1;
                }
            } else {
                while start > 0 && is_blank(line.at(start - 1)) {
                    start -= 1;
                }
            }
        }

        // A second `i"`, or a count, takes the quotes themselves.
        if !include && count < 2 && (other.is_none() || !inside_quotes) {
            start += 1;
        }
        self.cursor.col = start;
        let anchor_col = self.anchor.map(|a| a.col);
        if let Some(col) = anchor_col {
            if other.is_none()
                || (before_cursor
                    && !selected_quote
                    && (inside_quotes
                        || (line.at(col) != quote && (col == 0 || line.at(col - 1) != quote))))
            {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.start = self.cursor;
        }

        self.cursor.col = end;
        let inclusive =
            (include || count > 1 || (other.is_some() && inside_quotes)) && self.inc_cursor() == 2;

        if let Some(col) = anchor_col {
            if other.is_none() || before_cursor {
                self.dec_cursor();
            } else {
                if inside_quotes
                    || (!selected_quote
                        && line.at(col) != quote
                        && (line.at(col) == NUL || line.at(col + 1) != quote))
                {
                    self.dec_cursor();
                    self.anchor = Some(self.cursor);
                }
                self.cursor.col = start;
            }
            if self.mode == Mode::VisualLine {
                self.mode = Mode::Visual;
            }
        } else {
            self.inclusive = inclusive;
        }
        true
    }
}
