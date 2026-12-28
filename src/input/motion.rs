use super::FindCharType;
use super::char_motion::{next_character, previous_character};
use crate::editor::text_object::{NUL, Pos, Walker, is_blank};
use crate::editor::{Buffer, ClosedFolds, Mode};

/// Represents a motion that can move the cursor
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    // Character motions
    Left,
    Right,
    Up,
    Down,
    NextCharacter, // <Space>
    /// `<BS>`.
    PreviousCharacter {
        takes_line_break: bool,
    },
    /// `<C-End>`: the last character of the line a count names, or of the buffer.
    BufferEnd(Option<usize>),
    /// `]'` `` ]` `` `['` `` [` ``: the next or previous lowercase mark.
    NextMark {
        forward: bool,
        linewise: bool,
    },
    /// The `gc` text object, the comment lines around the cursor.
    CommentBlock,
    DisplayLineUp,            // gk - up one display line when wrap is enabled
    DisplayLineDown,          // gj - down one display line when wrap is enabled
    DisplayLineStart,         // g0 - start of current display line
    DisplayLineEnd,           // g$ - end of current display line
    DisplayLineFirstNonBlank, // g^ - first non-blank of current display line

    // Word motions
    WordForward,        // w
    WordBackward,       // b
    WordEnd,            // e
    WordEndBackward,    // ge
    BigWordForward,     // W
    BigWordBackward,    // B
    BigWordEnd,         // E
    BigWordEndBackward, // gE

    // Line motions
    LineStart,             // 0
    FirstNonBlank,         // ^
    LinewiseFirstNonBlank, // _ - first non-blank [count-1] lines down
    LineEnd,               // $
    LastNonBlank,          // g_ - last non-blank, [count-1] lines downward
    ToColumn,              // | - to column [count]
    MiddleOfLine,          // gM - middle of the line's text
    NextLineFirstNonBlank, // +
    PrevLineFirstNonBlank, // -

    // File motions
    FileStart,          // gg
    FileEnd,            // G
    GotoLine(usize),    // {count}G
    GotoPercent(usize), // {count}%

    // Screen motions
    HalfPageDown, // Ctrl-d
    HalfPageUp,   // Ctrl-u
    PageDown,     // Ctrl-f
    PageUp,       // Ctrl-b
    ScreenTop,    // H - top of screen
    ScreenMiddle, // M - middle of screen
    ScreenBottom, // L - bottom of screen

    // Find char motions
    FindChar(char),           // f{char}
    FindCharBack(char),       // F{char}
    TillChar(char),           // t{char}
    TillCharBack(char),       // T{char}
    RepeatTillChar(char),     // ; or , repeating a till forward
    RepeatTillCharBack(char), // ; or , repeating a till backward

    // Paragraph motions
    ParagraphForward,  // }
    ParagraphBackward, // {

    // Sentence motions
    SentenceForward,  // )
    SentenceBackward, // (

    // Bracket matching
    MatchingBracket, // %

    // Section motions (Vim sections: a '{' in the first column starts a
    // section, a '}' in the first column ends one)
    SectionForward,     // ]]
    SectionBackward,    // [[
    SectionEndForward,  // ][
    SectionEndBackward, // []

    // Unmatched-bracket motions (jump out of the enclosing {} or () block)
    UnmatchedOpenBrace,  // [{
    UnmatchedCloseBrace, // ]}
    UnmatchedOpenParen,  // [(
    UnmatchedCloseParen, // ])

    // gm - middle of the screen line (handled in Editor::apply_motion where
    // pane width is available, like the other display-line motions)
    DisplayLineMiddle,

    // ]m [m ]M [M - tree-sitter function boundaries (handled in
    // Editor::apply_motion / motion_region where the parse tree lives; see
    // src/method_motion.rs for the deliberate Vim deviation)
    Method(crate::method_motion::MethodBoundary),

    NextFold,     // zj
    PreviousFold, // zk
    FoldStart,    // [z
    FoldEnd,      // ]z

    // go - go to the [count]'th byte of the buffer (1-based, default 1)
    GoToByte,

    /// Where a search after an operator ended (`d/pat`, `cn`, `y*`).
    SearchMatch {
        line: usize,
        col: usize,
        linewise: bool,
        inclusive: bool,
    },

    /// An end the editor worked out: a click, or the last line of a doubled
    /// operator with a forced kind.
    Place {
        line: usize,
        col: usize,
        linewise: bool,
        inclusive: bool,
    },
}

impl Motion {
    /// Whether the motion covers whole lines under an operator (:h linewise):
    /// `dj` deletes two lines, `yG` yanks to the end linewise.
    pub(crate) fn is_linewise(self) -> bool {
        matches!(
            self,
            Motion::Up
                | Motion::Down
                | Motion::LinewiseFirstNonBlank
                | Motion::NextLineFirstNonBlank
                | Motion::PrevLineFirstNonBlank
                | Motion::FileStart
                | Motion::FileEnd
                | Motion::GotoLine(_)
                | Motion::GotoPercent(_)
                | Motion::ScreenTop
                | Motion::ScreenMiddle
                | Motion::ScreenBottom
                | Motion::SearchMatch { linewise: true, .. }
                | Motion::Place { linewise: true, .. }
                | Motion::NextMark { linewise: true, .. }
        )
    }

    /// Whether a delete with this motion goes to `"1` however small it is
    /// (:h quote_number).
    pub(crate) fn numbers_small_deletes(self) -> bool {
        matches!(
            self,
            Motion::MatchingBracket
                | Motion::SentenceForward
                | Motion::SentenceBackward
                | Motion::ParagraphForward
                | Motion::ParagraphBackward
                | Motion::SearchMatch { .. }
        )
    }

    /// Whether the character the motion ends on belongs to it (:h inclusive).
    /// Motions whose answer depends on where they land say so themselves.
    pub(crate) fn is_inclusive(self) -> bool {
        matches!(
            self,
            Motion::WordEnd
                | Motion::BigWordEnd
                | Motion::WordEndBackward
                | Motion::BigWordEndBackward
                | Motion::SearchMatch {
                    inclusive: true,
                    ..
                }
                | Motion::Place {
                    inclusive: true,
                    ..
                }
                | Motion::LineEnd
                | Motion::BufferEnd(_)
                | Motion::DisplayLineEnd
                | Motion::LastNonBlank
                | Motion::FindChar(_)
                | Motion::TillChar(_)
                | Motion::RepeatTillChar(_)
                | Motion::MatchingBracket
        )
    }
}

/// What a motion is for, which decides where it can end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MotionUse {
    /// Moving the Normal mode cursor.
    Move,
    /// Extending a Visual selection, which can take a line break.
    Select,
    /// Giving an operator its range.
    Operate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MotionEnd {
    pub line: usize,
    pub col: usize,
    pub inclusive: bool,
    /// The cursor moved, but the motion still failed: a word motion ran out
    /// of buffer part way through its count.
    pub fails: bool,
}

const MATCH_PAIRS: &[(char, char)] = &[('(', ')'), ('[', ']'), ('{', '}')];
const MATCH_PAIRS_WITH_ANGLES: &[(char, char)] = &[('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];

/// The pairs `%` knows: Vim's default 'matchpairs', and `<:>` for the
/// languages Neovim's file type plugins add it to.
pub(crate) fn match_pairs(language: Option<&str>) -> &'static [(char, char)] {
    match language {
        Some("html" | "markdown" | "php" | "rust") => MATCH_PAIRS_WITH_ANGLES,
        _ => MATCH_PAIRS,
    }
}

/// Where `motion` ends, or None when it fails: the cursor then stays and an
/// operator is cancelled. A count that runs out part way through `w` or `e`
/// still moves, and under an operator they never fail.
pub(crate) fn motion_end(
    buffer: &Buffer,
    motion: Motion,
    line: usize,
    col: usize,
    count: usize,
    text_rows: usize,
    motion_use: MotionUse,
    folds: &ClosedFolds,
    pairs: &[(char, char)],
) -> Option<MotionEnd> {
    let count = count.max(1);
    let operate = motion_use == MotionUse::Operate;
    let start = Pos { line, col };
    let mut walker = Walker::new(buffer, start, None, Mode::Normal);
    walker.folds = folds.clone();
    let big = matches!(
        motion,
        Motion::BigWordForward
            | Motion::BigWordBackward
            | Motion::BigWordEnd
            | Motion::BigWordEndBackward
    );

    let mut fails = false;
    let inclusive = match motion {
        Motion::WordForward | Motion::BigWordForward => {
            fails = !walker.fwd_word(big, count, operate) && !operate;
            if fails && walker.cursor == start {
                return None;
            }
            false
        }
        Motion::WordEnd | Motion::BigWordEnd => {
            fails = !walker.end_word(big, count, false, false) && !operate;
            if fails && walker.cursor == start {
                return None;
            }
            true
        }
        Motion::WordBackward | Motion::BigWordBackward => {
            fails = !walker.bck_word(big, count, false);
            if fails && (operate || walker.cursor == start) {
                return None;
            }
            false
        }
        Motion::WordEndBackward | Motion::BigWordEndBackward => {
            fails = !walker.bckend_word(big, count, false);
            if fails && (operate || walker.cursor == start) {
                return None;
            }
            true
        }
        Motion::SentenceForward | Motion::SentenceBackward => {
            if !walker.findsent(motion == Motion::SentenceForward, count) {
                return None;
            }
            false
        }
        Motion::ParagraphForward => {
            return find_paragraph(&walker, line, true, count, NUL, false);
        }
        Motion::ParagraphBackward => {
            return find_paragraph(&walker, line, false, count, NUL, false);
        }
        Motion::SectionForward
        | Motion::SectionBackward
        | Motion::SectionEndForward
        | Motion::SectionEndBackward => {
            let forward = matches!(motion, Motion::SectionForward | Motion::SectionEndForward);
            let brace = if matches!(motion, Motion::SectionForward | Motion::SectionBackward) {
                '{'
            } else {
                '}'
            };
            // `]]` under an operator also stops below a `}` (:h ]]).
            let also_close = operate && motion == Motion::SectionForward;
            let mut end = find_paragraph(&walker, line, forward, count, brace, also_close)?;
            if !operate {
                let indent = walker.indent(end.line);
                end.col = buffer.char_start(end.line, indent.min(buffer.last_char_col(end.line)));
            }
            return Some(end);
        }
        Motion::NextCharacter => {
            return next_character(buffer, line, col, count, motion_use);
        }
        Motion::PreviousCharacter { takes_line_break } => {
            return previous_character(buffer, line, col, count, motion_use, takes_line_break);
        }
        // Under an operator `l` can take the last character of the line.
        Motion::Right if operate => {
            return Some(MotionEnd {
                line,
                col: buffer.col_forward(line, col, count),
                inclusive: false,
                fails: false,
            });
        }
        _ => {
            let (line, col) = match motion {
                Motion::MatchingBracket => find_matching_bracket(buffer, line, col, pairs)?,
                _ => fixed_target(buffer, motion, line, col, count, text_rows, folds)?,
            };
            let inside = operate
                && matches!(
                    motion,
                    Motion::TillCharBack(_) | Motion::RepeatTillCharBack(_)
                );
            let col = if inside {
                col
            } else {
                buffer.char_start(line, col)
            };
            return Some(MotionEnd {
                line,
                col,
                inclusive: motion.is_inclusive(),
                fails: false,
            });
        }
    };

    let mut end = MotionEnd {
        line: walker.cursor.line,
        col: walker.cursor.col,
        inclusive,
        fails,
    };
    // Neovim's `adjust_cursor`: only a selection stays on the line break.
    if motion_use != MotionUse::Select && end.col > 0 && end.col >= walker.len(end.line) {
        end.col = buffer.last_char_col(end.line);
        end.inclusive = true;
    }
    Some(end)
}

/// Neovim's `findpar`: `{`, `}` and the section motions. None when the buffer
/// ends before the count does.
fn find_paragraph(
    walker: &Walker,
    line: usize,
    forward: bool,
    count: usize,
    boundary: char,
    also_close: bool,
) -> Option<MotionEnd> {
    let last_line = walker.line_count().saturating_sub(1);
    let mut current = line;
    for remaining in (0..count).rev() {
        let mut passed_text = false;
        let mut moved = false;
        loop {
            passed_text |= walker.len(current) > 0;
            if moved && passed_text && walker.starts_block(current, boundary, also_close) {
                break;
            }
            if !moved && let Some((first, last)) = walker.folds.containing(current) {
                current = if forward { last.min(last_line) } else { first };
            }
            let next = if forward {
                (current < last_line).then(|| current + 1)
            } else {
                current.checked_sub(1)
            };
            match next {
                Some(next) => current = next,
                None if remaining > 0 => return None,
                None => break,
            }
            moved = true;
        }
    }
    if also_close
        && walker.gchar(Pos {
            line: current,
            col: 0,
        }) == '}'
    {
        current += 1;
    }

    // Forward motions that reach the last line take all of it.
    let len = walker.len(current.min(last_line));
    let takes_last_line = forward && boundary != '}' && current == last_line && len > 0;
    let col = if takes_last_line {
        walker.buf.last_char_col(last_line)
    } else {
        0
    };
    Some(MotionEnd {
        line: current.min(last_line),
        col,
        inclusive: takes_last_line,
        fails: false,
    })
}

/// Find the position after applying a motion
/// Returns (line, col) or None if motion is invalid
pub fn apply_motion(
    buffer: &Buffer,
    motion: Motion,
    line: usize,
    col: usize,
    count: usize,
    text_rows: usize,
) -> Option<(usize, usize)> {
    let folds = ClosedFolds::default();
    motion_end(
        buffer,
        motion,
        line,
        col,
        count,
        text_rows,
        MotionUse::Move,
        &folds,
        match_pairs(None),
    )
    .map(|end| (end.line, end.col))
}

/// The line `$` and `g_` go to: `count - 1` lines down, as far as the buffer
/// goes. A count asking to go down from the last line fails.
fn line_of_count(buffer: &Buffer, line: usize, count: usize, folds: &ClosedFolds) -> Option<usize> {
    let last_line = last_addressable_line(buffer);
    match count.saturating_sub(1) {
        0 => Some(line),
        _ if folds.end(line) >= last_line => None,
        down => Some(folds.down(line, down, last_line)),
    }
}

/// The motions that end in the same place whatever they are for.
fn fixed_target(
    buffer: &Buffer,
    motion: Motion,
    line: usize,
    col: usize,
    count: usize,
    text_rows: usize,
    folds: &ClosedFolds,
) -> Option<(usize, usize)> {
    match motion {
        Motion::Left => Some((line, buffer.col_backward(line, col, count))),

        Motion::Right => {
            let new_col = buffer.col_forward(line, col, count);
            Some((line, new_col.min(buffer.last_char_col(line))))
        }

        Motion::Up => Some((folds.up(line, count), col)),

        Motion::Down => Some((folds.down(line, count, last_addressable_line(buffer)), col)),

        Motion::DisplayLineUp => Some((folds.up(line, count), col)),

        Motion::DisplayLineDown => {
            Some((folds.down(line, count, last_addressable_line(buffer)), col))
        }

        Motion::DisplayLineStart => Some((line, 0)),

        Motion::DisplayLineEnd => Some((line, buffer.last_char_col(line))),

        Motion::DisplayLineFirstNonBlank => {
            let first_non_blank = find_first_non_blank(buffer, line);
            Some((line, first_non_blank))
        }

        Motion::LineStart => Some((line, 0)),

        Motion::FirstNonBlank => {
            let first_non_blank = find_first_non_blank(buffer, line);
            Some((line, first_non_blank))
        }

        Motion::LinewiseFirstNonBlank => {
            let advance = count.saturating_sub(1);
            let last_line = last_addressable_line(buffer);
            if advance > 0 && folds.end(line) >= last_line {
                return None;
            }
            let target = match advance {
                0 => line,
                _ => folds.down(line, advance, last_line),
            };
            let len = buffer.line_len(target);
            // :help _ skips spaces and tabs, landing on the last character
            // of a line that contains only blanks.
            let first = (0..len)
                .find(|&column| !matches!(buffer.char_at(target, column), Some(' ' | '\t')))
                .unwrap_or(len.saturating_sub(1));
            Some((target, first))
        }

        Motion::LineEnd => {
            let target_line = line_of_count(buffer, line, count, folds)?;
            Some((target_line, buffer.last_char_col(target_line)))
        }

        Motion::LastNonBlank => {
            // Like $, a count moves [count-1] lines downward first (Vim g_).
            let target_line = line_of_count(buffer, line, count, folds)?;
            Some((target_line, find_last_non_blank(buffer, target_line)))
        }

        Motion::ToColumn | Motion::MiddleOfLine => None,

        Motion::NextFold | Motion::PreviousFold | Motion::FoldStart | Motion::FoldEnd => None,

        Motion::BufferEnd(target) => {
            let last_line = last_addressable_line(buffer);
            let target_line =
                target.map_or(last_line, |line| line.saturating_sub(1).min(last_line));
            Some((target_line, buffer.last_char_col(target_line)))
        }

        // `motion_end` steps the characters itself, and the marks and the
        // comment parts belong to the editor.
        Motion::NextCharacter
        | Motion::PreviousCharacter { .. }
        | Motion::NextMark { .. }
        | Motion::CommentBlock => None,

        Motion::DisplayLineMiddle => {
            // Screen-aware handling lives in Editor::apply_motion; operator
            // ranges would need the pane width, so the motion fails there
            // rather than computing a wrong range.
            None
        }

        Motion::Method(_) => {
            // Needs the parse tree; resolved in Editor::apply_motion and
            // Editor::motion_region, which both hold self.syntax.
            None
        }

        Motion::SearchMatch { line, col, .. } | Motion::Place { line, col, .. } => {
            Some((line, col))
        }

        Motion::GoToByte => {
            // Vim go: cursor to the [count]'th byte, newlines included.
            let (target_line, target_col) = buffer.byte_to_line_col(count.saturating_sub(1));
            Some((target_line, target_col))
        }

        Motion::UnmatchedOpenBrace => find_unmatched_backward(buffer, line, col, '{', '}', count),
        Motion::UnmatchedCloseBrace => find_unmatched_forward(buffer, line, col, '{', '}', count),
        Motion::UnmatchedOpenParen => find_unmatched_backward(buffer, line, col, '(', ')', count),
        Motion::UnmatchedCloseParen => find_unmatched_forward(buffer, line, col, '(', ')', count),

        Motion::NextLineFirstNonBlank => {
            let target_line = folds.down(line, count, last_addressable_line(buffer));
            let first_non_blank = find_first_non_blank(buffer, target_line);
            Some((target_line, first_non_blank))
        }

        Motion::PrevLineFirstNonBlank => {
            let target_line = folds.up(line, count);
            let first_non_blank = find_first_non_blank(buffer, target_line);
            Some((target_line, first_non_blank))
        }

        Motion::FileStart => Some((0, 0)),

        Motion::FileEnd => {
            let last_line = last_addressable_line(buffer);
            Some((last_line, 0))
        }

        Motion::GotoLine(target) => {
            let target_line = target.saturating_sub(1).min(last_addressable_line(buffer));
            Some((target_line, 0))
        }

        Motion::GotoPercent(percent) => {
            // :h N% rounds up, and fails above 100.
            if percent > 100 {
                return None;
            }
            let lines = buffer.addressable_line_count();
            let target_line = (percent * lines).div_ceil(100).saturating_sub(1);
            Some((target_line, col))
        }

        Motion::HalfPageDown => Some((
            folds.down(line, text_rows / 2 * count, last_addressable_line(buffer)),
            col,
        )),

        Motion::HalfPageUp => Some((folds.up(line, text_rows / 2 * count), col)),

        Motion::PageDown => Some((
            folds.down(line, text_rows * count, last_addressable_line(buffer)),
            col,
        )),

        Motion::PageUp => Some((folds.up(line, text_rows * count), col)),

        Motion::FindChar(target) => find_char(
            buffer,
            line,
            col,
            FindCharType::Forward,
            target,
            count,
            false,
        ),

        Motion::FindCharBack(target) => find_char(
            buffer,
            line,
            col,
            FindCharType::Backward,
            target,
            count,
            false,
        ),

        Motion::TillChar(target) => find_char(
            buffer,
            line,
            col,
            FindCharType::TillForward,
            target,
            count,
            false,
        ),

        Motion::TillCharBack(target) => find_char(
            buffer,
            line,
            col,
            FindCharType::TillBackward,
            target,
            count,
            false,
        ),

        Motion::RepeatTillChar(target) => find_char(
            buffer,
            line,
            col,
            FindCharType::TillForward,
            target,
            count,
            true,
        ),

        Motion::RepeatTillCharBack(target) => find_char(
            buffer,
            line,
            col,
            FindCharType::TillBackward,
            target,
            count,
            true,
        ),

        Motion::ScreenTop => {
            // H - move to top of screen
            // Note: This requires the caller to provide viewport_offset (first visible line)
            // Since we don't have access to that here, we return (0, col) as placeholder
            // The actual implementation should be handled in terminal.rs where viewport info is available
            Some((0, col))
        }

        Motion::ScreenMiddle => {
            // M - move to middle of screen
            // Similar to ScreenTop, needs viewport info from caller
            let middle = text_rows / 2;
            Some((middle, col))
        }

        Motion::ScreenBottom => {
            // L - move to bottom of screen
            // Similar to ScreenTop, needs viewport info from caller
            let bottom = text_rows.saturating_sub(1);
            Some((bottom, col))
        }

        Motion::MatchingBracket
        | Motion::WordForward
        | Motion::WordBackward
        | Motion::WordEnd
        | Motion::WordEndBackward
        | Motion::BigWordForward
        | Motion::BigWordBackward
        | Motion::BigWordEnd
        | Motion::BigWordEndBackward
        | Motion::ParagraphForward
        | Motion::ParagraphBackward
        | Motion::SentenceForward
        | Motion::SentenceBackward
        | Motion::SectionForward
        | Motion::SectionBackward
        | Motion::SectionEndForward
        | Motion::SectionEndBackward => None,
    }
}

/// Where the first bracket of `pairs` on or after the cursor has its match.
fn find_matching_bracket(
    buffer: &Buffer,
    line: usize,
    col: usize,
    pairs: &[(char, char)],
) -> Option<(usize, usize)> {
    let (bracket_col, open, close, forward) = (col..buffer.line_len(line)).find_map(|col| {
        let ch = buffer.char_at(line, col)?;
        pairs.iter().find_map(|&(open, close)| {
            (ch == open || ch == close).then_some((col, open, close, ch == open))
        })
    })?;

    if forward {
        find_matching_forward(buffer, line, bracket_col, open, close)
    } else {
        find_matching_backward(buffer, line, bracket_col, close, open)
    }
}

/// Vim [{ / [(: scan backward from before the cursor for the [count]'th
/// unmatched `open`, or the outermost one when there are fewer. Pairs that
/// close between the cursor and the candidate cancel out; like Vim, the motion
/// fails (None) when nothing encloses the cursor. Purely textual — strings and comments are not special.
fn find_unmatched_backward(
    buffer: &Buffer,
    line: usize,
    col: usize,
    open: char,
    close: char,
    count: usize,
) -> Option<(usize, usize)> {
    let mut depth = 0usize;
    let mut remaining = count.max(1);
    let mut outermost = None;
    let mut current_line = line;
    // Exclusive upper bound: the char under the cursor is never a candidate.
    let mut end_col = col;
    loop {
        for c in (0..end_col).rev() {
            match buffer.char_at(current_line, c) {
                Some(ch) if ch == close => depth += 1,
                Some(ch) if ch == open => {
                    if depth == 0 {
                        remaining -= 1;
                        outermost = Some((current_line, c));
                        if remaining == 0 {
                            return outermost;
                        }
                    } else {
                        depth -= 1;
                    }
                }
                _ => {}
            }
        }
        if current_line == 0 {
            return outermost;
        }
        current_line -= 1;
        end_col = buffer.line_len(current_line);
    }
}

/// Vim ]} / ]): scan forward from after the cursor for the [count]'th
/// unmatched `close`. Mirror of [`find_unmatched_backward`].
fn find_unmatched_forward(
    buffer: &Buffer,
    line: usize,
    col: usize,
    open: char,
    close: char,
    count: usize,
) -> Option<(usize, usize)> {
    let total_lines = buffer.len_lines();
    let mut depth = 0usize;
    let mut remaining = count.max(1);
    let mut outermost = None;
    for current_line in line..total_lines {
        // The char under the cursor is never a candidate.
        let start_col = if current_line == line { col + 1 } else { 0 };
        for c in start_col..buffer.line_len(current_line) {
            match buffer.char_at(current_line, c) {
                Some(ch) if ch == open => depth += 1,
                Some(ch) if ch == close => {
                    if depth == 0 {
                        remaining -= 1;
                        outermost = Some((current_line, c));
                        if remaining == 0 {
                            return outermost;
                        }
                    } else {
                        depth -= 1;
                    }
                }
                _ => {}
            }
        }
    }
    outermost
}

/// Search forward for matching bracket
fn find_matching_forward(
    buffer: &Buffer,
    start_line: usize,
    start_col: usize,
    open: char,
    close: char,
) -> Option<(usize, usize)> {
    let total_lines = buffer.len_lines();
    let mut depth = 0;

    for l in start_line..total_lines {
        let line_len = buffer.line_len(l);
        let start_c = if l == start_line { start_col } else { 0 };

        for c in start_c..line_len {
            if let Some(ch) = buffer.char_at(l, c) {
                if ch == open {
                    depth += 1;
                } else if ch == close {
                    depth -= 1;
                    if depth == 0 {
                        return Some((l, c));
                    }
                }
            }
        }
    }
    None
}

/// Search backward for matching bracket
fn find_matching_backward(
    buffer: &Buffer,
    start_line: usize,
    start_col: usize,
    close: char,
    open: char,
) -> Option<(usize, usize)> {
    let mut depth = 0;

    for l in (0..=start_line).rev() {
        let line_len = buffer.line_len(l);
        let end_c = if l == start_line {
            start_col
        } else {
            line_len.saturating_sub(1)
        };

        if line_len == 0 {
            continue;
        }

        for c in (0..=end_c).rev() {
            if let Some(ch) = buffer.char_at(l, c) {
                if ch == close {
                    depth += 1;
                } else if ch == open {
                    depth -= 1;
                    if depth == 0 {
                        return Some((l, c));
                    }
                }
            }
        }
    }
    None
}

/// Inclusive end position for the `cw`/`cW` special case (:h cw): when the
/// cursor is on a non-blank, change stops at the end of the word instead of
/// covering the trailing whitespace `w` spans. Not the same as `ce` — Vim's
/// end_word "stop" flag means a cursor already on the last char of a word
/// consumes the first count standing still, so `cw` there changes only that
/// char. Returns None on whitespace or an empty line, where `cw` keeps the
/// normal exclusive `w` range.
pub fn change_word_end(
    buffer: &Buffer,
    line: usize,
    col: usize,
    count: usize,
    big_word: bool,
) -> Option<(usize, usize)> {
    let mut walker = Walker::new(buffer, Pos { line, col }, None, Mode::Normal);
    if walker.class(big_word) == 0 {
        return None;
    }
    walker.end_word(big_word, count.max(1), true, false);
    let end = walker.cursor;
    let last = walker.len(end.line).saturating_sub(1);
    Some((end.line, end.col.min(last)))
}

/// Find the first non-blank character on a line
fn find_first_non_blank(buffer: &Buffer, line: usize) -> usize {
    let line_len = buffer.line_len(line);
    for c in 0..line_len {
        if let Some(ch) = buffer.char_at(line, c) {
            if !is_blank(ch) {
                return c;
            }
        }
    }
    0
}

/// Vim g_: a character is blank when its first code point is.
fn find_last_non_blank(buffer: &Buffer, line: usize) -> usize {
    let line_len = buffer.line_len(line);
    for c in (0..line_len).rev() {
        if let Some(ch) = buffer.char_at(line, c) {
            if !is_blank(ch) && buffer.starts_character(line, c) {
                return c;
            }
        }
    }
    0
}

pub(crate) fn last_addressable_line(buffer: &Buffer) -> usize {
    buffer.addressable_line_count().saturating_sub(1)
}

/// Where `f`/`F`/`t`/`T` lands on `line`, or None when there are fewer than
/// `count` matches. A till next to its target succeeds without moving.
///
/// `repeat` marks `;` and `,`: a till with a count of 1 then skips the
/// adjacent character, or it could never move again (:h cpo-;).
///
/// The target is a whole character: `f` does not find a base that has
/// combining characters. `T` stops one code point past the target, which under
/// an operator is still inside a target of several.
fn find_char(
    buffer: &Buffer,
    line: usize,
    col: usize,
    find: FindCharType,
    target: char,
    count: usize,
    repeat: bool,
) -> Option<(usize, usize)> {
    let till = matches!(find, FindCharType::TillForward | FindCharType::TillBackward);
    let skip = usize::from(repeat && till && count == 1);
    let is_target =
        |c: &usize| buffer.char_at(line, *c) == Some(target) && buffer.starts_character(line, *c);
    let nth = count.checked_sub(1)?;

    let len = buffer.line_len(line);

    let found = match find {
        FindCharType::Forward | FindCharType::TillForward => {
            (buffer.col_forward(line, col, 1 + skip)..len)
                .filter(is_target)
                .nth(nth)
                .map(|found| {
                    if till {
                        buffer.col_backward(line, found, 1)
                    } else {
                        found
                    }
                })
        }
        FindCharType::Backward | FindCharType::TillBackward => {
            (0..buffer.col_backward(line, col.min(len), skip))
                .rev()
                .filter(is_target)
                .nth(nth)
                .map(|found| if till { found + 1 } else { found })
        }
    };
    found.map(|found| (line, found))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buffer_with(content: &str) -> Buffer {
        let mut buffer = Buffer::new();
        buffer.insert_str(0, 0, content);
        buffer.dirty = false;
        buffer
    }

    #[test]
    fn file_end_ignores_trailing_empty_rope_line() {
        let buffer = buffer_with("alpha\nbeta\ngamma\n");

        let position = apply_motion(&buffer, Motion::FileEnd, 0, 0, 1, 24);

        assert_eq!(position, Some((2, 0)));
    }

    #[test]
    fn goto_line_beyond_eof_ignores_trailing_empty_rope_line() {
        let content = (1..=30)
            .map(|line| format!("line {line:02}\n"))
            .collect::<String>();
        let buffer = buffer_with(&content);

        let position = apply_motion(&buffer, Motion::GotoLine(999), 0, 0, 1, 22);

        assert_eq!(position, Some((29, 0)));
    }

    #[test]
    fn downward_motions_ignore_trailing_empty_rope_line() {
        let buffer = buffer_with("alpha\nbeta\n");

        for motion in [
            Motion::Down,
            Motion::DisplayLineDown,
            Motion::NextLineFirstNonBlank,
            Motion::HalfPageDown,
            Motion::PageDown,
        ] {
            let position = apply_motion(&buffer, motion, 1, 0, 1, 24);

            assert_eq!(position, Some((1, 0)), "motion={motion:?}");
        }
    }

    #[test]
    fn downward_motions_reach_real_final_blank_line() {
        let buffer = buffer_with("alpha\nbeta\n\n");

        for motion in [
            Motion::Down,
            Motion::DisplayLineDown,
            Motion::NextLineFirstNonBlank,
            Motion::HalfPageDown,
            Motion::PageDown,
        ] {
            let position = apply_motion(&buffer, motion, 1, 0, 1, 24);

            assert_eq!(position, Some((2, 0)), "motion={motion:?}");
        }
    }

    #[test]
    fn change_word_end_stops_at_current_word_end() {
        // cols: a0 b1 c2 _3 d4 e5 f6 _7 _8 #9
        let buffer = buffer_with("abc def  # text\n");

        // mid-word: end of the current word, not the trailing spaces
        assert_eq!(change_word_end(&buffer, 0, 4, 1, false), Some((0, 6)));
        // already on the last char of a word: stand still
        assert_eq!(change_word_end(&buffer, 0, 6, 1, false), Some((0, 6)));
        // counted from a word end: the stand-still consumes the first count
        assert_eq!(change_word_end(&buffer, 0, 6, 2, false), Some((0, 9)));
    }

    #[test]
    fn change_word_end_ignores_whitespace_and_empty_lines() {
        let buffer = buffer_with("abc def\n\nx\n");

        assert_eq!(change_word_end(&buffer, 0, 3, 1, false), None);
        assert_eq!(change_word_end(&buffer, 1, 0, 1, false), None);
    }

    #[test]
    fn change_word_end_big_word_spans_punctuation() {
        let buffer = buffer_with("a.b c.d  e\n");

        assert_eq!(change_word_end(&buffer, 0, 0, 1, true), Some((0, 2)));
        // small-word variant stops at the class boundary instead
        assert_eq!(change_word_end(&buffer, 0, 0, 1, false), Some((0, 0)));
    }
}
