//! A closed fold is one screen row in every rendering path.

use std::time::Duration;

use super::{
    AlacrittyConfig, AlacrittyTerm, Column, Line, ReplayDimensions, VoidListener, VteProcessor,
    assert_render_frame_budget, final_cursor_cell, handle_key, large_numbered_document,
    render_editor_to_string, screen_row_text,
};
use crate::config::{SignColumn, UiStyle};
use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use crate::lsp::{Diagnostic, DiagnosticSeverity, TextEdit, path_to_uri};
use crate::mouse::handle_mouse_event;
use alacritty_terminal::vte::ansi::Color as AnsiColor;
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use crossterm::style::Color;

const ROWS: usize = 10;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

/// An editor with no gutter, so that the text starts in screen column 0.
fn editor(cols: u16, text: &str) -> Editor {
    let mut editor = Editor::default();
    editor.settings.ui.style = Some(UiStyle::Minimal);
    editor.settings.editor.line_numbers = false;
    editor.settings.editor.sign_column = SignColumn::No;
    editor.settings.editor.bufferline = false;
    editor.settings.editor.cursor_line = false;
    editor.settings.editor.scroll_off = 0;
    editor.settings.editor.wrap = false;
    editor.set_size(cols, ROWS as u16);
    editor.update_pane_rects();
    editor.replace_buffer_content(text);
    editor
}

fn numbered(count: usize) -> String {
    (1..=count).map(|line| format!("line {line}\n")).collect()
}

/// The first `count` screen rows, without trailing blanks.
fn rows(editor: &Editor, count: usize) -> Vec<String> {
    let rendered = render_editor_to_string(editor);
    (0..count)
        .map(|row| screen_row_text(&rendered, row).trim_end().to_string())
        .collect()
}

/// `text` as the row of a closed fold `width` cells wide shows it.
fn fold_row(text: &str, width: usize) -> String {
    let used = text.chars().count();
    format!("{text}{}", "·".repeat(width - used))
}

/// The columns of screen row `row` painted with `color` behind them.
fn painted(editor: &Editor, row: usize, color: Color) -> Vec<usize> {
    let cols = usize::from(editor.term_width);
    let dimensions = ReplayDimensions { rows: ROWS, cols };
    let mut term = AlacrittyTerm::new(AlacrittyConfig::default(), &dimensions, VoidListener);
    let mut processor: VteProcessor = VteProcessor::new();
    processor.advance(&mut term, render_editor_to_string(editor).as_bytes());

    let Color::Rgb { r, g, b } = color else {
        panic!("the default theme's colors are RGB");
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

#[test]
fn a_closed_fold_is_one_row_across_the_pane() {
    for wrap in [false, true] {
        let mut editor = editor(30, &numbered(8));
        editor.settings.editor.wrap = wrap;
        feed(&mut editor, "2Gzf2jgg");

        assert_eq!(
            rows(&editor, 4),
            [
                "line 1".to_string(),
                fold_row("+--  3 lines: line 2", 30),
                "line 5".to_string(),
                "line 6".to_string(),
            ],
            "wrap {wrap}"
        );
        let background = editor.theme().ui.folded_bg;
        assert_eq!(painted(&editor, 1, background), (0..30).collect::<Vec<_>>());
        assert_eq!(painted(&editor, 2, background), Vec::<usize>::new());
    }
}

#[test]
fn line_numbers_are_the_first_lines_and_relative_ones_count_rows() {
    for wrap in [false, true] {
        let mut editor = editor(30, &numbered(8));
        editor.settings.editor.wrap = wrap;
        editor.settings.editor.line_numbers = true;
        feed(&mut editor, "2Gzf2jgg");

        let numbers = |editor: &Editor| -> Vec<String> {
            rows(editor, 4)
                .iter()
                .map(|row| row.split_whitespace().next().unwrap().to_string())
                .collect()
        };
        assert_eq!(numbers(&editor), ["1", "2", "5", "6"], "wrap {wrap}");

        editor.settings.editor.relative_numbers = true;
        assert_eq!(numbers(&editor), ["1", "1", "2", "3"], "wrap {wrap}");

        feed(&mut editor, "G");
        assert_eq!(numbers(&editor), ["5", "4", "3", "2"], "wrap {wrap}");
    }
}

#[test]
fn the_cursor_on_a_closed_fold_is_at_the_start_of_its_row() {
    for wrap in [false, true] {
        let mut editor = editor(30, &numbered(8));
        editor.settings.editor.wrap = wrap;
        feed(&mut editor, "4lzf2jj4l");
        assert_eq!(editor.cursor.line, 3);
        assert_eq!(final_cursor_cell(&render_editor_to_string(&editor)), (1, 4));

        feed(&mut editor, "k");
        assert_eq!(final_cursor_cell(&render_editor_to_string(&editor)), (0, 0));
    }
}

#[test]
fn wrapped_lines_below_a_closed_fold_keep_their_rows() {
    let long = "abcdefghij".repeat(3);
    let mut editor = editor(20, &format!("one\ntwo\n{long}\nlast\n"));
    editor.settings.editor.wrap = true;
    feed(&mut editor, "zfjj");

    assert_eq!(
        rows(&editor, 4),
        [
            fold_row("+--  2 lines: one", 20),
            long[..20].to_string(),
            long[20..].to_string(),
            "last".to_string(),
        ]
    );
    assert_eq!(final_cursor_cell(&render_editor_to_string(&editor)), (1, 0));
    feed(&mut editor, "j");
    assert_eq!(final_cursor_cell(&render_editor_to_string(&editor)), (3, 0));
}

#[test]
fn fold_text_does_not_scroll_sideways() {
    let long = "abcdefghij".repeat(6);
    let mut editor = editor(30, &format!("one\ntwo\n{long}\n"));
    feed(&mut editor, "zfj2j$");

    assert!(editor.h_offset > 0);
    assert_eq!(rows(&editor, 1), [fold_row("+--  2 lines: one", 30)]);

    let offset = editor.h_offset;
    feed(&mut editor, "k");
    assert_eq!(editor.h_offset, offset, "a fold never scrolls the view");
    feed(&mut editor, "zszezLzH");
    assert_eq!(rows(&editor, 1), [fold_row("+--  2 lines: one", 30)]);
}

#[test]
fn wide_characters_and_tabs_in_fold_text_stay_inside_a_narrow_pane() {
    let mut editor = editor(18, "\t中中中中中中中中\ttail\nb\nnext\n");
    feed(&mut editor, "zfj");

    assert_eq!(
        rows(&editor, 2),
        ["+--  2 lines: 中中".to_string(), "next".to_string()]
    );
}

#[test]
fn visual_mode_paints_a_selected_fold_row() {
    let mut editor = editor(30, &numbered(8));
    feed(&mut editor, "2Gzf2jggVj");

    let selection = editor.theme().ui.selection;
    assert_eq!(painted(&editor, 1, selection), (0..30).collect::<Vec<_>>());
    assert_eq!(painted(&editor, 2, selection), Vec::<usize>::new());
}

#[test]
fn each_split_shows_its_own_folds() {
    let mut editor = editor(61, &numbered(8));
    feed(&mut editor, "zf2j<C-w>v");
    feed(&mut editor, "zR");

    let left = fold_row("+--  3 lines: line 1", 30);
    assert_eq!(
        rows(&editor, 2),
        [format!("{left}│ine 1"), format!("{:30}│ine 2", "line 4"),]
    );
}

#[test]
fn a_click_on_a_fold_row_puts_the_cursor_on_the_fold() {
    let mut editor = editor(30, &numbered(8));
    feed(&mut editor, "2Gzf2jgg");

    for (row, line) in [(1, 1), (2, 4), (3, 5)] {
        for kind in [
            MouseEventKind::Down(MouseButton::Left),
            MouseEventKind::Up(MouseButton::Left),
        ] {
            handle_mouse_event(
                &mut editor,
                MouseEvent {
                    kind,
                    column: 2,
                    row,
                    modifiers: KeyModifiers::NONE,
                },
            );
        }
        assert_eq!(editor.cursor.line, line, "row {row}");
    }
}

#[test]
fn search_matches_below_a_closed_fold_are_highlighted() {
    let mut editor = editor(30, &numbered(30));
    feed(&mut editor, "2Gzf20jgg");
    feed(&mut editor, "/line 2[5]<CR>");

    let line = editor.cursor.line;
    assert_eq!(line, 24);
    assert_eq!(rows(&editor, 5)[4], "line 25");
    assert_eq!(editor.search_matches, [(24, 0, 7)]);
}

#[test]
fn a_labeled_jump_reaches_past_a_closed_fold() {
    let mut editor = editor(30, &numbered(30));
    feed(&mut editor, "2Gzf20jgg");
    feed(&mut editor, "s25");

    let targets = editor.labeled_jump_targets_for_line(24).unwrap();
    assert_eq!(targets.len(), 1);
    assert!(editor.labeled_jump_targets_for_line(3).unwrap().is_empty());
}

fn error_on(line: usize) -> Diagnostic {
    Diagnostic {
        line,
        end_line: line,
        col_start: 0,
        col_end: 4,
        severity: DiagnosticSeverity::Error,
        message: "problem".to_string(),
        source: None,
        code: None,
        tags: Default::default(),
    }
}

#[test]
fn a_fold_row_shows_the_signs_of_its_first_line_only() {
    let path = std::path::PathBuf::from("/nevi-fold-signs/notes.txt");
    let signs = |line: usize| {
        let mut editor = editor(30, &numbered(8));
        editor.settings.editor.sign_column = SignColumn::Yes;
        editor.buffer_mut().path = Some(path.clone());
        editor.set_diagnostics(path_to_uri(&path), vec![error_on(line)]);
        feed(&mut editor, "2Gzf2jgg");
        rows(&editor, 4)
            .iter()
            .map(|row| row.contains('●'))
            .collect::<Vec<_>>()
    };

    assert_eq!(signs(1), [false, true, false, false]);
    assert_eq!(signs(2), [false, false, false, false]);
    assert_eq!(signs(4), [false, false, true, false]);
}

#[test]
fn language_server_edits_and_jumps_keep_up_with_folds() {
    let mut editor = editor(30, &numbered(8));
    feed(&mut editor, "4Gzf2jgg");

    editor.apply_text_edits(&[TextEdit {
        start_line: 0,
        start_col: 0,
        end_line: 0,
        end_col: 0,
        new_text: "new 1\nnew 2\n".to_string(),
    }]);
    assert_eq!(editor.closed_folds().containing(5), Some((5, 7)));

    editor.goto_lsp_location(6, 2);
    assert_eq!((editor.cursor.line, editor.cursor.col), (6, 2));
    assert!(editor.closed_folds().is_empty());
}

#[test]
fn a_diagnostic_jump_opens_the_fold_it_lands_in() {
    let path = std::path::PathBuf::from("/nevi-fold-jump/notes.txt");
    let mut editor = editor(30, &numbered(8));
    editor.buffer_mut().path = Some(path.clone());
    editor.set_diagnostics(path_to_uri(&path), vec![error_on(4)]);
    feed(&mut editor, "4Gzf2jgg");

    assert!(editor.goto_next_diagnostic());
    assert_eq!(editor.cursor.line, 4);
    assert!(editor.closed_folds().is_empty());
}

#[test]
#[ignore = "CI render frame-budget guard; run explicitly with cargo test render_frame_budget -- --ignored --nocapture"]
fn render_frame_budget_many_closed_folds_stays_bounded() {
    let mut editor = Editor::default();
    editor.set_size(120, 40);
    editor.replace_buffer_content(&large_numbered_document(100_000));
    for first in (0..100_000).step_by(10) {
        editor.create_ex_fold(first, first + 7);
    }
    editor.cursor.line = 50_000;
    editor.viewport_offset = 49_950;
    editor.scroll_to_cursor();
    editor.render_damage.clear_after_full_render();
    assert_eq!(
        editor.closed_folds().containing(50_000),
        Some((50_000, 50_007))
    );

    assert_render_frame_budget(
        "large file with 10,000 closed folds",
        &editor,
        5,
        Duration::from_millis(100),
    );
}
