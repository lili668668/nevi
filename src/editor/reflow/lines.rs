//! Neovim's internal formatter (`format_lines` and `internal_format`) with the
//! default 'formatoptions' "tcqj": the lines of a paragraph are joined and then
//! broken at white space to fit a width in screen columns.

use super::comments::{Comments, Leader};
use super::is_blank;
use crate::editor::text_object::{NUL, opens_block};
use crate::grapheme;
use crate::indent::indent_width;
use crate::screen_column;

#[derive(Debug, Clone, Copy)]
pub(super) struct Layout {
    /// The widest a line may be, or zero to only join.
    pub(super) width: usize,
    pub(super) tab_width: usize,
    pub(super) auto_indent: bool,
}

/// Where the text of one old line went.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct LineMove {
    /// The new line, before any break.
    to: usize,
    /// The comment leader taken off before joining.
    leader: usize,
    /// How far joining moved the text, and how many blanks it removed.
    joined: Option<(isize, isize)>,
}

/// A line broken in two: text from column `from` on starts in column `to` of
/// the next line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Break {
    from: usize,
    to: usize,
}

/// The lines that take the place of the ones starting at `first`, and where
/// every position went.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Reflow {
    pub(crate) first: usize,
    pub(super) lines: Vec<String>,
    moves: Vec<LineMove>,
    breaks: Vec<Option<Break>>,
    /// The last place joined or broken, counted from `first`.
    pub(super) changed_at: Option<(usize, usize)>,
}

impl Reflow {
    pub(crate) fn old_len(&self) -> usize {
        self.moves.len()
    }

    pub(crate) fn new_len(&self) -> usize {
        self.lines.len()
    }

    /// Whether a line was broken, which opens a line.
    pub(super) fn breaks_lines(&self) -> bool {
        self.breaks.iter().any(Option::is_some)
    }

    /// Where the position `line`, `col` is now, as Vim's `mark_col_adjust` moves
    /// marks. A column in the white space lost at a break is past its line.
    pub(crate) fn map(&self, line: usize, col: usize) -> (usize, usize) {
        let Some(index) = line.checked_sub(self.first) else {
            return (line, col);
        };
        let Some(&LineMove { to, leader, joined }) = self.moves.get(index) else {
            return (line - self.old_len() + self.new_len(), col);
        };
        let mut col = col.saturating_sub(leader);
        if let Some((delta, blanks)) = joined {
            col = if delta < 0 && col <= delta.unsigned_abs() {
                0
            } else if (col as u128 as i128) < blanks as i128 {
                (delta + blanks).max(0) as usize
            } else {
                col.saturating_add_signed(delta)
            };
        }
        let mut to = to;
        while let Some(&Some(split)) = self.breaks.get(to)
            && col >= split.from
        {
            col = (col - split.from).saturating_add(split.to);
            to += 1;
        }
        (self.first + to, col)
    }
}

/// What a line is to the paragraphs around it.
#[derive(Debug, Clone, Copy)]
struct Kind {
    leader: Option<Leader>,
    /// Blank, only a leader, the end of a comment or an nroff macro.
    separates: bool,
}

struct Formatter<'a> {
    comments: &'a Comments,
    layout: Layout,
    /// The line being filled is `buffer[start..]`.
    buffer: Vec<char>,
    start: usize,
    reflow: Reflow,
}

impl Formatter<'_> {
    fn kind(&self, line: &[char]) -> Kind {
        let leader = self.comments.leader(line);
        let text = &line[leader.map_or(0, |leader| leader.len)..];
        let separates = text.iter().all(|c| is_blank(*c))
            || leader.is_some_and(|leader| self.comments.ends_comment(leader))
            || opens_block(|col| line.get(col).copied().unwrap_or(NUL), NUL, false);
        Kind { leader, separates }
    }

    fn line(&self) -> &[char] {
        &self.buffer[self.start..]
    }

    fn finish_line(&mut self) {
        let line = self.line().iter().collect();
        self.reflow.lines.push(line);
        self.reflow.breaks.push(None);
    }

    /// Append `next` without its comment leader, as `J` would.
    fn join(&mut self, next: &[char], leader: usize, index: usize) {
        let rest = &next[leader..];
        let blanks = rest.iter().take_while(|c| is_blank(**c)).count();
        let text = &rest[blanks..];
        let space = text.first().is_some_and(|&first| first != ')')
            && self.line().last().is_some_and(|c| !is_blank(*c));
        let at = self.line().len() + usize::from(space);
        let to = self.reflow.lines.len();
        self.reflow.moves[index] = LineMove {
            to,
            leader,
            joined: Some((
                at as isize - blanks as isize,
                blanks as isize - isize::from(space),
            )),
        };
        if space {
            self.buffer.push(' ');
        }
        self.buffer.extend_from_slice(text);
        self.reflow.changed_at = Some((to + 1, 0));
    }

    /// Break the line until what is left of it fits.
    fn wrap(&mut self, above: &dyn Fn(usize) -> Option<String>) {
        if self.layout.width == 0 {
            return;
        }
        let mut leaders = true;
        loop {
            let line = &self.buffer[self.start..];
            let leader = leaders.then(|| self.comments.leader(line)).flatten();
            leaders = leader.is_some();
            let Some((end, text)) =
                break_point(line, leader.map_or(0, |leader| leader.len), self.layout)
            else {
                return;
            };
            let kept = &line[..end];
            let kept_leader = leaders.then(|| self.comments.leader(kept)).flatten();
            let next_start = self.comments.next_line_start(
                kept,
                kept_leader,
                self.layout.tab_width,
                self.layout.auto_indent,
                |end| self.comment_indent(&kept[..end], above),
            );
            self.reflow.changed_at = Some((self.reflow.lines.len(), end));
            self.reflow.lines.push(kept.iter().collect());
            self.reflow.breaks.push(Some(Break {
                from: text,
                to: next_start.len(),
            }));
            let moved = self.start + text;
            if let Some(start) = moved.checked_sub(next_start.len()) {
                self.buffer[start..moved].copy_from_slice(&next_start);
                self.start = start;
            } else {
                self.buffer.splice(..moved, next_start);
                self.start = 0;
            }
        }
    }

    /// The indent of the line with the `/*` that the comment closing after
    /// `before` started with, as Vim's `%` finds it: the first one since the
    /// comment before it ended that is not behind a `//`.
    fn comment_indent(
        &self,
        before: &[char],
        above: &dyn Fn(usize) -> Option<String>,
    ) -> Option<usize> {
        let mut found = None;
        let lines = std::iter::once(before.to_vec())
            .chain(self.reflow.lines.iter().rev().map(|l| l.chars().collect()))
            .chain((1..).map_while(above).map(|l| l.chars().collect()));
        for line in lines {
            let line: Vec<char> = line;
            let text: String = line.iter().collect();
            let indent = indent_width(&text, self.layout.tab_width);
            let comment = line_comment(&line).unwrap_or(usize::MAX);
            for at in (0..line.len().saturating_sub(1)).rev() {
                let starred = at > 0 && line[at - 1] == '*';
                match (line[at], line[at + 1]) {
                    ('/', '*') if !starred && at + 1 < comment => found = Some(indent),
                    ('*', '/') => {
                        let slashed = at > 0 && line[at - 1] == '/' && at < comment;
                        return found.or(slashed.then_some(indent));
                    }
                    _ => {}
                }
            }
        }
        found
    }
}

/// White space, unless a combining character makes it part of a letter.
fn is_white(line: &[char], at: usize) -> bool {
    is_blank(line[at]) && grapheme::is_start(line, at + 1)
}

/// Where a line wider than `layout.width` breaks, as the end of what stays and
/// the start of what moves: the last white space that begins at or before the
/// first column too far, else the first one after it.
fn break_point(line: &[char], leader: usize, layout: Layout) -> Option<(usize, usize)> {
    let last = line
        .iter()
        .rposition(|&c| !matches!(c, ' ' | '\t'..='\r'))?;
    let cells = screen_column::cells(line.iter().copied(), 0, layout.tab_width);
    let mut column = 0;
    let mut too_wide = false;
    let mut found = None;
    for (at, cell) in cells.take(last + 1).enumerate() {
        let past_edge = too_wide;
        column += cell.width;
        too_wide |= column > layout.width;
        if past_edge && found.is_some() {
            break;
        }
        if at == 0 || !is_white(line, at) {
            continue;
        }
        let before = grapheme::start(line, at - 1);
        if before >= leader && !is_white(line, before) {
            found = Some(at);
        }
    }
    let end = found.filter(|_| too_wide)?;
    let text = (end..last).find(|&at| !is_white(line, at)).unwrap_or(last);
    Some((end, text))
}

/// Whether the quote at `col` or earlier leaves `col` inside a string.
fn is_in_string(line: &[char], col: usize) -> bool {
    let mut at = 0;
    while at < col {
        match line[at] {
            '"' => {
                let mut end = at + 1;
                while end < line.len() && line[end] != '"' {
                    end += if line[end] == '\\' { 2 } else { 1 };
                }
                if end >= col {
                    return true;
                }
                at = end;
            }
            '\'' => {
                let escaped = line.get(at + 1) == Some(&'\\');
                let end = at + if escaped { 3 } else { 2 };
                if line.get(end) == Some(&'\'') {
                    if end >= col {
                        return true;
                    }
                    at = end;
                }
            }
            _ => {}
        }
        at += 1;
    }
    false
}

/// Vim's `check_linecomment`: where a `//` outside a string starts.
fn line_comment(line: &[char]) -> Option<usize> {
    (0..line.len().saturating_sub(1)).find(|&at| {
        line[at] == '/'
            && line[at + 1] == '/'
            && !(at > 0 && line[at - 1] == '*' && line.get(at + 2) == Some(&'*'))
            && !is_in_string(line, at)
    })
}

/// Format `lines`, which are the buffer's from `first` on, without their line
/// breaks. `above` gives the line that many before them.
pub(super) fn reflow(
    lines: &[Vec<char>],
    first: usize,
    comments: &Comments,
    layout: Layout,
    above: &dyn Fn(usize) -> Option<String>,
) -> Reflow {
    let mut formatter = Formatter {
        comments,
        layout,
        buffer: lines.first().cloned().unwrap_or_default(),
        start: 0,
        reflow: Reflow {
            first,
            moves: vec![LineMove::default(); lines.len()],
            ..Reflow::default()
        },
    };
    let mut kind = formatter.kind(formatter.line());
    let mut too_long = false;
    for index in 0..lines.len() {
        let next = lines
            .get(index + 1)
            .map(|line| (line, formatter.kind(line)));
        if !kind.separates {
            let joins = next.filter(|(line, next)| {
                !next.separates
                    && (comments.continues(formatter.line(), kind.leader, line, next.leader)
                        || next
                            .leader
                            .is_some_and(|leader| comments.is_slashes(leader))
                            && line_comment(formatter.line()).is_some())
            });
            if joins.is_none() || too_long {
                formatter.wrap(above);
                too_long = false;
            }
            if let Some((line, next)) = joins {
                let leader = next.leader.map_or(0, |leader| leader.len);
                formatter.join(line, leader, index + 1);
                let bytes: usize = formatter.line().iter().map(|c| c.len_utf8()).sum();
                too_long = bytes > layout.width * 3;
                continue;
            }
        }
        formatter.finish_line();
        if let Some((line, next)) = next {
            formatter.buffer.clone_from(line);
            formatter.start = 0;
            formatter.reflow.moves[index + 1].to = formatter.reflow.lines.len();
            kind = next;
        }
    }
    formatter.reflow
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(width: usize, lines: &[&str]) -> Reflow {
        let lines: Vec<Vec<char>> = lines.iter().map(|line| line.chars().collect()).collect();
        let layout = Layout {
            width,
            tab_width: 4,
            auto_indent: true,
        };
        reflow(&lines, 0, &Comments::for_file(None, None), layout, &|_| {
            None
        })
    }

    #[test]
    fn joins_a_paragraph_and_breaks_it_at_the_width() {
        let lines = format(9, &["aaa bbb", "ccc", "", "  ddd eee fff"]).lines;
        assert_eq!(lines, ["aaa bbb", "ccc", "", "  ddd eee", "  fff"]);
        assert_eq!(format(7, &["abc def"]).changed_at, None);
        assert_eq!(format(6, &["abc def"]).lines, ["abc", "def"]);
    }

    #[test]
    fn a_word_too_wide_breaks_at_the_next_white_space() {
        assert_eq!(format(4, &["abcdefgh ij k"]).lines, ["abcdefgh", "ij k"]);
        assert_eq!(format(4, &["中中中 中"]).lines, ["中中中", "中"]);
    }

    #[test]
    fn a_width_of_zero_only_joins() {
        assert_eq!(format(0, &["a b", "c"]).lines, ["a b c"]);
    }

    #[test]
    fn positions_follow_their_text() {
        let reflow = format(8, &["  aaa bbb", "    ccc", "zz"]);
        assert_eq!(reflow.lines, ["  aaa", "  bbb", "  ccc zz"]);
        assert_eq!(reflow.map(0, 2), (0, 2));
        assert_eq!(reflow.map(0, 6), (1, 2));
        assert_eq!(reflow.map(0, 5), (0, 5));
        assert_eq!(reflow.map(1, 4), (2, 2));
        assert_eq!(reflow.map(2, 1), (2, 7));
        assert_eq!(reflow.map(3, 4), (3, 4));
    }

    #[test]
    fn a_comment_leader_is_repeated_and_removed() {
        let lines = format(12, &["// aaa bbb ccc", "// ddd"]).lines;
        assert_eq!(lines, ["// aaa bbb", "// ccc ddd"]);
        let lines = format(12, &["  /* aaa bbb ccc", "   */"]).lines;
        assert_eq!(lines, ["  /* aaa bbb", "   * ccc", "   */"]);
    }

    #[test]
    fn strings_hide_line_comments() {
        let line: Vec<char> = "a = \"//\"; b".chars().collect();
        assert_eq!(line_comment(&line), None);
        let line: Vec<char> = "a = '\"'; // b".chars().collect();
        assert!(line_comment(&line).is_some());
    }
}
