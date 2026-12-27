//! Screen columns: the cells a line's characters cover, counted as Neovim
//! counts them (`:h virtcol()`). Every function takes a line without its line
//! break and costs one pass over the part it needs. A character is what
//! [`grapheme`] says one is, so several chars can share its cells.

use std::iter::Peekable;

use ropey::RopeSlice;
use unicode_width::UnicodeWidthChar;

use crate::grapheme;

/// The text shown instead of a character a terminal cannot print: `^A` for a
/// control character, `<200b>` for an invisible one (`:h 'isprint'`). `ch` is
/// the one a character starts with.
pub(crate) fn shown_form(ch: char) -> Option<String> {
    match ch {
        '\t' | '\n' => None,
        '\0'..='\x1f' => Some(format!("^{}", char::from(ch as u8 + b'@'))),
        '\x7f' => Some("^?".to_string()),
        '\u{80}'..='\u{9f}' => Some(format!("<{:02x}>", ch as u32)),
        '\u{70f}'
        | '\u{180b}'..='\u{180e}'
        | '\u{200b}'..='\u{200f}'
        | '\u{202a}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}'
        | '\u{feff}'
        | '\u{fff9}'..='\u{fffb}'
        | '\u{fffe}'
        | '\u{ffff}' => Some(format!("<{:04x}>", ch as u32)),
        _ => None,
    }
}

/// Characters Neovim draws two cells wide that `unicode-width` counts as one.
fn is_wider_in_neovim(ch: char) -> bool {
    matches!(
        ch,
        '\u{302e}'..='\u{302f}'
            | '\u{16ff0}'..='\u{16ff1}'
            | '\u{1f1e6}'..='\u{1f1ff}'
            | '\u{1f321}'
            | '\u{1f324}'..='\u{1f32c}'
            | '\u{1f336}'
            | '\u{1f37d}'
            | '\u{1f396}'..='\u{1f397}'
            | '\u{1f399}'..='\u{1f39b}'
            | '\u{1f39e}'..='\u{1f39f}'
            | '\u{1f3cb}'..='\u{1f3ce}'
            | '\u{1f3d4}'..='\u{1f3df}'
            | '\u{1f3f3}'
            | '\u{1f3f5}'
            | '\u{1f3f7}'
            | '\u{1f43f}'
            | '\u{1f441}'
            | '\u{1f4fd}'
            | '\u{1f549}'..='\u{1f54a}'
            | '\u{1f56f}'..='\u{1f570}'
            | '\u{1f573}'..='\u{1f579}'
            | '\u{1f587}'
            | '\u{1f58a}'..='\u{1f58d}'
            | '\u{1f590}'
            | '\u{1f5a5}'
            | '\u{1f5a8}'
            | '\u{1f5b1}'..='\u{1f5b2}'
            | '\u{1f5bc}'
            | '\u{1f5c2}'..='\u{1f5c4}'
            | '\u{1f5d1}'..='\u{1f5d3}'
            | '\u{1f5dc}'..='\u{1f5de}'
            | '\u{1f5e1}'
            | '\u{1f5e3}'
            | '\u{1f5e8}'
            | '\u{1f5ef}'
            | '\u{1f5f3}'
            | '\u{1f5fa}'
            | '\u{1f6cb}'
            | '\u{1f6cd}'..='\u{1f6cf}'
            | '\u{1f6e0}'..='\u{1f6e5}'
            | '\u{1f6e9}'
            | '\u{1f6f0}'
            | '\u{1f6f3}'
    )
}

/// How many cells a character starting with `ch` takes when it starts in
/// `column`, not counting what [`widens`] adds. A tab reaches the next tab
/// stop.
pub(crate) fn char_width(ch: char, column: usize, tab_width: usize) -> usize {
    match ch {
        ' '..='~' | '\n' => 1,
        '\t' => {
            let tab_width = tab_width.max(1);
            tab_width - column % tab_width
        }
        '\u{ad}' | '\u{2028}' | '\u{2029}' => 1,
        '\u{3164}' => 2,
        _ if is_wider_in_neovim(ch) => 2,
        _ => match shown_form(ch) {
            Some(form) => form.len(),
            None => UnicodeWidthChar::width(ch).unwrap_or(0).max(1),
        },
    }
}

/// Whether VS16 after `ch` makes its one cell two, as it does after a symbol
/// that also has an emoji form.
fn widens(ch: char) -> bool {
    if ch.is_ascii() {
        return false;
    }
    let mut character = String::from(ch);
    grapheme::join(&mut character, '\u{200d}') && grapheme::join(&mut character, '\u{1f600}')
}

const EMOJI_PRESENTATION: char = '\u{fe0f}';

/// Counts cells one char at a time: the char that starts a character brings
/// its cells, the rest none, but for VS16 making it wider.
#[derive(Default)]
struct Measurer {
    character: String,
}

impl Measurer {
    /// The cells `ch` adds in `column`, and whether it starts a character.
    fn push(&mut self, ch: char, column: usize, tab_width: usize) -> (usize, bool) {
        let mut chars = self.character.chars();
        let (first, alone) = (chars.next(), chars.next().is_none());
        if grapheme::join(&mut self.character, ch) {
            let wider = ch == EMOJI_PRESENTATION
                && alone
                && first.is_some_and(|first| widens(first) && char_width(first, 1, 1) == 1);
            return (usize::from(wider), false);
        }
        self.restart(ch);
        (char_width(ch, column, tab_width), true)
    }

    /// Go on after `ch`, which starts a character.
    fn restart(&mut self, ch: char) {
        self.character.clear();
        self.character.push(ch);
    }

    /// The column after `chunk` when it starts in `column`, plain ASCII
    /// counted at once.
    fn column_after_chunk(&mut self, chunk: &str, column: usize, tab_width: usize) -> usize {
        if is_plain(chunk) {
            if let Some(last) = chunk.chars().next_back() {
                self.restart(last);
            }
            column + chunk.len()
        } else {
            chunk.chars().fold(column, |column, ch| {
                column + self.push(ch, column, tab_width).0
            })
        }
    }
}

/// A char of a text, the column it is in and the cells it takes: all of its
/// character's when it starts one, else none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Cell {
    pub(crate) ch: char,
    pub(crate) column: usize,
    pub(crate) width: usize,
    pub(crate) starts: bool,
}

/// The [`Cell`]s of a text.
pub(crate) struct Cells<I: Iterator<Item = char>> {
    chars: Peekable<I>,
    measurer: Measurer,
    column: usize,
    tab_width: usize,
    widened: bool,
}

/// The cells of `text` when its first character starts in `column`.
pub(crate) fn cells<I: IntoIterator<Item = char>>(
    text: I,
    column: usize,
    tab_width: usize,
) -> Cells<I::IntoIter> {
    Cells {
        chars: text.into_iter().peekable(),
        measurer: Measurer::default(),
        column,
        tab_width,
        widened: false,
    }
}

impl<I: Iterator<Item = char>> Iterator for Cells<I> {
    type Item = Cell;

    fn next(&mut self) -> Option<Cell> {
        let ch = self.chars.next()?;
        let column = self.column;
        let (mut width, starts) = self.measurer.push(ch, column, self.tab_width);
        if starts {
            self.widened =
                width == 1 && self.chars.peek() == Some(&EMOJI_PRESENTATION) && widens(ch);
            width += usize::from(self.widened);
        } else if std::mem::take(&mut self.widened) {
            width = 0;
        }
        self.column += width;
        Some(Cell {
            ch,
            column,
            width,
            starts,
        })
    }
}

/// Where a row of `width` cells that starts at `start` ends, and the cells it
/// takes. A character is never split, and the first one goes in however wide
/// it is.
pub(crate) fn row_end(cells: &[Cell], start: usize, width: usize) -> (usize, usize) {
    let mut end = start;
    let mut taken = 0;
    while let Some(cell) = cells.get(end) {
        if cell.starts && end > start && taken + cell.width > width {
            break;
        }
        taken += cell.width;
        end += 1;
    }
    (end, taken)
}

/// The column after `ch`, a character of its own, when it starts in
/// `column`.
pub(crate) fn advance_column(column: usize, ch: char, tab_width: usize) -> usize {
    column + char_width(ch, column, tab_width)
}

/// The column after `text` when it starts in `column`.
pub(crate) fn column_after(
    column: usize,
    text: impl IntoIterator<Item = char>,
    tab_width: usize,
) -> usize {
    cells(text, column, tab_width)
        .last()
        .map_or(column, |cell| cell.column + cell.width)
}

/// The cells `start..end` of the character holding the char at index `col`.
/// Past the text every column is one cell, the first of them the line break's.
pub(crate) fn cells_of(
    text: impl IntoIterator<Item = char>,
    col: usize,
    tab_width: usize,
) -> (usize, usize) {
    let (mut start, mut column, mut len) = (0, 0, 0);
    for (index, cell) in cells(text, 0, tab_width).enumerate() {
        if cell.starts {
            start = cell.column;
        }
        column = cell.column + cell.width;
        if index == col {
            return (start, column);
        }
        len = index + 1;
    }
    let past = column + (col - len);
    (past, past + 1)
}

/// The index of the character covering `column`, or None when the text ends
/// before it.
pub(crate) fn char_at_column(
    text: impl IntoIterator<Item = char>,
    column: usize,
    tab_width: usize,
) -> Option<usize> {
    cells(text, 0, tab_width).position(|cell| cell.column + cell.width > column)
}

/// Whether each byte of `text` is one character in one cell.
fn is_plain(text: &str) -> bool {
    text.bytes().all(|byte| (b' '..=b'~').contains(&byte))
}

/// The column char `col` of `line` starts in, or the line's width when
/// `col` is its length. `col` starts a character. Plain ASCII is counted a
/// chunk at a time, for long lines.
pub(crate) fn column_of(line: RopeSlice<'_>, col: usize, tab_width: usize) -> usize {
    let col = col.min(line.len_chars());
    let mut measurer = Measurer::default();
    line.slice(..col).chunks().fold(0, |column, chunk| {
        measurer.column_after_chunk(chunk, column, tab_width)
    })
}

/// [`cells_of`] for a line without its line break, at the speed of
/// [`column_of`].
pub(crate) fn cells_in_line(line: RopeSlice<'_>, col: usize, tab_width: usize) -> (usize, usize) {
    let len = line.len_chars();
    if col >= len {
        let past = column_of(line, len, tab_width) + (col - len);
        return (past, past + 1);
    }
    let start = grapheme::start(&line, col);
    let column = column_of(line, start, tab_width);
    let character = line
        .chars_at(start)
        .take(grapheme::end(&line, start) - start);
    (column, column_after(column, character, tab_width))
}

/// What a window shows of a line scrolled sideways.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LineView {
    /// The first character with a cell in view, the line's length when it ends
    /// left of the view.
    pub(crate) start: usize,
    pub(crate) start_column: usize,
    /// How many of the first character's cells are left of the view.
    pub(crate) hidden: usize,
    /// The characters with a cell in view.
    pub(crate) text: String,
    /// Whether the last of them runs past the right edge.
    pub(crate) clipped: bool,
}

/// The part of `line` in the `width` columns from `left`. The line may end in
/// its line break.
pub(crate) fn line_view(
    line: RopeSlice<'_>,
    left: usize,
    width: usize,
    tab_width: usize,
) -> LineView {
    let (mut start, mut column) = (0, 0);
    let mut measurer = Measurer::default();
    'skip: for chunk in line.chunks() {
        if is_plain(chunk) {
            let skipped = chunk.len().min(left - column);
            start += skipped;
            column += skipped;
            if skipped < chunk.len() {
                break;
            }
            if let Some(last) = chunk.chars().next_back() {
                measurer.restart(last);
            }
            continue;
        }
        for ch in chunk.chars() {
            let cells = measurer.push(ch, column, tab_width).0;
            if ch == '\n' || column + cells > left {
                break 'skip;
            }
            start += 1;
            column += cells;
        }
    }
    if start < line.len_chars() && !grapheme::is_start(&line, start) {
        start = grapheme::start(&line, start);
        column = column_of(line, start, tab_width);
    }

    let right = left.saturating_add(width);
    let mut text = String::new();
    let mut end = column;
    for cell in cells(line.slice(start..).chars(), column, tab_width) {
        if cell.ch == '\n' || (cell.starts && cell.column >= right) {
            break;
        }
        text.push(cell.ch);
        end = cell.column + cell.width;
    }
    LineView {
        start,
        start_column: column,
        hidden: if text.is_empty() { 0 } else { left - column },
        text,
        clipped: end > right,
    }
}

/// A column congruent to that of char `col` modulo the tab width, which is
/// all that drawing from `col` needs. `col` starts a character. Only the text
/// back to the previous tab is read, plain ASCII a chunk at a time, and it is
/// zero only for the start of the line.
pub(crate) fn tab_phase(line: RopeSlice<'_>, col: usize, tab_width: usize) -> usize {
    let tab_width = tab_width.max(1);
    let col = col.min(line.len_chars());
    if col == 0 {
        return 0;
    }
    let mut after_tab = col;
    let chunks: Vec<&str> = line.slice(..col).chunks().collect();
    for chunk in chunks.iter().rev() {
        if let Some(tab) = chunk.rfind('\t') {
            after_tab -= chunk[tab + 1..].chars().count();
            break;
        }
        after_tab -= chunk.chars().count();
    }
    let width = column_of(line.slice(after_tab..), col - after_tab, tab_width);
    tab_width + width % tab_width
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_match_neovim() {
        let width = |ch| char_width(ch, 1, 4);
        assert_eq!(width('\t'), 3);
        assert_eq!(width('a'), 1);
        assert_eq!(width('中'), 2);
        assert_eq!(width('\u{3000}'), 2);
        assert_eq!(width('\u{3164}'), 2);
        assert_eq!(width('😀'), 2);
        assert_eq!(width('\u{1}'), 2);
        assert_eq!(width('\u{7f}'), 2);
        assert_eq!(width('\r'), 2);
        assert_eq!(width('\u{85}'), 4);
        for ch in ['\u{200b}', '\u{200e}', '\u{2060}', '\u{feff}', '\u{fffe}'] {
            assert_eq!(width(ch), 6, "{ch:?}");
        }
        for ch in ['\u{301}', '\u{fe0f}', '\u{1161}'] {
            assert_eq!(width(ch), 1, "{ch:?}");
        }
        assert_eq!(width('\u{1f1fa}'), 2);
        for ch in ['\u{a0}', '\u{ad}', '\u{2028}', '\u{fffc}', '\u{e000}'] {
            assert_eq!(width(ch), 1, "{ch:?}");
        }
        assert_eq!(width('\u{200d}'), 6);
    }

    #[test]
    fn line_views_cut_characters_at_both_edges() {
        let rope = ropey::Rope::from_str("中a\t中b\n");
        let view = |left, width| line_view(rope.slice(..), left, width, 4);
        let seen = |view: LineView| {
            (
                view.start,
                view.start_column,
                view.hidden,
                view.text,
                view.clipped,
            )
        };
        assert_eq!(seen(view(1, 3)), (0, 0, 1, "中a\t".to_string(), false));
        assert_eq!(seen(view(3, 2)), (2, 3, 0, "\t中".to_string(), true));
        assert_eq!(seen(view(5, 9)), (3, 4, 1, "中b".to_string(), false));
        assert_eq!(seen(view(20, 4)), (5, 7, 0, String::new(), false));
    }

    #[test]
    fn chunked_columns_match_a_walk_over_every_character() {
        let long = format!("{}\t中{}", "x".repeat(3_000), "y".repeat(3_000));
        for text in ["ab\t中cd\te\u{301}f\u{1}", "\u{301}ab", &long] {
            let rope = ropey::Rope::from_str(text);
            let line = rope.slice(..);
            for col in (0..=rope.len_chars() + 1).step_by(if text.len() > 100 { 97 } else { 1 }) {
                let cells = cells_of(text.chars(), col, 4);
                assert_eq!(cells_in_line(line, col, 4), cells, "col {col}");
                let view = line_view(line, cells.0, 1, 4);
                assert!(view.start <= col, "col {col}");
            }
        }
    }

    #[test]
    fn a_character_of_several_chars_takes_the_cells_of_its_first() {
        let width = |text: &str| column_after(1, text.chars(), 4) - 1;
        for (text, cells) in [
            ("e\u{301}\u{302}", 1),
            ("\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}", 2),
            ("\u{1f44d}\u{1f3fd}", 2),
            ("\u{261d}\u{1f3fd}", 1),
            ("\u{2764}\u{fe0f}", 2),
            ("x\u{fe0f}", 1),
            ("\u{1f600}\u{fe0e}", 2),
            ("\u{2764}\u{200d}\u{1f525}", 1),
            ("\u{2764}\u{fe0f}\u{200d}\u{1f525}", 2),
            ("\u{1f1fa}\u{1f1f8}", 2),
            ("\u{1f1fa}\u{1f1f8}\u{1f1fa}", 4),
            ("\u{1100}\u{1100}", 2),
            ("\u{915}\u{94d}\u{937}", 1),
            ("\r\u{301}", 3),
            ("x\u{200d}", 1),
        ] {
            assert_eq!(width(text), cells, "{text:?}");
        }
        let text = "a\u{2764}\u{fe0f}b";
        assert_eq!(cells_of(text.chars(), 2, 4), (1, 3));
        assert_eq!(char_at_column(text.chars(), 2, 4), Some(1));
        let rope = ropey::Rope::from_str(text);
        assert_eq!(cells_in_line(rope.slice(..), 2, 4), (1, 3));
        let view = line_view(rope.slice(..), 2, 2, 4);
        assert_eq!(
            (view.start, view.hidden, view.text.as_str()),
            (1, 1, "\u{2764}\u{fe0f}b")
        );
    }

    #[test]
    fn a_combining_character_shares_its_base_cells() {
        let text = "\te\u{301}x";
        assert_eq!(cells_of(text.chars(), 2, 4), (4, 5));
        assert_eq!(cells_of(text.chars(), 3, 4), (5, 6));
        assert_eq!(cells_of(text.chars(), 4, 4), (6, 7));
        assert_eq!(char_at_column(text.chars(), 4, 4), Some(1));
        assert_eq!(char_at_column(text.chars(), 6, 4), None);
    }

    #[test]
    fn tab_phase_matches_the_full_column_modulo_the_tab_width() {
        let long = format!("{}\t{}", "x".repeat(1_500), "y".repeat(1_500));
        for text in ["ab\t中cd\tefghij", "\u{301}ab\u{1}c", &long] {
            let rope = ropey::Rope::from_str(text);
            for col in 0..=rope.len_chars() {
                let full = column_after(0, text.chars().take(col), 4);
                let phase = tab_phase(rope.slice(..), col, 4);
                assert_eq!(phase % 4, full % 4, "col {col}");
                assert_eq!(phase == 0, col == 0, "col {col}");
            }
        }
    }
}
