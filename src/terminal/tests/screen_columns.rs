//! Screen columns on screen: where the cursor is drawn on a tab, which cells a
//! Visual block paints, and the parts Neovim cannot be the oracle for.

use super::{
    AlacrittyConfig, AlacrittyTerm, Column, Line, ReplayDimensions, VoidListener, VteProcessor,
    final_cursor_cell, handle_key, render_editor_to_string, screen_row_text,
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
    editor.settings.editor.tab_width = 4;
    editor.settings.editor.wrap = wrap;
    editor.settings.editor.wrap_width = WrapWidth::Columns(cols.into());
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
fn moving_down_onto_a_tab_draws_the_cursor_straight_below() {
    let mut editor = editor(40, false, "abcdefgh\n\tx\nabcdefgh\n");
    feed(&mut editor, "2l");
    assert_eq!(cursor_cell(&editor), (0, 2));

    feed(&mut editor, "j");
    assert_eq!(editor.cursor.col, 0);
    assert_eq!(cursor_cell(&editor), (1, 3));

    feed(&mut editor, "j");
    assert_eq!(cursor_cell(&editor), (2, 2));
}

#[test]
fn the_cursor_is_drawn_on_the_first_cell_of_a_tab_while_inserting() {
    let mut editor = editor(40, false, "\tx\n");
    assert_eq!(cursor_cell(&editor), (0, 3));

    feed(&mut editor, "i");
    assert_eq!(cursor_cell(&editor), (0, 0));
}

#[test]
fn a_block_paints_the_same_cells_over_tabs_and_wide_characters() {
    let mut editor = editor(40, false, "abcdefgh\n\tfoo\n中文字串\nx\n");
    feed(&mut editor, "ll<C-v>2jl");

    for row in 0..3 {
        assert_eq!(selected(&editor, row), [2, 3, 4, 5], "row {row}");
    }
    assert!(selected(&editor, 3).is_empty());
}

#[test]
fn a_block_paints_only_its_part_of_a_tab_and_all_of_a_wide_character() {
    let mut tab = editor(40, false, "abcdefgh\n\tfoo\nabcdefgh\n");
    feed(&mut tab, "l<C-v>2jl");
    for row in 0..3 {
        assert_eq!(selected(&tab, row), [1, 2], "row {row}");
    }

    let mut wide = editor(40, false, "abcdefgh\n中文字串\nabcdefgh\n");
    feed(&mut wide, "3l<C-v>2j");
    assert_eq!(selected(&wide, 0), [3]);
    assert_eq!(selected(&wide, 1), [2, 3]);
    assert_eq!(selected(&wide, 2), [3]);
}

#[test]
fn a_block_paints_nothing_on_a_line_that_ends_left_of_it() {
    let mut editor = editor(40, false, "abcdefgh\nab\nabcdefgh\n");
    feed(&mut editor, "4l<C-v>2j");

    assert_eq!(selected(&editor, 0), [4]);
    assert!(selected(&editor, 1).is_empty());
    assert_eq!(selected(&editor, 2), [4]);
}

#[test]
fn control_characters_are_drawn_in_the_two_cells_they_count_as() {
    let mut editor = editor(40, false, "a\u{1}b\nabcd\n");
    assert!(screen_row_text(&render_editor_to_string(&editor), 0).starts_with("a^Ab"));

    feed(&mut editor, "j3lk");
    assert_eq!(editor.cursor.col, 2);
    assert_eq!(cursor_cell(&editor), (0, 3));

    feed(&mut editor, "h<C-v>j");
    assert_eq!(selected(&editor, 0), [1, 2]);
    assert_eq!(selected(&editor, 1), [1, 2]);
}

#[test]
fn gj_and_gk_keep_the_screen_column_across_wrapped_tabs() {
    let mut editor = editor(20, true, "\tabcdefghijklmnopqrstuvwxyz\n");
    feed(&mut editor, "6|");
    assert_eq!(cursor_cell(&editor), (0, 5));

    feed(&mut editor, "gj");
    assert_eq!(cursor_cell(&editor), (1, 5));

    feed(&mut editor, "gk");
    assert_eq!(cursor_cell(&editor), (0, 5));
}

#[test]
fn gm_goes_to_the_character_in_the_middle_screen_column() {
    let mut editor = editor(20, false, "\t\t\tabcdefgh\n");
    feed(&mut editor, "gm");

    assert_eq!(editor.cursor.col, 2);
}

#[test]
fn a_click_past_tabs_lands_on_the_character_drawn_there() {
    let mut editor = editor(40, false, "\t\tabc\n");
    editor.click_at(0, 9, 0);

    assert_eq!(editor.cursor.col, 3);
}

/// Neovim is left in Insert mode here, which is not copied.
#[test]
fn a_block_indent_over_a_short_line_stays_in_normal_mode() {
    let mut editor = editor(40, false, "abcdefgh\nab\nabcdefgh\n");
    feed(&mut editor, "4l<C-v>2j>");

    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(editor.buffer().line_len(1), 2);
}
