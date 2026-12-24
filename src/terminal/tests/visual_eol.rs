//! Visual mode past the end of a line: what is painted, where the terminal
//! cursor goes, and the parts of `$` that Neovim cannot be the oracle for.

use super::{
    AlacrittyConfig, AlacrittyTerm, Column, Line, ReplayDimensions, VoidListener, VteProcessor,
    final_cursor_cell, handle_key, render_editor_to_string,
};
use crate::config::{SignColumn, UiStyle, WrapWidth};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use alacritty_terminal::vte::ansi::Color as AnsiColor;
use crossterm::style::Color;

const ROWS: usize = 8;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

/// An editor whose text starts in screen column 0.
fn editor(cols: u16, wrap: bool, text: &str) -> Editor {
    let mut editor = Editor::default();
    editor.settings.ui.style = Some(UiStyle::Minimal);
    editor.settings.editor.line_numbers = false;
    editor.settings.editor.sign_column = SignColumn::No;
    editor.settings.editor.bufferline = false;
    editor.settings.editor.cursor_line = false;
    editor.settings.editor.wrap = wrap;
    editor.settings.editor.wrap_width = WrapWidth::Columns(80);
    editor.set_size(cols, ROWS as u16);
    editor.replace_buffer_content(text);
    editor
}

/// The columns of screen row `row` painted with the selection background.
fn selected(editor: &Editor, row: usize) -> Vec<usize> {
    let cols = usize::from(editor.term_width);
    let dimensions = ReplayDimensions { rows: ROWS, cols };
    let mut term = AlacrittyTerm::new(AlacrittyConfig::default(), &dimensions, VoidListener);
    let mut processor: VteProcessor = VteProcessor::new();
    processor.advance(&mut term, render_editor_to_string(editor).as_bytes());

    let Color::Rgb { r, g, b } = editor.theme().ui.selection else {
        panic!("the default theme's selection color is RGB");
    };
    (0..cols)
        .filter(|&col| {
            matches!(
                term.grid()[Line(row as i32)][Column(col)].bg,
                AnsiColor::Spec(rgb) if (rgb.r, rgb.g, rgb.b) == (r, g, b)
            )
        })
        .collect()
}

fn cursor_cell(editor: &Editor) -> (usize, usize) {
    final_cursor_cell(&render_editor_to_string(editor))
}

#[test]
fn dollar_paints_the_line_break_cell_under_the_cursor() {
    for wrap in [false, true] {
        let mut editor = editor(40, wrap, "abc\nxy\n");
        feed(&mut editor, "v$");

        assert_eq!(selected(&editor, 0), [0, 1, 2, 3], "wrap={wrap}");
        assert!(selected(&editor, 1).is_empty(), "wrap={wrap}");
        assert_eq!(cursor_cell(&editor), (0, 3), "wrap={wrap}");
    }
}

#[test]
fn a_selected_line_break_shows_only_where_the_line_has_nothing_else_to_paint() {
    let mut editor = editor(40, false, "ab\n\ncd\n");
    feed(&mut editor, "vjj");

    assert_eq!(selected(&editor, 0), [0, 1]);
    assert_eq!(selected(&editor, 1), [0]);
    assert_eq!(selected(&editor, 2), [0]);
}

#[test]
fn a_selection_starting_on_a_line_break_paints_that_cell() {
    let mut editor = editor(40, false, "ab\ncd\n");
    feed(&mut editor, "v$ojh");

    assert_eq!(selected(&editor, 0), [2]);
    assert_eq!(selected(&editor, 1), [0]);
}

#[test]
fn a_dollar_block_paints_every_line_to_its_own_end() {
    for wrap in [false, true] {
        let mut editor = editor(40, wrap, "abcdef\nab\nabcdefgh\n");
        feed(&mut editor, "<C-v>jj$");

        assert_eq!(selected(&editor, 0), [0, 1, 2, 3, 4, 5], "wrap={wrap}");
        assert_eq!(selected(&editor, 1), [0, 1], "wrap={wrap}");
        assert_eq!(selected(&editor, 2), (0..8).collect::<Vec<_>>());
        assert_eq!(cursor_cell(&editor), (2, 8), "wrap={wrap}");
    }
}

#[test]
fn a_dollar_block_stays_open_ended_while_a_search_is_typed() {
    let mut editor = editor(40, false, "ab\nabcdefgh\nabcd\nzzqqzzzzz\n");
    feed(&mut editor, "<C-v>jj$/");
    for row in 0..2 {
        assert_eq!(selected(&editor, row).len(), [2, 8][row], "row {row}");
    }

    // The preview takes the block down to the match.
    feed(&mut editor, "qq");
    assert_eq!(selected(&editor, 1), (0..8).collect::<Vec<_>>());
    assert_eq!(selected(&editor, 3), (0..9).collect::<Vec<_>>());

    feed(&mut editor, "<Esc>");
    assert!(editor.selection_runs_to_line_end());
    assert!(selected(&editor, 3).is_empty());
}

#[test]
fn dollar_scrolls_sideways_to_keep_the_line_break_in_view() {
    let mut editor = editor(20, false, &format!("{}\nab\n", "x".repeat(50)));
    feed(&mut editor, "v$");

    assert_eq!(editor.h_offset, 31);
    assert_eq!(selected(&editor, 0), (0..20).collect::<Vec<_>>());
    assert_eq!(cursor_cell(&editor), (0, 19));
    // The short line is scrolled out of view, so it has nothing to paint.
    assert!(selected(&editor, 1).is_empty());

    feed(&mut editor, "<Esc>");
    assert_eq!(editor.cursor.col, 49);
}

#[test]
fn wrapped_line_paints_the_line_break_after_its_last_row_only() {
    let mut editor = editor(20, true, &format!("{}\nz\n", "x".repeat(25)));
    feed(&mut editor, "v$");

    assert_eq!(selected(&editor, 0), (0..20).collect::<Vec<_>>());
    assert_eq!(selected(&editor, 1), [0, 1, 2, 3, 4, 5]);
    assert_eq!(cursor_cell(&editor), (1, 5));
}

#[test]
fn a_line_filling_the_window_keeps_the_cursor_and_highlight_inside_it() {
    for wrap in [false, true] {
        let mut editor = editor(10, wrap, "abcdefghij\nz\n");
        feed(&mut editor, "v$");

        let (row, col) = cursor_cell(&editor);
        assert!(col < 10, "wrap={wrap} cursor=({row}, {col})");
        assert!(selected(&editor, 1).is_empty(), "wrap={wrap}");

        feed(&mut editor, "o");
        assert!(selected(&editor, 1).is_empty(), "wrap={wrap}");
    }
}

#[test]
fn dollar_highlight_counts_wide_characters() {
    let mut editor = editor(40, false, "世界\nz\n");
    feed(&mut editor, "v$");

    assert_eq!(selected(&editor, 0), [0, 1, 2, 3, 4]);
    assert_eq!(cursor_cell(&editor), (0, 4));
}

#[test]
fn surround_keeps_a_selected_line_break_after_the_closing_character() {
    for (keys, expected) in [
        ("v$S)", "(abc)\nde\nfghi\n"),
        ("v2$S)", "(abc\nde)\nfghi\n"),
        ("G$v$S)", "abc\nde\nfgh(i)\n"),
    ] {
        let mut editor = editor(40, false, "abc\nde\nfghi\n");
        feed(&mut editor, keys);

        assert_eq!(editor.buffer().content(), expected, "{keys}");
        assert_eq!(editor.mode, Mode::Normal, "{keys}");
    }
}

#[test]
fn surround_on_a_dollar_block_wraps_each_line_to_its_own_end() {
    let mut editor = editor(40, false, "abcd\nab\nabcdefg\n");
    feed(&mut editor, "l<C-v>jj$S)");

    assert_eq!(editor.buffer().content(), "a(bcd)\na(b)\na(bcdefg)\n");
}

#[test]
fn surround_on_an_empty_last_line_stays_on_it() {
    let mut editor = editor(40, false, "abc\n\n");
    feed(&mut editor, "Gv$S)");

    assert_eq!(editor.buffer().content(), "abc\n()\n");
}

#[test]
fn replaying_a_dollar_block_keeps_its_left_edge_over_short_lines() {
    let mut editor = editor(40, false, "abcdef\nabcdefgh\na\n");
    editor.enter_visual_block_mode();
    editor.visual.anchor_col = 3;
    editor.cursor.line = 2;
    editor.cursor.col = 3;
    editor.mark_selection_to_line_end();

    assert!(editor.selection_runs_to_line_end());
    assert_eq!(editor.get_visual_range(), (0, 3, 2, usize::MAX));
    editor.visual_delete(None);
    assert_eq!(editor.buffer().content(), "abc\nabc\na\n");
}

#[test]
fn scrolling_keeps_a_dollar_selection_at_the_line_end() {
    let text: String = (1..=40).map(|n| format!("{}\n", "y".repeat(n))).collect();
    let mut editor = editor(60, false, &text);
    feed(&mut editor, "v$");

    editor.scroll_pane_viewport(editor.active_pane_idx(), 10);

    assert!(editor.cursor.line >= 10);
    assert!(editor.selection_runs_to_line_end());
    assert_eq!(
        editor.cursor.col,
        editor.buffer().line_len(editor.cursor.line)
    );
}

#[test]
fn swapping_ends_ends_the_dollar_selection() {
    let mut editor = editor(40, false, "abcdef\nabcdefgh\n");
    feed(&mut editor, "<C-v>j$oo");

    assert!(!editor.selection_runs_to_line_end());
    assert_eq!(editor.get_visual_range(), (0, 0, 1, 8));
}

#[test]
fn text_object_yank_still_pastes_as_whole_lines() {
    // Text objects select characterwise here, so the register must not be
    // pinned characterwise the way a motion's selection is.
    let mut editor = editor(40, false, "one\ntwo\n\nrest\n");
    feed(&mut editor, "vipyGp");

    assert_eq!(editor.buffer().content(), "one\ntwo\n\nrest\none\ntwo\n");
}
