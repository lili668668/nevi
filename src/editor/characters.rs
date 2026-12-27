//! Where the characters of a buffer line start and end, counted as Neovim
//! counts them (see `grapheme`). Columns stay char indices.

use std::cell::RefCell;

use ropey::RopeSlice;

use super::Buffer;
use crate::grapheme::{self, CharText};

/// A run of regional indicators this long is remembered instead of counted
/// each time.
const SHORT_RUN: usize = 64;

/// Where the runs of regional indicators of one line start and end.
struct Runs {
    version: u64,
    line: usize,
    runs: Vec<(usize, usize)>,
}

/// The [`Runs`] of the line last asked about, so that stepping through a long
/// run of flags costs no more at its end than at its start.
#[derive(Default)]
pub(super) struct FlagRuns(RefCell<Option<Runs>>);

/// A buffer line as [`grapheme`] reads it.
struct LineText<'a> {
    buffer: &'a Buffer,
    line: usize,
    text: RopeSlice<'a>,
}

impl CharText for LineText<'_> {
    fn char_count(&self) -> usize {
        self.text.len_chars()
    }

    fn char_at(&self, index: usize) -> char {
        self.text.char(index)
    }

    fn indicators_before(&self, index: usize) -> usize {
        let mut chars = self.text.chars_at(index);
        let near = std::iter::from_fn(|| chars.prev())
            .take(SHORT_RUN)
            .take_while(|&ch| grapheme::is_indicator(ch))
            .count();
        if near < SHORT_RUN {
            near
        } else {
            index - self.buffer.flag_run_start(self.line, self.text, index - 1)
        }
    }
}

impl Buffer {
    fn characters(&self, line: usize) -> Option<LineText<'_>> {
        self.line(line).map(|text| LineText {
            buffer: self,
            line,
            text,
        })
    }

    /// Where the run of regional indicators holding char `at` of `text`,
    /// which is line `line`, starts.
    fn flag_run_start(&self, line: usize, text: RopeSlice<'_>, at: usize) -> usize {
        let mut cache = self.flag_runs.0.borrow_mut();
        let version = self.version();
        if !matches!(&*cache, Some(known) if known.version == version && known.line == line) {
            let mut runs: Vec<(usize, usize)> = Vec::new();
            for (index, ch) in text.chars().enumerate() {
                if grapheme::is_indicator(ch) {
                    match runs.last_mut() {
                        Some(run) if run.1 == index => run.1 += 1,
                        _ => runs.push((index, index + 1)),
                    }
                }
            }
            *cache = Some(Runs {
                version,
                line,
                runs,
            });
        }
        cache.as_ref().map_or(at, |known| {
            let after = known.runs.partition_point(|run| run.0 <= at);
            known.runs[..after].last().map_or(at, |run| run.0)
        })
    }

    /// Whether a character starts at `col`.
    pub(crate) fn starts_character(&self, line: usize, col: usize) -> bool {
        self.characters(line)
            .is_none_or(|text| grapheme::is_start(&text, col))
    }

    /// Column where the character holding `col` starts. Past the end of the
    /// line, `col` itself.
    pub(crate) fn char_start(&self, line: usize, col: usize) -> usize {
        match self.characters(line) {
            Some(text) if col < self.line_len(line) => grapheme::start(&text, col),
            _ => col,
        }
    }

    /// Column after the character holding `col`, at most the line length.
    pub(crate) fn char_end(&self, line: usize, col: usize) -> usize {
        self.col_forward(line, col, 1)
    }

    /// Column `count` characters right of `col`, at most the line length.
    pub(crate) fn col_forward(&self, line: usize, col: usize, count: usize) -> usize {
        let len = self.line_len(line);
        match self.characters(line) {
            Some(text) if col < len => grapheme::forward(&text, col, count).min(len),
            _ => len,
        }
    }

    /// Column `count` characters left of `col`, at least 0.
    pub(crate) fn col_backward(&self, line: usize, col: usize, count: usize) -> usize {
        match self.characters(line) {
            Some(text) => grapheme::backward(&text, col.min(self.line_len(line)), count),
            None => 0,
        }
    }

    /// Column of the last character of a line, 0 when it is empty.
    pub(crate) fn last_char_col(&self, line: usize) -> usize {
        self.col_backward(line, self.line_len(line), 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The columns characters start in, asked one at a time.
    fn starts(buffer: &Buffer) -> Vec<usize> {
        (0..buffer.line_len(0))
            .filter(|&col| {
                let start = buffer.char_start(0, col) == col;
                assert_eq!(buffer.starts_character(0, col), start, "{col}");
                start
            })
            .collect()
    }

    #[test]
    fn a_long_run_of_flags_is_counted_again_after_an_edit() {
        let mut buffer = Buffer::new();
        buffer.set_text(&format!("a{}b", "\u{1f1fa}".repeat(201)));
        let mut expected: Vec<usize> = (1..=201).step_by(2).collect();
        expected.insert(0, 0);
        expected.push(202);
        assert_eq!(starts(&buffer), expected);
        assert_eq!(buffer.col_forward(0, 1, 90), 181);
        assert_eq!(buffer.col_backward(0, 202, 3), 197);

        buffer.insert_char(0, 1, '\u{1f1fa}');
        let mut expected: Vec<usize> = (1..=203).step_by(2).collect();
        expected.insert(0, 0);
        assert_eq!(starts(&buffer), expected);
    }
}
