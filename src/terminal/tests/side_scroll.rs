//! Sideways scrolling with wrap off goes by screen columns, also on lines
//! with tabs, wide and control characters.

use super::{
    AlacrittyConfig, AlacrittyTerm, Column, Line, ReplayDimensions, VoidListener, VteProcessor,
    final_cursor_cell, handle_key, render_editor_to_string, screen_row_text,
};
use crate::config::{SignColumn, UiStyle};
use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use crate::mouse::handle_mouse_event;
use alacritty_terminal::vte::ansi::Color as AnsiColor;
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use crossterm::style::Color;

const ROWS: usize = 8;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

/// An editor whose text starts in screen column 0, with wrap off.
fn editor(cols: u16, text: &str) -> Editor {
    let mut editor = Editor::default();
    editor.settings.ui.style = Some(UiStyle::Minimal);
    editor.settings.editor.line_numbers = false;
    editor.settings.editor.sign_column = SignColumn::No;
    editor.settings.editor.bufferline = false;
    editor.settings.editor.cursor_line = false;
    editor.settings.editor.scroll_off = 0;
    editor.settings.editor.tab_width = 4;
    editor.settings.editor.wrap = false;
    editor.set_size(cols, ROWS as u16);
    editor.update_pane_rects();
    editor.replace_buffer_content(text);
    editor
}

fn cursor_cell(editor: &Editor) -> (usize, usize) {
    final_cursor_cell(&render_editor_to_string(editor))
}

/// The first screen row, without trailing blanks.
fn first_row(editor: &Editor) -> String {
    screen_row_text(&render_editor_to_string(editor), 0)
        .trim_end()
        .to_string()
}

/// The columns of the first row painted with the selection background.
fn selected(editor: &Editor) -> Vec<usize> {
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
                term.grid()[Line(0)][Column(col)].bg,
                AnsiColor::Spec(rgb) if (rgb.r, rgb.g, rgb.b) == (r, g, b)
            )
        })
        .collect()
}

#[test]
fn the_cursor_stays_in_view_at_the_end_of_a_line_of_wide_characters() {
    let mut editor = editor(80, &format!("{}\n", "中".repeat(60)));
    feed(&mut editor, "$");

    assert_eq!(editor.h_offset, 40);
    assert_eq!(cursor_cell(&editor), (0, 78));
    assert_eq!(first_row(&editor).matches('中').count(), 40);

    feed(&mut editor, "0");
    assert_eq!(editor.h_offset, 0);
    assert_eq!(cursor_cell(&editor), (0, 0));
}

#[test]
fn the_cursor_stays_in_view_at_the_end_of_a_line_of_tabs() {
    let mut editor = editor(80, &format!("{}x\n", "\t".repeat(30)));
    feed(&mut editor, "$");

    assert_eq!(editor.h_offset, 41);
    assert_eq!(cursor_cell(&editor), (0, 79));
    assert_eq!(first_row(&editor), format!("{}x", " ".repeat(79)));

    // On a tab the cursor is on its last cell.
    feed(&mut editor, "h");
    assert_eq!(cursor_cell(&editor), (0, 78));

    feed(&mut editor, "A");
    assert_eq!(cursor_cell(&editor), (0, 79));
}

#[test]
fn characters_cut_by_either_edge_show_the_cells_that_fit() {
    let mut editor = editor(10, "中中中中中中中\n");
    feed(&mut editor, "3lzs");
    assert_eq!(editor.h_offset, 6);
    feed(&mut editor, "zh");

    assert_eq!(editor.h_offset, 5);
    assert_eq!(first_row(&editor), " 中中中中");
    assert_eq!(cursor_cell(&editor), (0, 1));
}

#[test]
fn a_control_character_cut_by_the_left_edge_shows_its_second_cell() {
    let mut editor = editor(10, "\u{1}abcdefghijklm\n");
    feed(&mut editor, "3lzl");

    assert_eq!(editor.h_offset, 1);
    assert_eq!(first_row(&editor), "Aabcdefghi");
}

#[test]
fn a_selection_paints_the_visible_cells_of_cut_tabs() {
    let mut editor = editor(40, &format!("\t{}\n", "abcd\t".repeat(12)));
    feed(&mut editor, "v$h");
    feed(&mut editor, "ozszl");

    // The view starts one cell into the first tab, and the selection at `a`.
    assert_eq!(
        (editor.mode, editor.cursor.col),
        (crate::editor::Mode::Visual, 1)
    );
    assert_eq!(editor.h_offset, 1);
    assert!(first_row(&editor).starts_with("   abcd    abcd"));
    assert_eq!(selected(&editor), (3..40).collect::<Vec<_>>());
}

#[test]
fn zs_ze_and_half_screens_count_screen_columns() {
    let mut editor = editor(20, &format!("{}\n", "a\t中".repeat(20)));
    // The ninth `a` starts in column 34.
    feed(&mut editor, "24lzs");
    assert_eq!(editor.h_offset, 34);
    assert_eq!(cursor_cell(&editor), (0, 0));

    feed(&mut editor, "ze");
    assert_eq!(editor.h_offset, 15);
    assert_eq!(cursor_cell(&editor), (0, 19));

    feed(&mut editor, "zL");
    assert_eq!(editor.h_offset, 25);

    feed(&mut editor, "zH");
    assert_eq!(editor.h_offset, 15);
}

#[test]
fn a_click_on_a_scrolled_line_picks_the_character_under_the_pointer() {
    let mut editor = editor(20, &format!("{}\n", "中\t".repeat(20)));
    feed(&mut editor, "6zl");
    assert_eq!(editor.h_offset, 6);
    let pane = editor.panes()[0].rect;

    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: pane.x + 6,
        row: pane.y,
        modifiers: KeyModifiers::NONE,
    };
    handle_mouse_event(&mut editor, click);

    // Column 12 is the fourth `中`.
    assert_eq!(editor.cursor.col, 6);
}

#[test]
fn a_very_long_line_scrolls_to_its_end() {
    let text = format!("{}\t中end\n", "x".repeat(2_000_000));
    let mut editor = editor(80, &text);
    feed(&mut editor, "$");

    assert_eq!(cursor_cell(&editor), (0, 79));
    assert!(first_row(&editor).ends_with("x    中end"));
}
