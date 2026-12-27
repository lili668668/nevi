//! Looking for a [`Pattern`] in a text, line by line unless a match can hold a
//! line break.

use std::borrow::Cow;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use fancy_regex::{Error, RegexBuilder, RuntimeError};

use super::translate::{Line, Translation, Translator};
use super::{Engine, MatchContext, Pattern, PatternError, SearchText, composing};
use crate::editor::Editor;
use crate::grapheme;

/// How often a backtracking match may backtrack on a short text; a longer one
/// is allowed a few times its length.
const BACKTRACK_LIMIT: usize = 2_000_000;
const MAX_BACKTRACK_LIMIT: usize = 1 << 27;
/// Patterns with position atoms are compiled for each line they differ on.
const MAX_CACHED_LINES: usize = 256;

#[derive(Debug)]
pub(super) struct Compiled {
    regex: fancy_regex::Regex,
    translation: Translation,
    limit: usize,
}

/// A match: `start` is included and `end` is not. Both are a line and a byte
/// column; a match of the last line break ends on the line after the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub start: (usize, usize),
    pub end: (usize, usize),
    /// Where the search matched, before `\zs`.
    raw: (usize, usize),
}

/// A match as byte offsets into the text searched.
#[derive(Debug, Clone, Copy)]
struct Span {
    raw: usize,
    start: usize,
    end: usize,
}

struct CachedLine<'a> {
    index: usize,
    text: Cow<'a, str>,
    ascii: bool,
    /// A byte column and the character column it is, to count on from.
    column: (usize, usize),
}

/// All lines with their line breaks.
struct Joined {
    text: String,
    /// The text may hold characters of several code points.
    combined: bool,
    starts: Vec<usize>,
    /// The last offset searched from and what was found there.
    probe: Option<(usize, Option<Span>)>,
    /// The lines a match starts on, built when the search goes backward.
    matching: Option<Vec<bool>>,
}

impl Joined {
    fn position(&self, offset: usize) -> (usize, usize) {
        if offset >= self.text.len() {
            return (self.starts.len(), 0);
        }
        let line = self.starts.partition_point(|start| *start <= offset) - 1;
        (line, offset - self.starts[line])
    }
}

/// Searches one text for one pattern, for at most the time it was given.
pub struct Matcher<'a> {
    pattern: &'a Pattern,
    text: &'a dyn SearchText,
    context: &'a MatchContext,
    deadline: Instant,
    line: Option<CachedLine<'a>>,
    joined: Option<Joined>,
}

impl<'a> Matcher<'a> {
    pub fn new(
        pattern: &'a Pattern,
        text: &'a dyn SearchText,
        context: &'a MatchContext,
        time_limit: Duration,
    ) -> Self {
        Matcher {
            pattern,
            text,
            context,
            deadline: Instant::now() + time_limit,
            line: None,
            joined: None,
        }
    }

    pub fn line_count(&self) -> usize {
        self.text.line_count()
    }

    fn cached(&mut self, index: usize) -> &mut CachedLine<'a> {
        let text = self.text;
        if self.line.as_ref().is_none_or(|line| line.index != index) {
            self.line = None;
        }
        self.line.get_or_insert_with(|| {
            let text = if index < text.line_count() {
                text.line(index)
            } else {
                Cow::Borrowed("")
            };
            CachedLine {
                index,
                ascii: text.is_ascii(),
                text,
                column: (0, 0),
            }
        })
    }

    /// The length of line `index` in bytes.
    pub fn line_len(&mut self, index: usize) -> usize {
        self.cached(index).text.len()
    }

    /// The character column of byte column `byte`.
    pub fn char_col(&mut self, index: usize, byte: usize) -> usize {
        let line = self.cached(index);
        let byte = byte.min(line.text.len());
        if line.ascii {
            return byte;
        }
        let (from, chars) = line.column;
        let chars = if byte >= from {
            chars + line.text[from..byte].chars().count()
        } else {
            chars - line.text[byte..from].chars().count()
        };
        line.column = (byte, chars);
        chars
    }

    /// The byte column of character column `chars`; past the text, its end.
    pub fn byte_col(&mut self, index: usize, chars: usize) -> usize {
        let line = self.cached(index);
        if line.ascii {
            return chars.min(line.text.len());
        }
        let byte = line
            .text
            .char_indices()
            .nth(chars)
            .map_or(line.text.len(), |(byte, _)| byte);
        line.column = (byte, chars.min(line.text[..byte].chars().count()));
        byte
    }

    /// The column after the character at `byte`.
    pub fn next_col(&mut self, index: usize, byte: usize) -> usize {
        let line = self.cached(index);
        let mut chars = line.text.get(byte..).unwrap_or_default().chars();
        let Some(first) = chars.next() else {
            return byte + 1;
        };
        if line.ascii {
            return byte + 1;
        }
        let mut character = String::from(first);
        for ch in chars {
            if !grapheme::join(&mut character, ch) {
                break;
            }
        }
        byte + character.len()
    }

    fn check_time(&self) -> Result<(), PatternError> {
        if Instant::now() > self.deadline {
            return Err(PatternError::timed_out(self.pattern.source()));
        }
        Ok(())
    }

    fn runtime_error(&self, error: Error) -> PatternError {
        match error {
            Error::RuntimeError(
                RuntimeError::BacktrackLimitExceeded | RuntimeError::StackOverflow,
            ) => PatternError::timed_out(self.pattern.source()),
            error => PatternError::new(format!("Cannot match pattern: {error}")),
        }
    }

    /// The first match that begins on line `line` at byte column `col` or
    /// after it. `col` may be the length of the line.
    pub fn match_from(&mut self, line: usize, col: usize) -> Result<Option<Found>, PatternError> {
        if line >= self.text.line_count() || col > self.line_len(line) {
            return Ok(None);
        }
        self.check_time()?;
        if self.pattern.spans_lines() {
            return self.match_across_lines(line, col);
        }
        let span = self.match_in_line(line, col)?;
        Ok(span.map(|span| Found {
            raw: (line, span.raw),
            start: (line, span.start),
            end: (line, span.end),
        }))
    }

    fn match_in_line(&mut self, index: usize, col: usize) -> Result<Option<Span>, PatternError> {
        self.cached(index);
        let Some(line) = self.line.take() else {
            return Ok(None);
        };
        let span = self.match_in(&line, col);
        self.line = Some(line);
        span
    }

    fn match_in(&self, cached: &CachedLine, col: usize) -> Result<Option<Span>, PatternError> {
        let hay = cached.text.as_ref();
        let pattern = self.pattern;
        match &pattern.engine {
            Engine::Literal {
                text,
                word_start,
                word_end,
                folded,
            } => {
                let mut from = col;
                while from <= hay.len() {
                    let span = match folded {
                        Some(regex) => regex
                            .find_from_pos(hay, from)
                            .map_err(|error| self.runtime_error(error))?
                            .map(|found| (found.start(), found.end())),
                        None => hay[from..]
                            .find(text.as_str())
                            .map(|at| (from + at, from + at + text.len())),
                    };
                    let Some((start, end)) = span else {
                        break;
                    };
                    if bounded(hay, start, end, *word_start, *word_end) {
                        return Ok(Some(Span {
                            raw: start,
                            start,
                            end,
                        }));
                    }
                    from = start + hay[start..].chars().next().map_or(1, char::len_utf8);
                }
                Ok(None)
            }
            Engine::Regex { .. } => {
                let line = Line {
                    index: cached.index,
                    count: self.text.line_count(),
                    text: hay,
                };
                let compiled =
                    pattern.compiled(self.context, Some(line), !cached.ascii, hay.len())?;
                self.run(&compiled, hay, col)
            }
        }
    }

    fn run(
        &self,
        compiled: &Compiled,
        hay: &str,
        from: usize,
    ) -> Result<Option<Span>, PatternError> {
        let Translation { starts, ends, .. } = &compiled.translation;
        if starts.is_empty() && ends.is_empty() {
            let found = compiled
                .regex
                .find_from_pos(hay, from)
                .map_err(|error| self.runtime_error(error))?;
            return Ok(found.map(|found| Span {
                raw: found.start(),
                start: found.start(),
                end: found.end(),
            }));
        }
        let captures = compiled
            .regex
            .captures_from_pos(hay, from)
            .map_err(|error| self.runtime_error(error))?;
        Ok(captures.and_then(|captures| {
            let whole = captures.get(0)?;
            let marked = |groups: &[usize]| {
                groups
                    .iter()
                    .filter_map(|group| captures.get(*group))
                    .map(|found| found.start())
                    .max()
            };
            let start = marked(starts).unwrap_or(whole.start());
            let end = marked(ends).unwrap_or(whole.end()).max(start);
            Some(Span {
                raw: whole.start(),
                start,
                end,
            })
        }))
    }

    fn joined(&mut self) -> Joined {
        self.joined.take().unwrap_or_else(|| {
            let mut text = String::new();
            let starts = (0..self.text.line_count())
                .map(|index| {
                    let start = text.len();
                    text.push_str(&self.text.line(index));
                    text.push('\n');
                    start
                })
                .collect();
            Joined {
                combined: !text.is_ascii(),
                text,
                starts,
                probe: None,
                matching: None,
            }
        })
    }

    fn match_across_lines(
        &mut self,
        line: usize,
        col: usize,
    ) -> Result<Option<Found>, PatternError> {
        let mut joined = self.joined();
        let span = self.span_across_lines(&mut joined, line, col);
        let found = span.map(|span| {
            span.map(|span| Found {
                raw: joined.position(span.raw),
                start: joined.position(span.start),
                end: joined.position(span.end),
            })
        });
        self.joined = Some(joined);
        found
    }

    fn span_across_lines(
        &self,
        joined: &mut Joined,
        line: usize,
        col: usize,
    ) -> Result<Option<Span>, PatternError> {
        let from = joined.starts[line] + col;
        let next = joined
            .starts
            .get(line + 1)
            .copied()
            .unwrap_or(joined.text.len());
        let compiled =
            self.pattern
                .compiled(self.context, None, joined.combined, joined.text.len())?;
        let known = joined.probe.filter(|(searched, span)| {
            from >= *searched && span.is_none_or(|span| from <= span.raw)
        });
        if known.is_none()
            && joined.matching.is_none()
            && joined.probe.is_some_and(|(searched, _)| from < searched)
        {
            let mut matching = vec![false; joined.starts.len()];
            let mut at = 0;
            while at < joined.text.len() {
                self.check_time()?;
                let Some(span) = self.run(&compiled, &joined.text, at)? else {
                    break;
                };
                let (found, _) = joined.position(span.raw);
                let Some(flag) = matching.get_mut(found) else {
                    break;
                };
                *flag = true;
                at = joined
                    .starts
                    .get(found + 1)
                    .copied()
                    .unwrap_or(joined.text.len());
            }
            joined.matching = Some(matching);
        }
        if joined.matching.as_ref().is_some_and(|lines| !lines[line]) {
            return Ok(None);
        }
        let span = match known {
            Some((_, span)) => span,
            None => {
                let span = self.run(&compiled, &joined.text, from)?;
                joined.probe = Some((from, span));
                span
            }
        };
        Ok(span.filter(|span| span.raw < next))
    }

    /// Call `visit` with each match that begins in `lines`, none overlapping
    /// the one before, until it returns false. As in Vim, only the first look
    /// at a line can match past its last character.
    pub fn matches_in(
        &mut self,
        lines: Range<usize>,
        mut visit: impl FnMut(&mut Self, Found) -> bool,
    ) -> Result<(), PatternError> {
        let end = lines.end.min(self.text.line_count());
        let (mut line, mut col) = (lines.start, 0);
        while line < end {
            let Some(found) = self.match_from(line, col)? else {
                (line, col) = (line + 1, 0);
                continue;
            };
            if !visit(self, found) {
                break;
            }
            if found.end.0 > line {
                (line, col) = found.end;
                continue;
            }
            col = if found.end != found.start && found.end.1 > col {
                found.end.1
            } else {
                self.next_col(line, col.max(found.end.1))
            };
            if col >= self.line_len(line) {
                (line, col) = (line + 1, 0);
            }
        }
        Ok(())
    }

    /// The text of the match and of `\(` `\)` 1 to 9 in it.
    pub fn captures(&mut self, found: Found) -> Result<[Option<String>; 10], PatternError> {
        let (line, col) = found.raw;
        // The text is taken out rather than copied: there may be many matches.
        if self.pattern.spans_lines() {
            let joined = self.joined();
            let from = joined.starts[line] + col;
            let groups = self.groups_at(&joined.text, None, joined.combined, from, found);
            self.joined = Some(joined);
            return groups;
        }
        self.cached(line);
        let Some(cached) = self.line.take() else {
            return Ok(Default::default());
        };
        let groups = self.groups_at(&cached.text, Some(line), !cached.ascii, col, found);
        self.line = Some(cached);
        groups
    }

    /// `hay` is line `line`, or all lines joined without one.
    fn groups_at(
        &self,
        hay: &str,
        line: Option<usize>,
        combined: bool,
        from: usize,
        found: Found,
    ) -> Result<[Option<String>; 10], PatternError> {
        let mut groups: [Option<String>; 10] = Default::default();
        match &self.pattern.engine {
            Engine::Literal { .. } => {
                groups[0] = hay.get(from..found.end.1).map(str::to_string);
            }
            Engine::Regex { .. } => {
                let context = line.map(|index| Line {
                    index,
                    count: self.text.line_count(),
                    text: hay,
                });
                let compiled = self
                    .pattern
                    .compiled(self.context, context, combined, hay.len())?;
                let captures = compiled
                    .regex
                    .captures_from_pos(hay, from)
                    .map_err(|error| self.runtime_error(error))?;
                if let Some(captures) = captures {
                    let text = |group| captures.get(group).map(|found| found.as_str().to_string());
                    let span = self.run(&compiled, hay, from)?;
                    groups[0] = span.map(|span| hay[span.start..span.end].to_string());
                    for (index, group) in compiled.translation.groups.iter().enumerate().skip(1) {
                        groups[index] = group.and_then(text);
                    }
                }
            }
        }
        Ok(groups)
    }
}

/// Vim's `\<` needs a keyword character at the start of the match and none
/// before it; `\>` needs one at its end and none after it.
fn bounded(hay: &str, start: usize, end: usize, word_start: bool, word_end: bool) -> bool {
    let word = |ch: Option<char>| ch.is_some_and(Editor::is_word_char);
    let before = |at: usize| hay[..at].chars().rev().find(|&ch| !composing::is_mark(ch));
    let starts = !word_start || (word(hay[start..].chars().next()) && !word(before(start)));
    let ends = !word_end || (word(before(end)) && !word(hay[end..].chars().next()));
    let whole = !hay[end..].chars().next().is_some_and(composing::is_mark);
    starts && ends && whole
}

impl Pattern {
    /// Build the regex once, so that a pattern that cannot be used says so.
    pub(super) fn check(&self) -> Result<(), PatternError> {
        if let Engine::Regex { multiline, .. } = &self.engine {
            let line = (!multiline).then_some(Line {
                index: 0,
                count: 1,
                text: "",
            });
            self.compiled(&MatchContext::default(), line, false, 0)?;
        }
        Ok(())
    }

    fn compiled(
        &self,
        context: &MatchContext,
        line: Option<Line<'_>>,
        combined: bool,
        length: usize,
    ) -> Result<Rc<Compiled>, PatternError> {
        let Engine::Regex {
            tree,
            multiline,
            positional,
            ignore_case,
            ignore_composing,
            compiled,
        } = &self.engine
        else {
            return Err(PatternError::new("Plain text needs no regex"));
        };
        let limit = BACKTRACK_LIMIT
            .saturating_add(length.saturating_mul(4))
            .next_power_of_two()
            .min(MAX_BACKTRACK_LIMIT);
        let translate = |line| {
            Translator::new(
                *ignore_case,
                *multiline,
                combined,
                *ignore_composing,
                context,
                line,
            )
            .translate(tree)
        };
        let (key, translation) = if *positional {
            let translation = translate(line)?;
            ((combined, translation.source.clone()), Some(translation))
        } else {
            ((combined, String::new()), None)
        };
        if let Some(found) = compiled.borrow().get(&key)
            && found.limit >= limit
        {
            return Ok(found.clone());
        }
        let translation = match translation {
            Some(translation) => translation,
            None => translate(None)?,
        };
        let regex = RegexBuilder::new(&translation.source)
            .backtrack_limit(limit)
            .build()
            .map_err(|error| {
                PatternError::new(format!("Cannot use pattern {}: {error}", self.source))
            })?;
        let built = Rc::new(Compiled {
            regex,
            translation,
            limit,
        });
        let mut compiled = compiled.borrow_mut();
        if compiled.len() >= MAX_CACHED_LINES {
            compiled.clear();
        }
        compiled.insert(key, built.clone());
        Ok(built)
    }
}
