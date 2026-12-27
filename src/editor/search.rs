//! `/`, `?`, `n`, `N`, `*`, `#`, `gn` and what they highlight
//! (`:h search-commands`), on the pattern engine in [`crate::vim_regex`].

use crate::grapheme;
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use super::visual_count::OperatedArea;
use super::{
    Buffer, Editor, ForcedMotion, MAX_VISIBLE_SEARCH_MATCHES, Mode, SearchDirection, SearchOrigin,
    SearchStepStart, VisualSelection,
};
use crate::ex::ExError;
use crate::input::{Motion, Operator};
use crate::vim_regex::{
    self, Case, Found, MatchContext, Matcher, Pattern, PatternError, SearchText, VisualArea,
    VisualKind,
};

/// How long a search may take while its pattern is typed, and once it is run.
const TYPING_TIME_LIMIT: Duration = Duration::from_millis(500);
const SEARCH_TIME_LIMIT: Duration = Duration::from_secs(2);
/// Highlights and the counter are given up sooner; they can be done without.
const HIGHLIGHT_TIME_LIMIT: Duration = Duration::from_millis(200);
const COUNT_TIME_LIMIT: Duration = Duration::from_millis(500);
/// Lines above the window searched for a match that reaches into it.
const LINES_ABOVE_WINDOW: usize = 100;

const NO_PREVIOUS_PATTERN: &str = "No previous search pattern";

/// What follows the pattern of a search command (`:h search-offset`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchOffset {
    /// Whole lines, `/pat/+1`.
    line: bool,
    /// From the end of the match, `/pat/e`.
    end: bool,
    amount: isize,
}

/// The pattern compiled last, with what it was compiled from.
pub(super) type CompiledSearch = RefCell<Option<(CompileKey, Rc<Pattern>)>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CompileKey {
    source: String,
    ignore_case: bool,
    smart_case: bool,
    last_substitute: Option<String>,
}

impl SearchText for Buffer {
    fn line_count(&self) -> usize {
        self.addressable_line_count()
    }

    fn line(&self, index: usize) -> Cow<'_, str> {
        let Some(line) = Buffer::line(self, index) else {
            return Cow::Borrowed("");
        };
        let mut text: Cow<'_, str> = line.into();
        let len = text.len() - usize::from(text.ends_with('\n'));
        match &mut text {
            Cow::Borrowed(text) => *text = &text[..len],
            Cow::Owned(text) => text.truncate(len),
        }
        text
    }
}

/// A line and a character column.
type Position = (usize, usize);

#[derive(Debug, Clone, Copy)]
enum Start {
    Top,
    At(usize, usize),
    Bottom,
}

#[derive(Debug, Clone, Copy)]
struct SearchFlags {
    /// Find matches by where they end, for an `e` offset.
    end: bool,
    /// A match at the starting position counts.
    accept_start: bool,
    wrap: bool,
}

/// Where a search went: `at` is the end of the match with [`SearchFlags::end`]
/// and its start otherwise; `other` is the other end, the match end excluded.
#[derive(Debug, Clone, Copy)]
struct Hit {
    at: Position,
    other: Position,
    start: Position,
    wrapped: bool,
}

/// Where a search command leaves the cursor.
#[derive(Debug, Clone, Copy)]
struct Searched {
    position: Position,
    linewise: bool,
    inclusive: bool,
    /// The start of the match, which the counter counts to.
    match_start: Position,
    direction: SearchDirection,
    wrapped: bool,
}

fn delimiter(direction: SearchDirection) -> char {
    match direction {
        SearchDirection::Forward => '/',
        SearchDirection::Backward => '?',
    }
}

/// Read the offset at the start of `rest`, and return what comes after it.
fn parse_offset(rest: &str) -> (SearchOffset, &str) {
    let mut offset = SearchOffset::default();
    let mut rest = rest;
    match rest.chars().next() {
        Some('+' | '-' | '0'..='9') => offset.line = true,
        Some(kind @ ('e' | 's' | 'b')) => {
            offset.end = kind == 'e';
            rest = &rest[1..];
        }
        _ => {}
    }
    let Some(first @ ('+' | '-' | '0'..='9')) = rest.chars().next() else {
        return (offset, rest);
    };
    let after_sign = &rest[usize::from(!first.is_ascii_digit())..];
    let digits = after_sign
        .find(|ch: char| !ch.is_ascii_digit())
        .unwrap_or(after_sign.len());
    let amount = match after_sign[..digits].parse::<isize>() {
        Ok(amount) => amount,
        Err(_) if digits == 0 => 1,
        Err(_) => isize::MAX,
    };
    offset.amount = if first == '-' { -amount } else { amount };
    (offset, &after_sign[digits..])
}

/// The first match of `found` and those after it on its line that begins
/// after `limit`, going on from the end of each as Vim does (`cpo-c`).
fn first_after(
    matcher: &mut Matcher<'_>,
    line: usize,
    mut found: Found,
    limit: isize,
    flags: SearchFlags,
    first_match: bool,
) -> Result<Option<Found>, PatternError> {
    let mut searched = 0;
    while found.start.0 == line {
        let len = matcher.line_len(line);
        let before = if flags.end && first_match {
            found.end.0 == line && (found.end.1 as isize - 1) < limit
        } else {
            let col = found.start.1;
            (col as isize - isize::from(col >= len)) < limit
        };
        if !before {
            break;
        }
        if found.end.0 > line {
            return Ok(None);
        }
        let mut next = found.end.1;
        if next == found.start.1 && next < len {
            next = matcher.next_col(line, next);
        }
        if next <= searched {
            next = matcher.next_col(line, searched);
        }
        if next == 0 && flags.accept_start {
            break;
        }
        if next >= len {
            return Ok(None);
        }
        searched = next;
        let Some(following) = matcher.match_from(line, next)? else {
            return Ok(None);
        };
        found = following;
    }
    Ok(Some(found))
}

/// The last of `found` and the matches after it that begins before `limit`,
/// or the last of them all with `any`.
fn last_before(
    matcher: &mut Matcher<'_>,
    line: usize,
    mut found: Found,
    any: bool,
    limit: (isize, isize),
    flags: SearchFlags,
) -> Result<Option<Found>, PatternError> {
    let mut best = None;
    let mut searched = 0;
    loop {
        let at = if flags.end {
            (found.end.0 as isize, found.end.1 as isize - 1)
        } else {
            (found.start.0 as isize, found.start.1 as isize)
        };
        if !any && at >= limit {
            break;
        }
        best = Some(found);
        if found.end.0 > line || found.start.0 != line {
            break;
        }
        let len = matcher.line_len(line);
        let mut next = found.end.1;
        if next == found.start.1 && next < len {
            next = matcher.next_col(line, next);
        }
        if next <= searched {
            next = matcher.next_col(line, searched);
        }
        if next >= len {
            break;
        }
        searched = next;
        let Some(following) = matcher.match_from(line, next)? else {
            break;
        };
        found = following;
    }
    Ok(best)
}

/// Vim's `searchit()`: the `count`th match from `from`.
fn search_from(
    matcher: &mut Matcher<'_>,
    from: Start,
    direction: SearchDirection,
    count: usize,
    flags: SearchFlags,
) -> Result<Option<Hit>, PatternError> {
    let lines = matcher.line_count();
    let forward = direction == SearchDirection::Forward;
    let mut from = from;
    let mut hit = None;
    let mut wrapped = false;
    let mut first_match = true;
    for _ in 0..count.max(1) {
        // The position in bytes; `None` stands before the first line.
        let start = match from {
            Start::Top => None,
            Start::At(line, col) if line < lines => Some((line, matcher.byte_col(line, col))),
            Start::At(..) | Start::Bottom => Some((lines, 0)),
        };
        let (start_line, start_col, char_len) = match start {
            None => (-1, isize::MAX, 0),
            Some((line, col)) => {
                let len = if line < lines && col < matcher.line_len(line) {
                    matcher.next_col(line, col) - col
                } else {
                    1
                };
                (line as isize, col as isize, len as isize)
            }
        };
        let extra = if forward == flags.accept_start {
            0
        } else {
            char_len
        };
        let limit = start_col.saturating_add(extra);

        let mut at_first_line = start.is_some();
        let mut line = start_line.max(0);
        if !forward && start_col == 0 && !flags.accept_start {
            line -= 1;
            at_first_line = false;
        }
        let mut found = None;
        'search: for lap in 0..2 {
            while (0..lines as isize).contains(&line) {
                let index = line as usize;
                if let Some(first) = matcher.match_from(index, 0)? {
                    let chosen = if !forward {
                        let before = (start_line, limit);
                        last_before(matcher, index, first, lap > 0, before, flags)?
                    } else if at_first_line {
                        first_after(matcher, index, first, limit, flags, first_match)?
                    } else {
                        Some(first)
                    };
                    if chosen.is_some() {
                        found = chosen;
                        break 'search;
                    }
                }
                if lap > 0 && line == start_line {
                    break;
                }
                line += if forward { 1 } else { -1 };
                at_first_line = false;
            }
            at_first_line = false;
            if !flags.wrap || lap > 0 {
                break;
            }
            line = if forward { 0 } else { lines as isize - 1 };
            wrapped = true;
        }
        let Some(found) = found else {
            return Ok(None);
        };
        first_match = false;

        let chars = |matcher: &mut Matcher<'_>, (line, byte): (usize, usize)| {
            (line, matcher.char_col(line, byte))
        };
        let match_start = chars(matcher, found.start);
        let match_end = chars(matcher, found.end);
        let (mut at, other) = if flags.end && found.start != found.end {
            let last = match match_end {
                (end, 0) if end > 0 => {
                    let len = matcher.line_len(end - 1);
                    (end - 1, matcher.char_col(end - 1, len))
                }
                (end, col) => (end, col.saturating_sub(1)),
            };
            (last, match_start)
        } else {
            (match_start, match_end)
        };
        // A pattern such as `\n\zs` can go past the last line.
        if at.0 >= lines {
            let last = lines.saturating_sub(1);
            let len = matcher.line_len(last);
            at = (last, matcher.char_col(last, len).saturating_sub(1));
        }
        from = Start::At(at.0, at.1);
        hit = Some(Hit {
            at,
            other,
            start: match_start,
            wrapped,
        });
    }
    Ok(hit)
}

impl Editor {
    /// What the position atoms of a pattern refer to.
    pub(super) fn match_context(&self) -> MatchContext {
        let buffer = self.buffer();
        let cursor = (self.cursor.line, self.cursor.col);
        let marks = {
            let key = self.buffer_key();
            let local = self.marks.get_local_marks(&key).into_iter();
            let global = self
                .marks
                .get_global_marks()
                .into_iter()
                .filter(|(_, mark)| mark.is_in(buffer));
            local
                .chain(global)
                .map(|(name, mark)| (name, (mark.line, mark.col)))
                .collect()
        };
        let selection = if self.selection_mode().is_visual() {
            Some(self.current_visual_selection())
        } else {
            self.last_visual_selection.clone()
        };
        let visual = selection.map(|selection| {
            let anchor = (selection.anchor_line, selection.anchor_col);
            let cursor = (selection.cursor_line, selection.cursor_col);
            let (start, end) = (anchor.min(cursor), anchor.max(cursor));
            let kind = match selection.mode {
                Mode::VisualLine => VisualKind::Lines,
                Mode::VisualBlock => {
                    let (one, other) = (
                        self.screen_cells(anchor.0, anchor.1),
                        self.screen_cells(cursor.0, cursor.1),
                    );
                    VisualKind::Block {
                        left: one.0.min(other.0),
                        right: one.1.max(other.1).saturating_sub(1),
                    }
                }
                _ => VisualKind::Chars {
                    start: start.1,
                    end: end.1,
                },
            };
            VisualArea {
                first_line: start.0,
                last_line: end.0,
                kind,
            }
        });
        MatchContext {
            cursor,
            cursor_line: SearchText::line(buffer, cursor.0).into_owned(),
            visual,
            marks,
            tab_width: self.get_effective_tab_width(),
        }
    }

    /// `ignorecase` makes a pattern match any case. `smartcase` takes that
    /// back for a typed pattern that has an uppercase letter.
    fn search_case(&self, typed: bool) -> Case {
        let settings = &self.settings.editor;
        Case {
            ignore: settings.ignore_case,
            smart: settings.smart_case && typed,
        }
    }

    fn compiled_search(&self, source: &str) -> Result<Rc<Pattern>, PatternError> {
        // While the prompt is open the pattern is the one being typed, not
        // the one `*` or `#` stored.
        let case = self.search_case(self.mode == Mode::Search || !self.search.no_smartcase);
        let key = CompileKey {
            source: source.to_string(),
            ignore_case: case.ignore,
            smart_case: case.smart,
            last_substitute: self
                .last_substitute
                .as_ref()
                .map(|last| last.replacement.clone()),
        };
        if let Some((compiled, pattern)) = self.search.compiled.borrow().as_ref()
            && *compiled == key
        {
            return Ok(pattern.clone());
        }
        let pattern = Rc::new(Pattern::compile(
            source,
            case,
            key.last_substitute.as_deref(),
        )?);
        *self.search.compiled.borrow_mut() = Some((key, pattern.clone()));
        Ok(pattern)
    }

    /// The pattern part of what was typed in a search prompt, or the last
    /// pattern when that part is empty, with the offset that follows it.
    fn typed_pattern(&self, typed: &str, direction: SearchDirection) -> (String, SearchOffset) {
        let (pattern, rest) = vim_regex::split_at_delimiter(typed, delimiter(direction));
        let offset = parse_offset(rest.unwrap_or("")).0;
        let pattern = if pattern.is_empty() {
            self.search.last_pattern.clone().unwrap_or_default()
        } else {
            pattern
        };
        (pattern, offset)
    }

    /// Run a search command from `from`, the way Vim's `do_search()` does. An
    /// empty `typed` repeats the last pattern and offset. Returns `None` when
    /// the pattern is not found.
    fn run_search(
        &mut self,
        typed: &str,
        direction: SearchDirection,
        count: usize,
        from: Position,
        accept_start: bool,
        smartcase: bool,
    ) -> Result<Option<Searched>, PatternError> {
        let first_direction = direction;
        let (mut typed, mut direction) = (typed.to_string(), direction);
        let (mut from, mut count) = (from, count);
        if let Some((first, last)) = self.closed_folds().containing(from.0) {
            from = match direction {
                SearchDirection::Forward => (last, self.buffer().line_len(last)),
                SearchDirection::Backward => (first, 0),
            };
        }
        let mut wrapped = false;
        loop {
            let mut next = None;
            if !typed.is_empty() {
                let (pattern, rest) = vim_regex::split_at_delimiter(&typed, delimiter(direction));
                if !pattern.is_empty() {
                    self.search.last_pattern = Some(pattern);
                    self.search.no_smartcase = !smartcase;
                }
                let (offset, after) = parse_offset(rest.unwrap_or(""));
                self.search.offset = offset;
                if let Some(after) = after.strip_prefix(';') {
                    next = Some(after.to_string());
                }
            }
            let Some(source) = self.search.last_pattern.clone() else {
                return Err(PatternError::new(NO_PREVIOUS_PATTERN));
            };
            let pattern = self.compiled_search(&source)?;
            let context = self.match_context();
            let offset = self.search.offset;
            let buffer = self.buffer();
            let mut start = Start::At(from.0, from.1);
            // So that a repeat does not find the match it is on.
            if !offset.line && offset.amount != 0 {
                let mut at = from;
                let mut left = offset.amount.unsigned_abs();
                while left > 0 {
                    let (moved, fine) = if offset.amount > 0 {
                        decrement(buffer, at)
                    } else {
                        increment(buffer, at)
                    };
                    at = moved;
                    if !fine {
                        break;
                    }
                    left -= 1;
                }
                start = match (left, offset.amount > 0) {
                    (0, _) => Start::At(at.0, at.1),
                    (_, true) => Start::Top,
                    (_, false) => Start::Bottom,
                };
            }
            let mut matcher = Matcher::new(&pattern, buffer, &context, SEARCH_TIME_LIMIT);
            let flags = SearchFlags {
                end: offset.end,
                accept_start,
                wrap: true,
            };
            let Some(hit) = search_from(&mut matcher, start, direction, count, flags)? else {
                return Ok(None);
            };
            wrapped |= hit.wrapped;
            let mut position = hit.at;
            if offset.line {
                let last = buffer.addressable_line_count().saturating_sub(1);
                position = (position.0.saturating_add_signed(offset.amount).min(last), 0);
            } else {
                for _ in 0..offset.amount.unsigned_abs() {
                    let (moved, fine) = if offset.amount > 0 {
                        increment(buffer, position)
                    } else {
                        decrement(buffer, position)
                    };
                    position = moved;
                    if !fine {
                        break;
                    }
                }
            }
            let searched = Searched {
                position,
                linewise: offset.line,
                inclusive: offset.end,
                match_start: hit.start,
                direction: first_direction,
                wrapped,
            };
            let Some(after) = next else {
                return Ok(Some(searched));
            };
            // `;` followed by another search (`:h //;`).
            direction = match after.chars().next() {
                Some('/') => SearchDirection::Forward,
                Some('?') => SearchDirection::Backward,
                _ => {
                    return Err(PatternError::new("E386: Expected '?' or '/' after ';'"));
                }
            };
            typed = after[1..].to_string();
            if typed.is_empty() {
                self.search.offset = SearchOffset::default();
            }
            from = position;
            count = 1;
        }
    }

    /// The pattern a command names: `typed`, or the last one searched for when
    /// it is empty. It becomes the search pattern.
    pub(crate) fn ex_pattern(&mut self, typed: Option<&str>) -> Result<String, ExError> {
        match typed.filter(|typed| !typed.is_empty()) {
            Some(typed) => {
                self.set_search_pattern(typed);
                Ok(typed.to_string())
            }
            None => self
                .search
                .last_pattern
                .clone()
                .ok_or_else(|| ExError::new("E35: No previous regular expression")),
        }
    }

    /// Compile the pattern of an Ex command. `ignore_case` is a flag that
    /// decides over the options, and `replacement` what `~` stands for when
    /// it is not that of the last substitute.
    pub(crate) fn compile_ex_pattern(
        &self,
        source: &str,
        ignore_case: Option<bool>,
        replacement: Option<&str>,
    ) -> Result<Pattern, ExError> {
        let case = match ignore_case {
            Some(ignore) => Case {
                ignore,
                smart: false,
            },
            None => Case {
                ignore: self.settings.editor.ignore_case,
                smart: self.settings.editor.smart_case,
            },
        };
        let replacement = replacement.or_else(|| {
            self.last_substitute
                .as_ref()
                .map(|last| last.replacement.as_str())
        });
        Pattern::compile(source, case, replacement).map_err(|error| ExError::new(error.to_string()))
    }

    /// Remember a pattern typed in a command, so that `n` goes on with it.
    pub(crate) fn set_search_pattern(&mut self, pattern: &str) {
        self.search.last_pattern = Some(pattern.to_string());
        self.search.no_smartcase = false;
        self.search.record_history(pattern.to_string());
    }

    /// The first line after `from`, or before it, that `pattern` matches on,
    /// going round the buffer. No `from` stands for above the first line.
    pub(crate) fn find_address_line(
        &self,
        pattern: &str,
        from: Option<usize>,
        forward: bool,
    ) -> Result<Option<usize>, PatternError> {
        let pattern = self.compiled_search(pattern)?;
        let context = self.match_context();
        let mut matcher = Matcher::new(&pattern, self.buffer(), &context, SEARCH_TIME_LIMIT);
        let flags = SearchFlags {
            end: false,
            accept_start: false,
            wrap: true,
        };
        let folds = self.closed_folds();
        let start = match from {
            None => Start::Top,
            Some(line) if forward => {
                let line = folds.end(line);
                Start::At(line, self.buffer().line_len(line))
            }
            Some(line) => Start::At(folds.start(line), 0),
        };
        let direction = if forward {
            SearchDirection::Forward
        } else {
            SearchDirection::Backward
        };
        Ok(search_from(&mut matcher, start, direction, 1, flags)?.map(|hit| hit.start.0))
    }

    fn pattern_not_found(&mut self) {
        let pattern = self.search.last_pattern.clone().unwrap_or_default();
        self.search_matches.clear();
        self.search_multiline_matches.clear();
        self.search.match_stats = None;
        self.set_error(format!("E486: Pattern not found: {pattern}"));
    }

    fn search_failed(&mut self, error: PatternError) {
        self.search_matches.clear();
        self.search_multiline_matches.clear();
        self.search.match_stats = None;
        self.set_error(error.to_string());
    }

    /// Put the cursor where a search found its match.
    fn move_to_match(&mut self, position: Position) {
        (self.cursor.line, self.cursor.col) = position;
        let len = self.buffer().line_len(position.0);
        // Visual mode can rest on the line break.
        if !self.mode.is_visual() || position.1 > len {
            self.clamp_cursor();
        } else {
            self.cursor.col = self.buffer().char_start(position.0, position.1);
        }
        self.scroll_to_cursor();
    }

    /// Give `operand` the range from the cursor to where a search ended.
    fn operate_to(&mut self, operator: Operator, register: Option<char>, found: Searched) {
        let (line, col) = found.position;
        let motion = Motion::SearchMatch {
            line,
            col: col.min(self.buffer().last_char_col(line)),
            linewise: found.linewise,
            inclusive: found.inclusive,
        };
        self.operate_motion(operator, motion, 1, register);
    }

    /// Move to what a search found from `origin`, or give it to the pending
    /// operator, and show the matches.
    fn finish_search(
        &mut self,
        found: Searched,
        origin: Position,
        operand: Option<(Operator, Option<char>, Option<ForcedMotion>)>,
        record: bool,
    ) {
        if found.wrapped {
            self.set_status(match found.direction {
                SearchDirection::Forward => "search hit BOTTOM, continuing at TOP",
                SearchDirection::Backward => "search hit TOP, continuing at BOTTOM",
            });
        }
        if let Some((operand, register, forced)) = operand {
            self.move_to_match(origin);
            self.record_jump_at(origin.0, origin.1);
            self.with_forced_motion(forced, |editor| editor.operate_to(operand, register, found));
            self.refresh_highlights_for_last_pattern();
            return;
        }
        if record {
            self.record_jump_at(origin.0, origin.1);
        }
        if found.linewise {
            self.note_linewise(true);
        } else {
            self.note_characterwise(found.inclusive);
        }
        self.move_to_match(found.position);
        self.open_fold_at_cursor();
        self.refresh_highlights_for_last_pattern();
        self.update_search_match_stats(found.match_start);
    }

    /// Enter search mode (forward search)
    pub fn enter_search_forward(&mut self) {
        self.enter_search_prompt(SearchDirection::Forward, 1);
    }

    /// Enter search mode (backward search)
    pub fn enter_search_backward(&mut self) {
        self.enter_search_prompt(SearchDirection::Backward, 1);
    }

    /// Open the `/` or `?` prompt for the `count`th match.
    pub fn enter_search_prompt(&mut self, direction: SearchDirection, count: usize) {
        self.search.start(direction);
        self.search.count = count.max(1);
        self.search.visual_origin = self.mode.is_visual().then_some(self.mode);
        self.mode = Mode::Search;
        self.record_search_origin();
        if self.search.operand.is_some() && !self.remap.replaying() {
            self.dot_repeat.mark_search_prompt();
        }
        self.render_damage.mark_full();
    }

    fn close_search_prompt(&mut self) {
        self.mode = self.search.visual_origin.take().unwrap_or(Mode::Normal);
    }

    fn record_search_origin(&mut self) {
        self.search.origin = Some(SearchOrigin {
            line: self.cursor.line,
            col: self.cursor.col,
            viewport_offset: self.viewport_offset,
            h_offset: self.h_offset,
        });
    }

    /// Put the cursor and view back where the search prompt opened.
    fn restore_search_origin(&mut self) {
        if let Some(origin) = self.search.origin {
            self.cursor.line = origin.line;
            self.cursor.col = origin.col;
            self.viewport_offset = origin.viewport_offset;
            self.h_offset = origin.h_offset;
        }
    }

    /// Exit search mode without executing (Esc / Ctrl+c), restoring the
    /// position the prompt opened from like Vim's incsearch cancel.
    pub fn exit_search_mode(&mut self) {
        self.close_search_prompt();
        self.restore_search_origin();
        self.search.clear();
        self.search.operand = None;
        self.search_matches.clear();
        self.search_multiline_matches.clear();
        self.render_damage.mark_full();
    }

    /// Clear search highlights (called on non-search movement)
    pub fn clear_search_highlights(&mut self) {
        // The counter shares the highlight lifecycle, and matches can all be
        // off-screen (empty visible list) while the counter is still shown.
        let had_stats = self.search.match_stats.take().is_some();
        if !self.search_matches.is_empty() || had_stats {
            self.search_matches.clear();
            self.search_multiline_matches.clear();
            self.render_damage.mark_full();
        }
    }

    /// Show where the pattern being typed would take the cursor, and its
    /// matches in view.
    pub fn update_incremental_search(&mut self) {
        let typed = self.search.input.clone();
        // Vim keeps two positions while the prompt is open: where it opened
        // (`origin`, what Esc returns to) and where the pattern is evaluated
        // from. Emptying the pattern drops a step, so the next search starts
        // from the origin again.
        if typed.is_empty() {
            self.search.step_start = None;
            self.restore_search_origin();
            self.search_matches.clear();
            self.search_multiline_matches.clear();
            self.render_damage.mark_full();
            return;
        }
        // Evaluate the whole pattern from the search start every keystroke:
        // the origin, or the start a `Ctrl+g` / `Ctrl+t` step set. When the
        // pattern stops matching, the cursor goes back to that start. The
        // origin is left intact, so Esc still returns to where the prompt
        // opened.
        let accept_start = self.move_to_search_start();
        let direction = self.search.direction;
        let (source, offset) = self.typed_pattern(&typed, direction);
        let count = self.search.count;
        // A pattern that is not finished yet is often not a valid one.
        let found = self.preview_search(&source, offset.end, direction, count, accept_start);
        if let Some(position) = found {
            self.cursor.line = position.0;
            self.cursor.col = position.1;
        }
        if found.is_some() || self.search.step_start.is_some() {
            self.scroll_to_cursor();
        }
        self.refresh_visible_search_matches(&source);
    }

    fn preview_search(
        &self,
        source: &str,
        end: bool,
        direction: SearchDirection,
        count: usize,
        accept_start: bool,
    ) -> Option<Position> {
        if source.is_empty() {
            return None;
        }
        let pattern = self.compiled_search(source).ok()?;
        let context = self.match_context();
        let mut matcher = Matcher::new(&pattern, self.buffer(), &context, TYPING_TIME_LIMIT);
        let flags = SearchFlags {
            end,
            accept_start,
            wrap: true,
        };
        let from = Start::At(self.cursor.line, self.cursor.col);
        let hit = search_from(&mut matcher, from, direction, count, flags).ok()??;
        // With `e` too, Vim previews the start of the match.
        Some(hit.start)
    }

    /// Put the cursor on the prompt's search start: the step start when a
    /// step set one, otherwise the origin. Returns whether a match starting
    /// exactly there counts.
    fn move_to_search_start(&mut self) -> bool {
        match self.search.step_start {
            Some(start) => {
                self.cursor.line = start.line;
                self.cursor.col = start.col;
                start.inclusive
            }
            None => {
                self.restore_search_origin();
                false
            }
        }
    }

    /// Step to the next or previous match of the prompt's pattern without
    /// closing the prompt (`Ctrl+g` / `Ctrl+t` there, as in Vim). A step
    /// forward is taken from the last character of the match shown and a step
    /// back from its start, without the offset, so repeated presses walk the
    /// matches. It moves the search start that typing and Enter evaluate
    /// from. The origin stays put, so Esc still returns to where the prompt
    /// opened.
    pub fn search_prompt_step(&mut self, direction: SearchDirection) {
        let typed = self.search.input.clone();
        if typed.is_empty() {
            return;
        }
        let (source, _) = self.typed_pattern(&typed, self.search.direction);
        let left = (self.cursor.line, self.cursor.col);
        if direction == SearchDirection::Forward {
            (self.cursor.line, self.cursor.col) = self.shown_match_end(&source);
        }
        let landed = self.preview_search(&source, false, direction, 1, false);
        (self.cursor.line, self.cursor.col) = left;
        if let Some(landed) = landed {
            (self.cursor.line, self.cursor.col) = landed;
            self.scroll_to_cursor();
            let wrapped = direction == SearchDirection::Forward && landed < left;
            // Vim's rule (`may_do_command_line_next_incsearch`): a step the
            // same way as the prompt that did not wrap starts the search from
            // the match it left, so an exclusive search finds the stepped
            // match again. Any other step starts from the new match itself.
            // Vim writes that second case as one position before (`/`) or
            // after (`?`) the match with an exclusive search. The inclusive
            // form is used instead because a backward search here only
            // accepts a match that ends at or before the cursor, and because
            // Vim's "one before" cannot go before the first character of the
            // buffer, which makes `/foo`, Ctrl+t, Enter skip a match at the
            // very start of the file.
            self.search.step_start = Some(if direction == self.search.direction && !wrapped {
                SearchStepStart {
                    line: left.0,
                    col: left.1,
                    inclusive: false,
                }
            } else {
                SearchStepStart {
                    line: landed.0,
                    col: landed.1,
                    inclusive: true,
                }
            });
        }
        self.refresh_visible_search_matches(&source);
    }

    /// The last character of the match at the cursor, or the cursor when
    /// there is none or it is empty.
    fn shown_match_end(&self, source: &str) -> Position {
        let cursor = (self.cursor.line, self.cursor.col);
        let Ok(pattern) = self.compiled_search(source) else {
            return cursor;
        };
        let context = self.match_context();
        let mut matcher = Matcher::new(&pattern, self.buffer(), &context, TYPING_TIME_LIMIT);
        let flags = SearchFlags {
            end: false,
            accept_start: true,
            wrap: false,
        };
        let from = Start::At(cursor.0, cursor.1);
        match search_from(&mut matcher, from, SearchDirection::Forward, 1, flags) {
            Ok(Some(hit)) if hit.start == cursor && hit.other > cursor => {
                decrement(self.buffer(), hit.other).0
            }
            _ => cursor,
        }
    }

    /// Execute the current search
    pub fn execute_search(&mut self) {
        self.render_damage.mark_full();
        let direction = self.search.direction;
        let typed = self.search.input.clone();
        let operand = self.search.operand.take();
        // n/N follow the direction of the latest `/` or `?`, even when it
        // repeated the previous pattern with an empty input (Vim behavior).
        self.search.last_direction = direction;
        if !typed.is_empty() {
            self.search.record_history(typed.clone());
        }
        self.close_search_prompt();
        // The final search runs from the same search start as the
        // incremental preview (the origin, or where a `Ctrl+g` / `Ctrl+t`
        // step set it): the match the user saw is the match they get, and a
        // failed pattern leaves the cursor on that start.
        self.restore_search_origin();
        let origin = (self.cursor.line, self.cursor.col);
        let stepped = self.search.step_start.is_some();
        let accept_start = self.move_to_search_start();
        let from = (self.cursor.line, self.cursor.col);
        let count = self.search.count;
        if operand.is_some() {
            self.dot_repeat.record_search(&typed);
        }
        let result = self.run_search(&typed, direction, count, from, accept_start, true);
        match result {
            // Search is a jump motion (:h jump-motions): the origin is
            // recorded so Ctrl+o returns to where the search started.
            Ok(Some(found)) => self.finish_search(found, origin, operand, true),
            failure => {
                self.note_linewise(false);
                // A plain search that finds nothing does not move, so it
                // records no jump, but a step already moved away from the
                // origin, so Vim records it anyway.
                if operand.is_some() {
                    self.move_to_match(origin);
                } else if stepped {
                    self.record_jump_at(origin.0, origin.1);
                    self.scroll_to_cursor();
                }
                match failure {
                    Err(error) => self.search_failed(error),
                    Ok(_) => self.pattern_not_found(),
                }
            }
        }
        self.search.origin = None;
        self.search.step_start = None;
    }

    /// Search for next occurrence (n)
    pub fn search_next(&mut self, count: usize) {
        let direction = self.search.last_direction;
        self.repeat_search(direction, count);
    }

    /// Search for previous occurrence (N)
    pub fn search_prev(&mut self, count: usize) {
        let direction = match self.search.last_direction {
            SearchDirection::Forward => SearchDirection::Backward,
            SearchDirection::Backward => SearchDirection::Forward,
        };
        self.repeat_search(direction, count);
    }

    /// Shared n/N body.
    fn repeat_search(&mut self, direction: SearchDirection, count: usize) {
        self.render_damage.mark_full();
        let operand = self.search.operand.take();
        let origin = (self.cursor.line, self.cursor.col);
        let count = count.max(1);
        let mut result = self.run_search("", direction, count, origin, false, true);
        // An offset can lead back to the cursor; Vim then takes one more.
        if let Ok(Some(found)) = &result
            && !found.wrapped
            && self.clamped(found.position) == origin
        {
            result = self.run_search("", direction, count + 1, origin, false, true);
        }
        match result {
            Ok(Some(found)) => {
                // `n` and `N` are jump motions only when they move the cursor.
                let moved = self.clamped(found.position) != origin;
                self.finish_search(found, origin, operand, moved);
            }
            Ok(None) => {
                self.note_linewise(false);
                self.pattern_not_found();
            }
            Err(error) => {
                self.note_linewise(false);
                self.search_failed(error);
            }
        }
    }

    fn clamped(&self, (line, col): Position) -> Position {
        let buffer = self.buffer();
        let most = if self.mode.is_visual() {
            buffer.line_len(line)
        } else {
            buffer.last_char_col(line)
        };
        (line, buffer.char_start(line, col.min(most)))
    }

    /// Recompute the `[current/total]` statusline counter after a search jump.
    /// Event-driven only (/, ?, n, N, *, #) — never called from render, and
    /// skipped in large-file mode so search stays a single buffer pass there.
    fn update_search_match_stats(&mut self, match_start: Position) {
        self.search.match_stats = None;
        if self.current_buffer_large_file_mode_active() {
            return;
        }
        let Some(source) = self.search.last_pattern.clone() else {
            return;
        };
        let Ok(pattern) = self.compiled_search(&source) else {
            return;
        };
        let context = self.match_context();
        let buffer = self.buffer();
        let mut matcher = Matcher::new(&pattern, buffer, &context, COUNT_TIME_LIMIT);
        let (mut total, mut current) = (0usize, 0usize);
        let counted = matcher.matches_in(0..buffer.addressable_line_count(), |matcher, found| {
            total += 1;
            let (line, byte) = found.start;
            // Byte to character columns only matter on the match's line.
            if line < match_start.0
                || (line == match_start.0 && matcher.char_col(line, byte) <= match_start.1)
            {
                current = total;
            }
            true
        });
        if counted.is_ok() && current > 0 {
            self.search.match_stats = Some((current, total));
        }
    }

    /// Store the matches of `source` that are in view, for the highlights.
    fn refresh_visible_search_matches(&mut self, source: &str) {
        self.search_matches.clear();
        self.search_multiline_matches.clear();
        self.render_damage.mark_full();
        if source.is_empty() {
            return;
        }
        let Ok(pattern) = self.compiled_search(source) else {
            return;
        };
        let context = self.match_context();
        let runs = self.visible_line_runs();
        let buffer = self.buffer();
        let above = if pattern.spans_lines() {
            LINES_ABOVE_WINDOW
        } else {
            0
        };
        let mut matcher = Matcher::new(&pattern, buffer, &context, HIGHLIGHT_TIME_LIMIT);
        let (mut segments, mut across) = (Vec::new(), Vec::new());
        // A pattern that takes too long is simply not highlighted further.
        for run in runs {
            let (top, end) = (run.start, run.end);
            let scanned = matcher.matches_in(top.saturating_sub(above)..end, |matcher, found| {
                let (first, start) = (
                    found.start.0,
                    matcher.char_col(found.start.0, found.start.1),
                );
                let (last, stop) = (found.end.0, matcher.char_col(found.end.0, found.end.1));
                if last > first {
                    across.push(((first, start), (last, stop)));
                }
                for line in first.max(top)..=last.min(end.saturating_sub(1)) {
                    let from = if line == first { start } else { 0 };
                    let to = if line < last {
                        let len = matcher.line_len(line);
                        // Past the end stands for the line break.
                        matcher.char_col(line, len) + 1
                    } else if first == last {
                        stop.max(from + 1)
                    } else {
                        stop
                    };
                    if to > from {
                        segments.push((line, from, to));
                    }
                }
                segments.len() < MAX_VISIBLE_SEARCH_MATCHES
            });
            if scanned.is_err() || segments.len() >= MAX_VISIBLE_SEARCH_MATCHES {
                break;
            }
        }
        self.search_matches = segments;
        self.search_multiline_matches = across;
    }

    fn refresh_highlights_for_last_pattern(&mut self) {
        if let Some(pattern) = self.search.last_pattern.clone() {
            self.refresh_visible_search_matches(&pattern);
        }
    }

    pub fn refresh_visible_search_matches_for_last_pattern(&mut self) {
        if !self.search_matches.is_empty() {
            self.refresh_highlights_for_last_pattern();
        }
    }

    /// Search for word under cursor forward (*)
    pub fn search_word_forward(&mut self) {
        self.search_word(SearchDirection::Forward, true, 1);
    }

    /// Search for word under cursor backward (#)
    pub fn search_word_backward(&mut self) {
        self.search_word(SearchDirection::Backward, true, 1);
    }

    /// The word `*` takes: the keyword under or after the cursor on its line,
    /// or else the text without blanks there, with the column it starts in.
    fn word_to_search(&self) -> Option<(usize, Vec<char>)> {
        let chars: Vec<char> = SearchText::line(self.buffer(), self.cursor.line)
            .chars()
            .collect();
        let class = |ch: char| match ch {
            ' ' | '\t' => 0,
            ch if Self::is_word_char(ch) => 2,
            _ => 1,
        };
        let bases = grapheme::bases(&chars);
        for keyword in [true, false] {
            let wanted = |ch: char| class(ch) == 2 || (!keyword && class(ch) == 1);
            let col = self.cursor.col.min(chars.len());
            let Some(mut start) = (col..chars.len()).find(|&col| wanted(bases[col])) else {
                continue;
            };
            let kind = class(bases[start]);
            while start > 0 && class(bases[start - 1]) == kind {
                start -= 1;
            }
            let end = (start..chars.len())
                .find(|&col| {
                    let here = class(bases[col]);
                    if keyword { here != kind } else { here == 0 }
                })
                .unwrap_or(chars.len());
            return Some((start, chars[start..end].to_vec()));
        }
        None
    }

    /// `*`, `#`, `g*` and `g#`. Like Vim, the recorded pattern is `\<word\>`
    /// for the whole-word forms and the bare word for the `g` forms, and it
    /// goes into the search history, so `n`, `gn`, and `/` followed by Up all
    /// see the same pattern.
    pub fn search_word(&mut self, direction: SearchDirection, whole_word: bool, count: usize) {
        self.render_damage.mark_full();
        let operand = self.search.operand.take();
        let Some((start, word)) = self.word_to_search() else {
            self.set_error("E348: No string under cursor");
            return;
        };
        let special = match direction {
            SearchDirection::Forward => "/.*~[^$\\",
            SearchDirection::Backward => "/?.*~[^$\\",
        };
        let keyword = |ch: Option<&char>| ch.is_some_and(|ch| Self::is_word_char(*ch));
        let bases = grapheme::bases(&word);
        let mut pattern = String::new();
        if whole_word && keyword(bases.first()) {
            pattern.push_str("\\<");
        }
        for &ch in &word {
            if special.contains(ch) {
                pattern.push('\\');
            }
            pattern.push(ch);
        }
        if whole_word && keyword(bases.last()) {
            pattern.push_str("\\>");
        }
        self.search.record_history(pattern.clone());
        self.search.last_direction = direction;
        let origin = (self.cursor.line, self.cursor.col);
        // Vim searches from the start of the word, as if the pattern had been
        // typed, but without `smartcase`.
        match self.run_search(&pattern, direction, count, (origin.0, start), false, false) {
            Ok(Some(found)) => self.finish_search(found, origin, operand, true),
            Ok(None) => {
                self.note_linewise(false);
                self.pattern_not_found();
            }
            Err(error) => {
                self.note_linewise(false);
                self.search_failed(error);
            }
        }
    }

    /// The selected text, a piece for each line.
    fn selected_lines(&self) -> Vec<String> {
        let (start_line, start_col, end_line, end_col) = self.get_visual_range();
        (start_line..=end_line)
            .map(|line| {
                let chars: Vec<char> = SearchText::line(self.buffer(), line).chars().collect();
                let range = match self.mode {
                    Mode::VisualLine => 0..chars.len(),
                    Mode::VisualBlock => {
                        let part = self.block_line(line, self.visual_block());
                        part.start..part.end
                    }
                    _ => {
                        let from = if line == start_line { start_col } else { 0 };
                        let to = if line == end_line {
                            end_col.saturating_add(1)
                        } else {
                            chars.len()
                        };
                        from..to
                    }
                };
                let end = range.end.min(chars.len());
                chars[range.start.min(end)..end].iter().collect()
            })
            .collect()
    }

    /// `{Visual}*` / `{Visual}#` (`:h v_star-default`). Neovim's default
    /// mapping stores the selection as a `\V` (literal) pattern in the search
    /// register and history without touching any other register, joins its
    /// lines with `\n`, then types `<Esc>{count}n`.
    pub fn search_visual_selection(&mut self, direction: SearchDirection, count: usize) {
        let cursor = (self.cursor.line, self.cursor.col);
        let anchor = (self.visual.anchor_line, self.visual.anchor_col);
        // Backward, the selection itself has to be skipped when the cursor is
        // not at its start.
        let past_start = cursor.0 > anchor.0
            || match self.mode {
                Mode::Visual => cursor.0 == anchor.0 && cursor.1 > anchor.1,
                Mode::VisualLine => cursor.1 != 0,
                _ => cursor.1 > anchor.1,
            };
        let text = self
            .selected_lines()
            .iter()
            .map(|line| line.replace('\\', "\\\\"))
            .collect::<Vec<_>>()
            .join("\\n");
        self.exit_visual_mode();
        self.render_damage.mark_full();
        if text.is_empty() {
            self.set_error("E348: No string under cursor");
            return;
        }
        let pattern = format!("\\V{text}");
        self.search.record_history(pattern.clone());
        self.search.last_pattern = Some(pattern);
        self.search.last_direction = direction;
        self.search.no_smartcase = false;
        self.search.offset = SearchOffset::default();
        let skip = direction == SearchDirection::Backward && past_start;
        self.repeat_search(direction, count.max(1) + usize::from(skip));
    }

    /// Search forward for the last pattern and select the match (gn).
    pub fn search_select_next(&mut self, count: usize) {
        self.search_select(SearchDirection::Forward, count);
    }

    /// Search backward for the last pattern and select the match (gN).
    pub fn search_select_prev(&mut self, count: usize) {
        self.search_select(SearchDirection::Backward, count);
    }

    /// The anchor and cursor of the selection `gn` or `gN` makes, as Vim's
    /// `current_search()` finds them.
    fn match_to_select(
        &self,
        direction: SearchDirection,
        count: usize,
    ) -> Result<Option<(Position, Position)>, PatternError> {
        let Some(source) = self.search.last_pattern.clone() else {
            return Err(PatternError::new(NO_PREVIOUS_PATTERN));
        };
        let pattern = self.compiled_search(&source)?;
        let context = self.match_context();
        let buffer = self.buffer();
        let mut matcher = Matcher::new(&pattern, buffer, &context, SEARCH_TIME_LIMIT);
        let forward = direction == SearchDirection::Forward;
        let visual = self.mode.is_visual();
        let cursor = (self.cursor.line, self.cursor.col);
        let anchor = (self.visual.anchor_line, self.visual.anchor_col);
        let skip_backward = forward && visual && cursor < anchor;

        let mut first = None;
        for line in 0..buffer.addressable_line_count() {
            first = matcher.match_from(line, 0)?;
            if first.is_some() {
                break;
            }
        }
        let Some(first) = first else {
            return Ok(None);
        };
        let zero_width = first.start == first.end;

        let mut position = cursor;
        if visual {
            position = if forward {
                increment(buffer, position).0
            } else {
                decrement(buffer, position).0
            };
        }
        let mut from = Start::At(position.0, position.1);
        let mut selected = None;
        for pass in 0..2 {
            if forward && pass == 0 && skip_backward {
                continue;
            }
            let onward = if forward { pass == 1 } else { pass == 0 };
            let dir = if onward {
                SearchDirection::Forward
            } else {
                SearchDirection::Backward
            };
            let flags = SearchFlags {
                end: !onward && !zero_width,
                accept_start: false,
                wrap: pass == 1,
            };
            let count = if pass == 1 { count } else { 1 };
            match search_from(&mut matcher, from, dir, count, flags)? {
                Some(hit) => {
                    from = Start::At(hit.at.0, hit.at.1);
                    selected = Some(hit);
                }
                None if pass == 1 => return Ok(None),
                None => {
                    from = if forward { Start::Top } else { Start::Bottom };
                }
            }
        }
        let Some(hit) = selected else {
            return Ok(None);
        };
        let start = hit.at;
        let anchor = if visual { anchor } else { start };
        let mut end = hit.other;
        if forward && anchor < end {
            end = if skip_backward {
                start
            } else {
                match end {
                    (line, 0) if line > 0 => (line - 1, buffer.line_len(line - 1)),
                    (line, col) => (line, col.saturating_sub(1)),
                }
            };
        } else if forward && visual && end < anchor {
            end = start;
        }
        Ok(Some((anchor, end)))
    }

    /// `gn` and `gN`. Of the forced kinds only `CTRL-V` outlasts the selection
    /// they make for an operator.
    fn search_select(&mut self, direction: SearchDirection, count: usize) {
        let operand = self.search.operand.take();
        let (anchor, cursor) = match self.match_to_select(direction, count.max(1)) {
            Ok(Some(selection)) => selection,
            Ok(None) => return self.pattern_not_found(),
            Err(error) => return self.search_failed(error),
        };
        // As in Vim, the column vertical motions aim for does not change.
        let curswant = self.curswant();
        if !self.mode.is_visual() {
            self.enter_visual_mode();
        }
        self.mode = match operand {
            Some((_, _, Some(ForcedMotion::Blockwise))) => Mode::VisualBlock,
            _ => Mode::Visual,
        };
        let buffer = self.buffer();
        let on_character = |(line, col): Position| (line, buffer.char_start(line, col));
        let (anchor, cursor) = (on_character(anchor), on_character(cursor));
        self.visual = VisualSelection::new(anchor.0, anchor.1);
        (self.cursor.line, self.cursor.col) = cursor;
        self.set_curswant(curswant);
        self.scroll_to_cursor();
        self.refresh_highlights_for_last_pattern();
        self.render_damage.mark_full();
        let Some((operand, register, _)) = operand else {
            return;
        };
        self.note_selection_kind(OperatedArea::AsSelected);
        match operand {
            Operator::Delete => self.visual_delete(register),
            Operator::Change => self.visual_change(register),
            Operator::Yank => self.visual_yank(register),
            Operator::Indent => self.shift_visual_lines(true, 1),
            Operator::Dedent => self.shift_visual_lines(false, 1),
            Operator::AutoIndent => self.auto_indent_visual(),
            // Visual `!` opens the command line itself.
            Operator::Filter => {}
            Operator::Case(case) => self.case_visual(case),
            Operator::Format { keep_cursor } => self.format_selection(keep_cursor),
            Operator::Fold => self.create_visual_fold(),
            Operator::Comment => {
                let (first, col, last, _) = self.get_visual_range();
                self.exit_visual_mode();
                self.move_to(first, col);
                self.toggle_comment_lines(first, last);
            }
        }
        self.refresh_highlights_for_last_pattern();
    }
}

/// The position after `position`, which skips the line break of a line with
/// text, and whether there was one (Vim's `incl()`).
fn increment(buffer: &Buffer, (line, col): Position) -> (Position, bool) {
    let len = buffer.line_len(line);
    let next = buffer.char_end(line, col);
    if next < len {
        ((line, next), true)
    } else if line + 1 < buffer.addressable_line_count() {
        ((line + 1, 0), true)
    } else {
        ((line, len), false)
    }
}

/// The position before `position`, skipping line breaks as [`increment`] does.
fn decrement(buffer: &Buffer, (line, col): Position) -> (Position, bool) {
    if col > 0 {
        ((line, buffer.col_backward(line, col, 1)), true)
    } else if line > 0 {
        ((line - 1, buffer.last_char_col(line - 1)), true)
    } else {
        ((0, 0), false)
    }
}
