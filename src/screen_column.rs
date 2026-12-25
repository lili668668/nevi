//! Screen columns: the cells a line's characters cover, counted as Neovim
//! counts them (`:h virtcol()`). Every function takes a line without its line
//! break and costs one pass over the part it needs.

use ropey::RopeSlice;
use unicode_width::UnicodeWidthChar;

/// The text shown instead of a character a terminal cannot print: `^A` for a
/// control character, `<200b>` for an invisible one (`:h 'isprint'`). A joiner after
/// the first column combines with the character before it instead.
pub(crate) fn shown_form(ch: char, column: usize) -> Option<String> {
    match ch {
        '\t' | '\n' | '\r' => None,
        '\0'..='\x1f' => Some(format!("^{}", char::from(ch as u8 + b'@'))),
        '\x7f' => Some("^?".to_string()),
        '\u{80}'..='\u{9f}' => Some(format!("<{:02x}>", ch as u32)),
        '\u{200c}' | '\u{200d}' if column > 0 => None,
        '\u{70f}'
        | '\u{180e}'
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

/// How many cells `ch` takes when it starts in `column`. A tab reaches the
/// next tab stop. A combining character takes none, unless it starts a line.
/// The `\r` of a DOS line is a blank cell.
pub(crate) fn char_width(ch: char, column: usize, tab_width: usize) -> usize {
    match ch {
        ' '..='~' | '\n' | '\r' => 1,
        '\t' => {
            let tab_width = tab_width.max(1);
            tab_width - column % tab_width
        }
        '\u{ad}' | '\u{2028}' | '\u{2029}' => 1,
        '\u{3164}' => 2,
        _ => match shown_form(ch, column) {
            Some(form) => form.len(),
            None => match UnicodeWidthChar::width(ch).unwrap_or(0) {
                0 if column == 0 => 1,
                width => width,
            },
        },
    }
}

/// The column after `ch` when it starts in `column`.
pub(crate) fn advance_column(column: usize, ch: char, tab_width: usize) -> usize {
    column + char_width(ch, column, tab_width)
}

/// The column after `text` when it starts in `column`.
pub(crate) fn column_after(
    column: usize,
    text: impl IntoIterator<Item = char>,
    tab_width: usize,
) -> usize {
    text.into_iter()
        .fold(column, |column, ch| advance_column(column, ch, tab_width))
}

/// The cells `start..end` of the character at index `col`. A combining
/// character shares its base's cells. Past the text every column is one cell,
/// the first of them the line break's.
pub(crate) fn cells_of(
    text: impl IntoIterator<Item = char>,
    col: usize,
    tab_width: usize,
) -> (usize, usize) {
    let (mut start, mut column, mut len) = (0, 0, 0);
    for (index, ch) in text.into_iter().enumerate() {
        let width = char_width(ch, column, tab_width);
        if width > 0 {
            start = column;
        }
        column += width;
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
    let mut end = 0;
    text.into_iter().position(|ch| {
        end = advance_column(end, ch, tab_width);
        end > column
    })
}

/// Whether each byte of `text` is one character in one cell.
fn is_plain(text: &str) -> bool {
    text.bytes().all(|byte| (b' '..=b'~').contains(&byte))
}

/// The column character `col` of `line` starts in, or the line's width when
/// `col` is its length. Plain ASCII is counted a chunk at a time, for long
/// lines.
pub(crate) fn column_of(line: RopeSlice<'_>, col: usize, tab_width: usize) -> usize {
    let col = col.min(line.len_chars());
    line.slice(..col).chunks().fold(0, |column, chunk| {
        if is_plain(chunk) {
            column + chunk.len()
        } else {
            column_after(column, chunk.chars(), tab_width)
        }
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
    let column = column_of(line, col, tab_width);
    let width = char_width(line.char(col), column, tab_width);
    if width > 0 {
        return (column, column + width);
    }
    let mut base = col;
    while base > 0 {
        base -= 1;
        if char_width(line.char(base), 1, tab_width) > 0 {
            break;
        }
    }
    (column_of(line, base, tab_width), column)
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
    'skip: for chunk in line.chunks() {
        if is_plain(chunk) {
            let skipped = chunk.len().min(left - column);
            start += skipped;
            column += skipped;
            if skipped < chunk.len() {
                break;
            }
            continue;
        }
        for ch in chunk.chars() {
            let cells = char_width(ch, column, tab_width);
            if ch == '\n' || column + cells > left {
                break 'skip;
            }
            start += 1;
            column += cells;
        }
    }

    let right = left.saturating_add(width);
    let mut text = String::new();
    let mut end = column;
    for ch in line.slice(start..).chars() {
        let cells = char_width(ch, end, tab_width);
        if ch == '\n' || end > right || (end == right && cells > 0) {
            break;
        }
        text.push(ch);
        end += cells;
    }
    LineView {
        start,
        start_column: column,
        hidden: if text.is_empty() { 0 } else { left - column },
        text,
        clipped: end > right,
    }
}

/// A column congruent to that of character `col` modulo the tab width, which
/// is all that drawing from `col` needs. Only the text back to the previous
/// tab is read, plain ASCII a chunk at a time, and it is zero only for the
/// start of the line.
pub(crate) fn tab_phase(line: RopeSlice<'_>, col: usize, tab_width: usize) -> usize {
    let tab_width = tab_width.max(1);
    let col = col.min(line.len_chars());
    if col == 0 {
        return 0;
    }
    let chunks: Vec<&str> = line.slice(..col).chunks().collect();
    let (mut width, mut found_tab) = (0, false);
    for chunk in chunks.iter().rev() {
        if chunk.bytes().all(|byte| (b' '..=b'~').contains(&byte)) {
            width += chunk.len();
            continue;
        }
        let after_tab = chunk.rfind('\t').map(|at| at + 1);
        width += chunk[after_tab.unwrap_or(0)..]
            .chars()
            .map(|ch| char_width(ch, 1, tab_width))
            .sum::<usize>();
        if after_tab.is_some() {
            found_tab = true;
            break;
        }
    }
    if !found_tab {
        let first = line.char(0);
        width += char_width(first, 0, tab_width);
        width -= char_width(first, 1, tab_width);
    }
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
        assert_eq!(width('\u{85}'), 4);
        for ch in ['\u{200b}', '\u{200e}', '\u{2060}', '\u{feff}', '\u{fffe}'] {
            assert_eq!(width(ch), 6, "{ch:?}");
        }
        for ch in ['\u{301}', '\u{200d}', '\u{200c}', '\u{fe0f}'] {
            assert_eq!(width(ch), 0, "{ch:?}");
        }
        for ch in ['\u{a0}', '\u{ad}', '\u{2028}', '\u{fffc}', '\u{e000}', '\r'] {
            assert_eq!(width(ch), 1, "{ch:?}");
        }
        assert_eq!(char_width('\u{301}', 0, 4), 1);
        assert_eq!(char_width('\u{200d}', 0, 4), 6);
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
