//! The first pass of `:g` and `:v` (`:h :global`): marking the lines the
//! command then runs on, one after another.

use std::time::Duration;

use super::{Editor, MarkedLines};
use crate::ex::ExError;
use crate::ex::command::PatternSource;
use crate::vim_regex::{Matcher, Pattern};

/// How long marking the lines may take.
const MARK_TIME_LIMIT: Duration = Duration::from_secs(20);
/// Lines searched between two looks for Ctrl+C.
const LINES_BETWEEN_INTERRUPT_CHECKS: usize = 2048;

impl Editor {
    fn global_pattern(&mut self, source: &PatternSource) -> Result<Pattern, ExError> {
        let source = match source {
            PatternSource::Typed(typed) => self.ex_pattern(Some(typed))?,
            PatternSource::LastSearch => self.ex_pattern(None)?,
            PatternSource::LastSubstitute => {
                let pattern = self.last_substitute_pattern()?;
                self.set_search_pattern(&pattern);
                pattern
            }
        };
        self.compile_ex_pattern(&source, None, None)
    }

    /// Whether each of `lines` has a match that begins on it.
    fn lines_matching(
        &mut self,
        pattern: &Pattern,
        (first, last): (usize, usize),
    ) -> Result<Vec<bool>, ExError> {
        let context = self.match_context();
        let mut matching = Vec::with_capacity(last - first + 1);
        let mut line = first;
        while line <= last {
            let buffer = &self.buffers[self.current_buffer_idx];
            let mut matcher = Matcher::new(pattern, buffer, &context, MARK_TIME_LIMIT);
            for _ in 0..LINES_BETWEEN_INTERRUPT_CHECKS {
                if line > last {
                    break;
                }
                let found = matcher
                    .match_from(line, 0)
                    .map_err(|error| ExError::new(error.to_string()))?;
                matching.push(found.is_some_and(|found| found.start.0 == line));
                line += 1;
            }
            if line <= last && self.interrupt_typed() {
                return Err(ExError::new("Interrupted"));
            }
        }
        Ok(matching)
    }

    /// Mark the lines of `lines` that match, or with `invert` those that do
    /// not. False, with Vim's message, when there is none.
    pub(crate) fn mark_global_lines(
        &mut self,
        lines: (usize, usize),
        source: &PatternSource,
        invert: bool,
    ) -> Result<bool, ExError> {
        let pattern = self.global_pattern(source)?;
        let matching = self.lines_matching(&pattern, lines)?;
        if !matching.iter().any(|&matches| matches != invert) {
            self.set_status(if invert {
                format!("Pattern found in every line: {}", pattern.source())
            } else {
                format!("Pattern not found: {}", pattern.source())
            });
            return Ok(false);
        }
        self.record_jump();
        let before = std::iter::repeat_n(false, lines.0);
        let marked = matching.into_iter().map(|matches| matches != invert);
        self.global_lines = Some(MarkedLines::new(before.chain(marked)));
        Ok(true)
    }

    /// `:g` run by a `:g` looks at the cursor line alone.
    pub(crate) fn global_matches_here(
        &mut self,
        source: &PatternSource,
        invert: bool,
    ) -> Result<bool, ExError> {
        let pattern = self.global_pattern(source)?;
        let line = self.cursor.line;
        let matching = self.lines_matching(&pattern, (line, line))?;
        Ok(matching.first().is_some_and(|&matches| matches != invert))
    }

    /// `:g` with no command only visits the lines.
    pub(crate) fn visit_global_lines(&mut self) {
        let Some(mut marked) = self.global_lines.take() else {
            return;
        };
        let mut count = 0;
        let mut last = self.cursor.line;
        while let Some(line) = marked.take_first() {
            last = line;
            count += 1;
        }
        let curswant = self.curswant();
        self.cursor.line = last;
        self.move_to_curswant(curswant);
        self.scroll_to_cursor();
        let lines = if count == 1 { "line" } else { "lines" };
        self.set_status(format!("{count} matching {lines}"));
    }
}
