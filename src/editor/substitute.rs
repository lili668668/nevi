//! The text side of `:s` (`:h :substitute`): finding what to replace, putting
//! the replacements in, and the `c` flag's questions.

use std::time::Duration;

use super::{Change, Editor, MarkEffect};
use crate::ex::command::{PatternSource, Print, Substitute, SubstituteFlags, Substitution};
use crate::ex::replacement::{Replacement, expand_tilde};
use crate::ex::{ExError, ExRun};
use crate::vim_regex::{Matcher, Pattern, PatternError, SearchText, Window};

/// How long the matches of one substitute may take to find.
const MATCH_TIME_LIMIT: Duration = Duration::from_secs(20);
/// Lines searched between two looks for Ctrl+C.
const LINES_BETWEEN_INTERRUPT_CHECKS: usize = 2048;

/// What `:&` and `~` repeat.
#[derive(Debug, Clone)]
pub(crate) struct LastSubstitute {
    pub(crate) pattern: String,
    pub(crate) replacement: String,
    pub(crate) flags: SubstituteFlags,
}

/// A line and a byte column.
type Position = (usize, usize);

#[derive(Debug, Clone)]
pub(crate) struct SubstituteMatch {
    pub(crate) start: Position,
    /// Excluded. A match of the last line break ends on the line after it.
    pub(crate) end: Position,
    /// `\1` to `\9`, when the replacement asks for them.
    groups: Option<Box<[Option<String>; 10]>>,
}

/// What replacements did, in the lines of the buffer as it is now.
#[derive(Debug, Clone, Default)]
pub(crate) struct Substituted {
    pub(crate) substitutions: usize,
    /// Lines that changed, counting lines joined by a match once.
    pub(crate) lines: usize,
    first_line: Option<usize>,
    /// The line the last replacement ends on.
    last_line: usize,
    /// Just past the last replacement.
    end: Position,
    added_lines: isize,
}

impl Substituted {
    fn add(&mut self, later: Substituted) {
        self.substitutions += later.substitutions;
        self.lines += later.lines;
        self.first_line = self.first_line.or(later.first_line);
        self.last_line = later.last_line;
        self.end = later.end;
        self.added_lines += later.added_lines;
    }
}

/// The `c` flag: the matches not yet asked about, and what has been done.
#[derive(Debug)]
pub(crate) struct SubstituteConfirm {
    /// In the lines of the buffer as the substitute found it.
    matches: Vec<SubstituteMatch>,
    next: usize,
    replacement: Replacement,
    typed_replacement: String,
    lines: (usize, usize),
    /// Where the last replacement ended, before and after it.
    moved: Option<(Position, Position)>,
    done: Substituted,
    /// What runs once every question has been answered.
    pub(crate) run: Option<ExRun>,
    /// The buffer and version the question was asked about.
    asked: (u64, u64),
}

/// How the questions ended, which says where the cursor goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConfirmEnd {
    /// `a`
    All,
    /// `y` on the last match, or `l`.
    Replaced,
    /// `n` on the last match, `q` or Esc.
    Left,
}

impl SubstituteConfirm {
    pub(crate) fn new(
        matches: Vec<SubstituteMatch>,
        replacement: Replacement,
        typed_replacement: String,
        lines: (usize, usize),
    ) -> Self {
        SubstituteConfirm {
            matches,
            next: 0,
            replacement,
            typed_replacement,
            lines,
            moved: None,
            done: Substituted::default(),
            run: None,
            asked: (0, 0),
        }
    }

    /// Where `position` of the searched text is now.
    fn current(&self, (line, byte): Position) -> Position {
        let Some((before, after)) = self.moved else {
            return (line, byte);
        };
        if line == before.0 {
            (after.0, after.1 + byte - before.1)
        } else {
            (line + after.0 - before.0, byte)
        }
    }

    fn current_match(&self, index: usize) -> SubstituteMatch {
        let found = &self.matches[index];
        SubstituteMatch {
            start: self.current(found.start),
            end: self.current(found.end),
            groups: found.groups.clone(),
        }
    }
}

fn no_previous_substitute() -> ExError {
    ExError::new("E33: No previous substitute regular expression")
}

/// `&` keeps the last flags; `g` and `c` typed again turn theirs off.
fn kept_flags(new: SubstituteFlags, last: SubstituteFlags) -> SubstituteFlags {
    SubstituteFlags {
        global: last.global ^ new.global,
        confirm: last.confirm ^ new.confirm,
        ignore_case: new.ignore_case.or(last.ignore_case),
        ..new
    }
}

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// The line of `old` that `position` is in, as an offset into `old`.
fn offset(line_starts: &[usize], first: usize, length: usize, position: Position) -> usize {
    line_starts
        .get(position.0 - first)
        .map_or(length, |start| (start + position.1).min(length))
}

impl Editor {
    pub(crate) fn last_substitute_pattern(&self) -> Result<String, ExError> {
        self.last_substitute
            .as_ref()
            .map(|last| last.pattern.clone())
            .ok_or_else(no_previous_substitute)
    }

    /// `:s` and its repeats, on the lines of `range`.
    pub(crate) fn substitute_lines(
        &mut self,
        range: (usize, usize),
        command: &Substitute,
        run: &mut ExRun,
    ) -> Result<(), ExError> {
        let last = self.last_substitute.clone();
        let flags = match &last {
            Some(last) if command.flags.keep => kept_flags(command.flags, last.flags),
            _ => command.flags,
        };
        let (source, replacement) = match &command.what {
            Substitution::New {
                pattern,
                replacement,
            } => {
                let source = match pattern {
                    PatternSource::Typed(typed) => self.ex_pattern(Some(typed))?,
                    PatternSource::LastSearch => self.ex_pattern(None)?,
                    PatternSource::LastSubstitute => self.last_substitute_pattern()?,
                };
                let previous = last.as_ref().map_or("", |last| &last.replacement);
                (source, expand_tilde(replacement, previous))
            }
            Substitution::Repeat { search_pattern } => {
                let last = last.as_ref().ok_or_else(no_previous_substitute)?;
                let source = if *search_pattern || flags.search_pattern {
                    self.ex_pattern(None)?
                } else {
                    last.pattern.clone()
                };
                (source, last.replacement.clone())
            }
        };
        self.set_search_pattern(&source);
        // `~` in the pattern is still the replacement before this one.
        let pattern = self.compile_ex_pattern(&source, flags.ignore_case, None)?;
        let compiled = Replacement::compile(&replacement)?;
        self.last_substitute = Some(LastSubstitute {
            pattern: source,
            replacement: replacement.clone(),
            flags,
        });

        let end = self.buffer().addressable_line_count().saturating_sub(1);
        // Removing line breaks is a join to Vim (`:h :s_newline`).
        let joins = flags
            == SubstituteFlags {
                global: flags.global,
                print: flags.print,
                ..SubstituteFlags::default()
            };
        let typed = matches!(command.what, Substitution::New { .. });
        if typed && joins && command.count.is_none() && self.last_substitute_removes_breaks() {
            self.join_substituted_lines(range, end);
            return Ok(());
        }
        let lines = match command.count {
            Some(count) => (range.1, range.1.saturating_add(count - 1).min(end)),
            None => range,
        };
        let matches = self
            .find_substitute_matches(&pattern, lines, flags.global, compiled.needs_groups())
            .map_err(|error| ExError::new(error.to_string()))?;
        if matches.is_empty() {
            if flags.no_error || self.global_lines.is_some() {
                return Ok(());
            }
            return Err(ExError::new(format!(
                "E486: Pattern not found: {}",
                pattern.source()
            )));
        }
        if flags.count_only {
            let mut matched: Vec<_> = matches.iter().map(|found| found.start.0).collect();
            matched.dedup();
            self.cursor.col = self.find_first_non_blank(self.cursor.line);
            self.set_status(format!(
                "{} on {}",
                counted(matches.len(), "match", "matches"),
                counted(matched.len(), "line", "lines")
            ));
            return Ok(());
        }
        if self.buffer().is_read_only() {
            self.set_status("Buffer is read-only");
            self.fail_command();
            return Ok(());
        }
        if self.global_lines.is_none() {
            self.record_jump();
        }
        if flags.confirm {
            let confirm = SubstituteConfirm::new(matches, compiled, replacement, lines);
            self.substitute_confirm = Some(confirm);
            self.ask_substitute();
            return Ok(());
        }
        self.anchor_substitute(matches[0].start.0);
        let done = self.apply_substitutions(&compiled, &matches);
        self.settle_substitute(&done, lines, ConfirmEnd::All);
        run.count_substitutions(&done);
        if let Some(print) = flags.print {
            self.print_substituted_line(print);
        }
        Ok(())
    }

    fn last_substitute_removes_breaks(&self) -> bool {
        self.last_substitute
            .as_ref()
            .is_some_and(|last| last.pattern == "\\n" && last.replacement.is_empty())
    }

    /// `:s/\n//`: join the lines of `range` with the one after them.
    fn join_substituted_lines(&mut self, (first, last): (usize, usize), end: usize) {
        let last = (last + 1).min(end);
        if last > first {
            self.join_ex_lines_as_j((first, last), false);
        } else {
            let curswant = self.curswant();
            self.cursor_to_line(first, curswant);
        }
    }

    /// Undo returns to the start of the first line a substitute changed.
    fn anchor_substitute(&mut self, line: usize) {
        self.anchor_ex_change(line, 0);
        let buffer = Some(self.buffer_key());
        self.change_list.record_in(buffer, line, 0);
    }

    /// The `p`, `#` and `l` flags.
    fn print_substituted_line(&mut self, print: Print) {
        let line = self.raw_line(self.cursor.line);
        let line = line.trim_end_matches('\r');
        let shown = match print {
            Print::Plain => line.to_string(),
            Print::Numbered => format!("{:>3} {line}", self.cursor.line + 1),
            Print::List => format!("{}$", line.replace('\t', "^I")),
        };
        self.set_status(shown);
    }

    /// Whether the buffer is no longer the one the `c` flag asked about.
    pub(crate) fn substitute_confirm_is_stale(&self) -> bool {
        self.substitute_confirm
            .as_ref()
            .is_some_and(|confirm| confirm.asked != (self.buffer().id(), self.buffer().version()))
    }

    /// Every match of `pattern` that `:s` replaces on lines `first..=last`.
    /// Without `global` that is the first one of each line.
    pub(crate) fn find_substitute_matches(
        &mut self,
        pattern: &Pattern,
        (first, last): (usize, usize),
        global: bool,
        with_groups: bool,
    ) -> Result<Vec<SubstituteMatch>, PatternError> {
        let context = self.match_context();
        let multiline = pattern.spans_lines();
        let reach = multiline.then(|| pattern.max_line_breaks()).flatten();
        let mut matches = Vec::new();
        // Where the search goes on, in lines of the buffer.
        let (mut current, mut col) = (first, 0);
        let mut previous_end = None;
        loop {
            let buffer = &self.buffers[self.current_buffer_idx];
            let count = buffer.addressable_line_count();
            if current > last || current >= count {
                break;
            }
            let end = current.saturating_add(LINES_BETWEEN_INTERRUPT_CHECKS);
            // Joining all lines for each `:g` line would take too long.
            let window = match reach {
                Some(reach) => {
                    let start = current.saturating_sub(reach);
                    Window {
                        text: buffer,
                        first: start,
                        len: (end.min(last + 1) - start).saturating_add(reach + 1),
                    }
                }
                None => Window {
                    text: buffer,
                    first: 0,
                    len: usize::MAX,
                },
            };
            let base = window.first;
            let absolute = |(line, col): (usize, usize)| (line + base, col);
            let mut matcher = Matcher::new(pattern, &window, &context, MATCH_TIME_LIMIT);
            while current <= last && current < count && current < end {
                let line = current - base;
                let next_line = (current + 1, 0, None);
                let Some(found) = matcher.match_from(line, col)? else {
                    (current, col, previous_end) = next_line;
                    continue;
                };
                let len = matcher.line_len(line);
                let (start, stop) = (absolute(found.start), absolute(found.end));
                // An empty match where the last one ended is passed over.
                if start == stop && previous_end == Some(stop) {
                    if col >= len {
                        (current, col, previous_end) = next_line;
                        continue;
                    }
                    col = matcher.next_col(line, found.start.1);
                    if col >= len && !multiline {
                        (current, col, previous_end) = next_line;
                    }
                    continue;
                }
                let groups = match with_groups {
                    true => Some(Box::new(matcher.captures(found)?)),
                    false => None,
                };
                matches.push(SubstituteMatch {
                    start,
                    end: stop,
                    groups,
                });
                previous_end = Some(stop);
                // A match that reaches another line is followed there, with or
                // without `g`.
                if stop.0 > current {
                    (current, col) = stop;
                    continue;
                }
                col = stop.1;
                if !global || (col >= len && !multiline) {
                    (current, col, previous_end) = next_line;
                }
            }
            if current <= last && current < count && self.interrupt_typed() {
                return Err(PatternError::new("Interrupted"));
            }
        }
        Ok(matches)
    }

    /// Replace `matches`, which are in order and in the buffer's present
    /// lines. Each run of lines the matches touch is one change.
    pub(crate) fn apply_substitutions(
        &mut self,
        replacement: &Replacement,
        matches: &[SubstituteMatch],
    ) -> Substituted {
        let mut done = Substituted::default();
        let mut next = 0;
        while next < matches.len() {
            let buffer = &self.buffers[self.current_buffer_idx];
            let count = buffer.addressable_line_count();
            let added_before = done.added_lines;
            let shift = |line: usize| line.saturating_add_signed(added_before);
            let first = shift(matches[next].start.0);
            let mut last = first;
            let mut until = next;
            while until < matches.len() && shift(matches[until].start.0) <= last {
                last = last.max(shift(matches[until].end.0).min(count.saturating_sub(1)));
                until += 1;
            }

            let mut old = String::new();
            let mut line_starts = Vec::new();
            for line in first..=last {
                line_starts.push(old.len());
                if let Some(text) = buffer.line(line) {
                    old.extend(text.chunks());
                }
            }
            let line_break = if buffer.has_dos_cr(first) {
                "\r\n"
            } else {
                "\n"
            };

            let mut new = String::with_capacity(old.len());
            let mut copied = 0;
            // Line breaks of `new` counted so far, and where.
            let (mut breaks, mut counted) = (0, 0);
            let mut takes_final_break = false;
            for found in &matches[next..until] {
                let at = |(line, byte): Position| {
                    offset(&line_starts, first, old.len(), (shift(line), byte))
                };
                let (start, end) = (at(found.start), at(found.end).max(at(found.start)));
                takes_final_break |= shift(found.end.0) >= count;
                new.push_str(&old[copied..start]);
                let mut replaced = String::new();
                replacement.expand(
                    |group| match (&found.groups, group) {
                        (_, 0) => &old[start..end],
                        (Some(groups), group) => groups[group].as_deref().unwrap_or(""),
                        (None, _) => "",
                    },
                    &mut replaced,
                );
                if line_break == "\n" {
                    new.push_str(&replaced);
                } else {
                    new.push_str(&replaced.replace('\r', "").replace('\n', line_break));
                }
                copied = end;
                breaks += new[counted..].matches('\n').count();
                counted = new.len();
                let line_start = new.rfind('\n').map_or(0, |at| at + 1);
                done.end = (first + breaks, new.len() - line_start);
                done.last_line = done.end.0;
                done.substitutions += 1;
            }
            new.push_str(&old[copied..]);
            if takes_final_break {
                new.push_str(line_break);
            }

            // The change leaves out the last line break when both have it.
            let old_text = old.strip_suffix('\n').unwrap_or(&old);
            let new_text = match old.ends_with('\n') {
                true => new.strip_suffix('\n').unwrap_or(&new),
                false => new.as_str(),
            };
            let added =
                new_text.matches('\n').count() as isize - old_text.matches('\n').count() as isize;
            self.record_change(
                Change::new(first, 0, old_text.to_string(), new_text.to_string())
                    .with_mark_effect(MarkEffect::Substituted),
            );
            self.buffers[self.current_buffer_idx].apply_change(first, 0, old_text, new_text);

            done.first_line.get_or_insert(first);
            done.lines += 1;
            done.added_lines += added;
            next = until;
        }
        if done.substitutions > 0 {
            self.mark_buffer_modified(self.current_buffer_idx);
        }
        done
    }

    /// Where a substitute leaves the undo cursor, the cursor and `'[` `']`.
    pub(crate) fn settle_substitute(
        &mut self,
        done: &Substituted,
        (first, last): (usize, usize),
        end: ConfirmEnd,
    ) {
        if done.substitutions == 0 {
            return;
        }
        let last_line = self.buffer().addressable_line_count().saturating_sub(1);
        match end {
            ConfirmEnd::All => {
                self.cursor.line = done.last_line.min(last_line);
                self.cursor.col = self.find_first_non_blank(self.cursor.line);
            }
            ConfirmEnd::Replaced => {
                self.cursor.line = done.last_line.min(last_line);
                self.cursor.col = 0;
            }
            ConfirmEnd::Left => {}
        }
        let last = last.saturating_add_signed(done.added_lines).min(last_line);
        self.undo_stack
            .set_op_marks((first.min(last), 0), (last, 0));
    }

    /// Tell undo that the first change of a command line is at `line`, `col`.
    pub(crate) fn anchor_ex_change(&mut self, line: usize, col: usize) {
        self.undo_stack.anchor_first_change_at(line, col);
    }

    /// Move to the next match the `c` flag asks about and ask.
    pub(crate) fn ask_substitute(&mut self) {
        let Some(confirm) = &self.substitute_confirm else {
            return;
        };
        let found = confirm.current_match(confirm.next);
        let question = format!(
            "replace with {} (y/n/a/q/l/^E/^Y)?",
            confirm.typed_replacement
        );
        let buffer = self.buffer();
        let chars = |(line, byte): Position| {
            let text = SearchText::line(buffer, line);
            let end = byte.min(text.len());
            (line, text[..end].chars().count())
        };
        let start = chars(found.start);
        let end = chars(found.end);
        let mut segments = Vec::new();
        for line in start.0..=end.0.min(buffer.addressable_line_count().saturating_sub(1)) {
            let from = if line == start.0 { start.1 } else { 0 };
            let to = if line < end.0 {
                buffer.line_len(line) + 1
            } else {
                end.1.max(from + usize::from(start == end))
            };
            if to > from {
                segments.push((line, from, to));
            }
        }
        let asked = (buffer.id(), buffer.version());
        self.cursor.line = start.0;
        self.cursor.col = start.1;
        self.clamp_cursor();
        self.scroll_to_cursor();
        if let Some(confirm) = &mut self.substitute_confirm {
            confirm.asked = asked;
        }
        self.search_matches = segments;
        self.search_multiline_matches.clear();
        self.set_status(question);
        self.render_damage.mark_full();
    }

    /// Answer the `c` flag's question with `key`. Returns how the questions
    /// ended once there are no more.
    pub(crate) fn answer_substitute(&mut self, key: char) -> Option<ConfirmEnd> {
        let mut confirm = self.substitute_confirm.take()?;
        let left = confirm.matches.len() - confirm.next;
        let replace = match key {
            'y' | 'l' => 1,
            'a' => left,
            _ => 0,
        };
        if replace > 0 {
            let matches: Vec<_> = (confirm.next..confirm.next + replace)
                .map(|index| confirm.current_match(index))
                .collect();
            let before = confirm.matches[confirm.next + replace - 1].end;
            let first = matches[0].start.0;
            self.anchor_substitute(first);
            let done = self.apply_substitutions(&confirm.replacement, &matches);
            confirm.moved = Some((before, done.end));
            // A line already counted is not counted again.
            let same_line = confirm.done.substitutions > 0 && confirm.done.last_line == first;
            confirm.done.add(done);
            confirm.done.lines -= usize::from(same_line);
        }
        confirm.next += match key {
            'y' | 'n' => 1,
            'a' | 'l' | 'q' => left,
            _ => 0,
        };
        let end = match key {
            'a' => Some(ConfirmEnd::All),
            'l' => Some(ConfirmEnd::Replaced),
            'q' => Some(ConfirmEnd::Left),
            'y' if confirm.next >= confirm.matches.len() => Some(ConfirmEnd::Replaced),
            'n' if confirm.next >= confirm.matches.len() => Some(ConfirmEnd::Left),
            _ => None,
        };
        self.substitute_confirm = Some(confirm);
        if end.is_none() {
            self.ask_substitute();
        }
        end
    }

    /// Close the `c` flag's questions and hand back what was to run after.
    pub(crate) fn finish_substitute_confirm(&mut self, end: ConfirmEnd) -> Option<ExRun> {
        let confirm = self.substitute_confirm.take()?;
        self.settle_substitute(&confirm.done, confirm.lines, end);
        self.clamp_cursor();
        self.scroll_to_cursor();
        self.search_matches.clear();
        self.clear_status();
        self.render_damage.mark_full();
        let mut run = confirm.run?;
        run.count_substitutions(&confirm.done);
        Some(run)
    }
}
