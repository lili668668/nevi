//! A character of several chars on screen: it takes the cells Neovim gives it,
//! is written in one piece, and is highlighted and wrapped as a whole.

use super::{
    AlacrittyConfig, AlacrittyTerm, Column, Line, ReplayDimensions, VoidListener, VteProcessor,
    final_cursor_cell, handle_key, render_editor_to_string,
};
use crate::config::{SignColumn, UiStyle, WrapWidth};
use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use alacritty_terminal::vte::ansi::Color as AnsiColor;
use crossterm::style::Color;

const ROWS: usize = 8;
const FAMILY: &str = "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}";
const FLAG: &str = "\u{1f1fa}\u{1f1f8}";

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
    editor.settings.editor.scroll_off = 0;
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
fn the_cursor_is_drawn_after_the_cells_of_each_whole_character() {
    let text = format!("e\u{301}{FAMILY}{FLAG}\u{2764}\u{fe0f}z\n");
    let mut editor = editor(40, false, &text);
    let mut cells = vec![cursor_cell(&editor)];
    for _ in 0..4 {
        feed(&mut editor, "l");
        cells.push(cursor_cell(&editor));
    }
    assert_eq!(cells, [(0, 0), (0, 1), (0, 3), (0, 5), (0, 7)]);
}

#[test]
fn a_character_is_written_in_one_piece() {
    let text = format!("a{FAMILY}e\u{301}\u{302}b\n");
    let rendered = render_editor_to_string(&editor(40, false, &text));
    assert!(rendered.contains(FAMILY), "{rendered:?}");
    assert!(rendered.contains("e\u{301}\u{302}"), "{rendered:?}");
}

#[test]
fn an_endless_character_is_not_written_out_whole() {
    let text = format!("e{}z\n", "\u{301}".repeat(500));
    let rendered = render_editor_to_string(&editor(40, false, &text));
    assert_eq!(rendered.matches('\u{301}').count(), 31);
    assert!(rendered.contains('z'));
}

#[test]
fn visual_selections_paint_both_cells_of_a_wide_character() {
    let text = format!("a{FLAG}b\nabcd\n");
    let mut editor = editor(40, false, &text);
    feed(&mut editor, "lv");
    assert_eq!(selected(&editor, 0), [1, 2]);

    feed(&mut editor, "<Esc><C-v>j");
    assert_eq!(selected(&editor, 0), [1, 2]);
    assert_eq!(selected(&editor, 1), [1, 2]);
}

#[test]
fn wrapping_moves_a_character_that_does_not_fit_to_the_next_row() {
    let text = format!("abcde{FAMILY}z\n");
    let mut editor = editor(6, true, &text);
    feed(&mut editor, "5l");
    assert_eq!(cursor_cell(&editor), (1, 0));

    feed(&mut editor, "l");
    assert_eq!(cursor_cell(&editor), (1, 2));
}

#[test]
fn side_scrolling_never_draws_part_of_a_character() {
    let text = format!("{}z\n", FAMILY.repeat(12));
    let mut editor = editor(9, false, &text);
    for keys in ["$", "0", "7l", "zs", "zl", "ze", "zh"] {
        feed(&mut editor, keys);
        let rendered = render_editor_to_string(&editor);
        let whole = rendered.matches(FAMILY).count();
        assert!(whole > 0, "{keys}: {rendered:?}");
        assert_eq!(rendered.matches('\u{1f468}').count(), whole, "{keys}");
        assert_eq!(rendered.matches('\u{1f467}').count(), whole, "{keys}");
    }
}

#[test]
fn the_prompts_edit_and_place_the_cursor_by_whole_characters() {
    for prompt in [":", "/"] {
        let mut editor = editor(40, false, "x\n");
        feed(&mut editor, prompt);
        feed(&mut editor, "a\u{4e2d}e\u{301}");
        assert_eq!(cursor_cell(&editor).1, 5, "{prompt}");

        feed(&mut editor, "<Left>");
        assert_eq!(cursor_cell(&editor).1, 4, "{prompt}");

        feed(&mut editor, "<Right><BS>");
        assert_eq!(cursor_cell(&editor).1, 4, "{prompt}");
    }
}

#[test]
fn backspace_in_a_prompt_takes_the_mark_with_its_base() {
    let mut editor = editor(40, false, "ex ax\n");
    feed(&mut editor, "/ae\u{301}<BS>x<CR>");
    assert_eq!(editor.cursor.col, 3);
}

/// Chars in each of the long lines below: enough that work growing with the
/// square of a line never ends.
const LONG: usize = 20_000;

/// A line of one character with many accents, one of nothing but flags and
/// one of a single emoji sequence.
fn long_lines() -> [(&'static str, String); 3] {
    [
        ("accents", format!("e{}", "\u{301}".repeat(LONG))),
        ("flags", "\u{1f1f9}".repeat(LONG + 1)),
        ("joined emoji", "\u{1f468}\u{200d}".repeat(LONG / 2)),
    ]
}

#[test]
#[ignore = "CI render frame-budget guard; run explicitly with cargo test render_frame_budget -- --ignored --nocapture"]
fn render_frame_budget_long_runs_of_joined_chars_stay_bounded() {
    let budget = std::time::Duration::from_secs(5);
    let commands = [
        "0",
        "$",
        "0ww",
        "0ee",
        "$bb",
        "0wwbh",
        "0wwbhV",
        "0llh",
        "0wlx",
        "$x",
        "0fb",
        "$Fa",
        "0v$",
        "$v0",
        "500l",
        "$500h",
        "3w",
        "A<BS><BS><BS><Esc>",
        "0wi<BS><Esc>",
        "0lljk",
        "$jk",
        "0jlllk",
        "/b<CR>",
        ":s/./x/g<CR>",
    ];
    let mut slow = Vec::new();
    for (name, long) in long_lines() {
        let text = format!("a {long} b\nabcdefgh\n");
        for wrap in [false, true] {
            for keys in commands {
                let mut editor = editor(40, wrap, &text);
                let started = std::time::Instant::now();
                feed(&mut editor, keys);
                let _ = render_editor_to_string(&editor);
                let elapsed = started.elapsed();
                eprintln!("{name} wrap={wrap} {keys}: {elapsed:?}");
                if elapsed > budget {
                    slow.push(format!("{name} wrap={wrap} {keys}: {elapsed:?}"));
                }
            }
        }
    }
    assert!(slow.is_empty(), "{slow:#?}");
}
