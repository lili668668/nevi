//! What the addresses of an Ex range stand for in this buffer
//! (`:h cmdline-ranges`).

use super::Editor;
use crate::ex::ExError;
use crate::ex::ExRun;
use crate::ex::range::{Base, Item, Range, Step};

/// A range as line numbers counted from 1, not yet checked against the buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LineRange {
    pub(crate) first: i64,
    pub(crate) last: i64,
    /// Addresses given: 0, 1 or 2.
    pub(crate) count: usize,
}

/// `Backwards range given, OK to swap (y/n)?`, and the command line that
/// waits for the answer.
#[derive(Debug)]
pub(crate) struct RangeQuestion {
    pub(crate) run: Option<ExRun>,
    /// The buffer and its version when it was asked.
    pub(crate) asked: (u64, u64),
}

impl Editor {
    /// Whether a `:` command line is waiting for a key that answers it.
    pub(crate) fn has_ex_question(&self) -> bool {
        self.substitute_confirm.is_some() || self.range_question.is_some()
    }
}

impl LineRange {
    fn one(line: i64, count: usize) -> Self {
        LineRange {
            first: line,
            last: line,
            count,
        }
    }
}

impl Editor {
    fn ex_line(&self) -> i64 {
        self.cursor.line as i64 + 1
    }

    pub(crate) fn last_ex_line(&self) -> i64 {
        self.buffer().addressable_line_count() as i64
    }

    /// Read the addresses of `range`. A `;` moves the cursor as it goes.
    pub(crate) fn resolve_range(&mut self, range: &Range) -> Result<LineRange, ExError> {
        let mut resolved = LineRange::one(self.ex_line(), 0);
        let mut given = 0;
        let mut omitted = true;
        for (index, part) in range.parts.iter().enumerate() {
            resolved.first = resolved.last;
            resolved.last = self.ex_line();
            omitted = false;
            match &part.item {
                Item::Omitted => omitted = true,
                Item::Address(steps) => resolved.last = self.resolve_address(steps, index > 0)?,
                Item::WholeFile => {
                    resolved.first = 1;
                    resolved.last = self.last_ex_line();
                    given += 1;
                }
                Item::Visual => {
                    (resolved.first, resolved.last) = self.visual_area_lines()?;
                    given += 1;
                }
            }
            given += 1;
            if part.moves_cursor {
                let line = resolved.last.clamp(1, self.last_ex_line()) as usize;
                self.cursor.line = line - 1;
                self.clamp_cursor();
            }
        }
        if given == 1 {
            resolved.first = resolved.last;
            if omitted {
                given = 0;
            }
        }
        resolved.count = given.min(2);
        Ok(resolved)
    }

    /// The line an address stands for, counted from 1. In a `later` one of a
    /// range, an offset counts from the end of a closed fold.
    pub(crate) fn resolve_address(&mut self, steps: &[Step], later: bool) -> Result<i64, ExError> {
        let mut line = None;
        for step in steps {
            line = Some(match step {
                Step::Offset(offset) => {
                    let mut from = line.unwrap_or_else(|| self.ex_line());
                    if later {
                        from = self.ex_fold_end(from);
                    }
                    from.saturating_add(*offset)
                }
                Step::Base(Base::Current) => self.ex_line(),
                Step::Base(Base::Last) => self.last_ex_line(),
                Step::Base(Base::Line(number)) => i64::try_from(*number).unwrap_or(i64::MAX / 4),
                Step::Base(Base::Mark(name)) => self.mark_line(*name)?,
                Step::Base(search) => {
                    let from = line.unwrap_or_else(|| self.ex_line());
                    self.search_address(search, from)?
                }
            });
        }
        Ok(line.unwrap_or_else(|| self.ex_line()))
    }

    fn search_address(&mut self, search: &Base, from: i64) -> Result<i64, ExError> {
        let last_substitute = || {
            self.last_substitute
                .as_ref()
                .map(|last| last.pattern.clone())
                .ok_or_else(|| ExError::new("E33: No previous substitute regular expression"))
        };
        let (pattern, forward) = match search {
            Base::Forward(pattern) => (Some(pattern.clone()), true),
            Base::Backward(pattern) => (Some(pattern.clone()), false),
            Base::PreviousForward => (None, true),
            Base::PreviousBackward => (None, false),
            _ => (Some(last_substitute()?), true),
        };
        let pattern = self.ex_pattern(pattern.as_deref())?;
        let from = from.clamp(0, self.last_ex_line()) as usize;
        let found = self
            .find_address_line(&pattern, from.checked_sub(1), forward)
            .map_err(|error| ExError::new(error.to_string()))?;
        match found {
            Some(line) => Ok(line as i64 + 1),
            None => Err(ExError::new(format!("E486: Pattern not found: {pattern}"))),
        }
    }

    fn mark_line(&self, name: char) -> Result<i64, ExError> {
        let not_set = || ExError::new("E20: Mark not set");
        let line = match name {
            '<' | '>' => {
                let (first, last) = self.visual_area_lines()?;
                return Ok(if name == '<' { first } else { last });
            }
            '[' | ']' => {
                let (start, end) = self.undo_stack.op_marks().ok_or_else(not_set)?;
                if name == '[' { start.0 } else { end.0 }
            }
            'a'..='z' => {
                let key = self.buffer_key();
                self.marks.get(&key, name).ok_or_else(not_set)?.line
            }
            'A'..='Z' => {
                let key = self.buffer_key();
                let mark = self.marks.get(&key, name).ok_or_else(not_set)?;
                if !mark.is_in(self.buffer()) {
                    return Err(not_set());
                }
                mark.line
            }
            '\'' | '`' => self.previous_context().ok_or_else(not_set)?.0,
            '^' => self.last_insert_position.ok_or_else(not_set)?.0,
            _ => return Err(not_set()),
        };
        Ok(line as i64 + 1)
    }

    /// The first and last line of the last Visual area, counted from 1.
    fn visual_area_lines(&self) -> Result<(i64, i64), ExError> {
        let key = self.buffer_key();
        let selection = self
            .last_visual_selection
            .as_ref()
            .filter(|selection| selection.buffer == key)
            .ok_or_else(|| ExError::new("E20: Mark not set"))?;
        let (start, end) = selection.bounds();
        let last = self.last_ex_line();
        Ok(((start.0 as i64 + 1).min(last), (end.0 as i64 + 1).min(last)))
    }
}
