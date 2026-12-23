use super::{final_cursor_cell, handle_key, render_editor_to_string, screen_row_text};
use crate::config::WrapWidth;
use crate::editor::Editor;
use crate::input::Motion;
use crate::input::key_notation::parse_key_sequence;

fn rendered_tilde_count(content: &str, wrap: bool) -> usize {
    let mut editor = Editor::default();
    editor.set_size(80, 12);
    // The tilde is the observable for end-of-buffer rows; rich mode renders
    // them blank, so these probes pin minimal mode.
    editor.settings.ui.style = Some(crate::config::UiStyle::Minimal);
    editor.settings.editor.wrap = wrap;
    editor.settings.editor.wrap_width = crate::config::WrapWidth::Columns(80);
    editor.replace_buffer_content(content);

    render_editor_to_string(&editor).matches('~').count()
}

#[test]
fn full_render_treats_trailing_empty_rope_line_as_end_of_buffer() {
    for wrap in [false, true] {
        assert_eq!(
            rendered_tilde_count("alpha\nbeta\n", wrap),
            8,
            "wrap={wrap}"
        );
    }
}

#[test]
fn full_render_keeps_real_final_blank_line_visible() {
    for wrap in [false, true] {
        assert_eq!(
            rendered_tilde_count("alpha\nbeta\n\n", wrap),
            7,
            "wrap={wrap}"
        );
    }
}

#[test]
fn full_render_after_wrapped_file_end_shows_context_above_last_line() {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.settings.editor.scroll_off = 8;
    editor.settings.editor.wrap = true;
    editor.settings.editor.wrap_width = crate::config::WrapWidth::Columns(80);
    let content = (1..=100)
        .map(|line| format!("line {line:03}\n"))
        .collect::<String>();
    editor.replace_buffer_content(&content);
    editor.apply_motion(Motion::FileEnd, 1);

    let rendered = render_editor_to_string(&editor);

    assert!(
        rendered.contains("line 079"),
        "render should keep visible context above the final line; output={rendered:?}"
    );
    assert!(
        rendered.contains("line 100"),
        "render should still include the final line; output={rendered:?}"
    );
}

#[test]
fn full_render_after_wrapped_file_end_shows_tall_final_line_cursor_segment() {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.settings.editor.scroll_off = 8;
    editor.settings.editor.wrap = true;
    editor.settings.editor.wrap_width = crate::config::WrapWidth::Columns(20);
    editor.replace_buffer_content(&format!("context\nCURSOR_PREFIX{}\n", "x".repeat(5_000)));
    editor.apply_motion(Motion::FileEnd, 1);

    let rendered = render_editor_to_string(&editor);

    assert!(
        rendered.contains("CURSOR_PREFIX"),
        "render should include the final line cursor segment; output={rendered:?}"
    );
}

#[test]
fn full_render_after_wrapped_file_end_in_horizontal_split_shows_final_context() {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.settings.editor.scroll_off = 8;
    editor.settings.editor.wrap = true;
    editor.settings.editor.wrap_width = crate::config::WrapWidth::Columns(80);
    let content = (1..=100)
        .map(|line| format!("line {line:03}\n"))
        .collect::<String>();
    editor.replace_buffer_content(&content);
    editor.hsplit(None).expect("horizontal split");
    editor.apply_motion(Motion::FileEnd, 1);

    let rendered = render_editor_to_string(&editor);

    assert!(
        rendered.contains("line 090"),
        "active split should show context above EOF; output={rendered:?}"
    );
    assert!(
        rendered.contains("line 100"),
        "active split should show the final cursor line; output={rendered:?}"
    );
}

/// 200 cells of running alphabet, so a row broken at the wrong column reads
/// differently.
fn long_line() -> String {
    ('a'..='z').cycle().take(200).collect()
}

fn wrapped_editor(width: u16) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(width, 12);
    editor.settings.editor.wrap = true;
    editor.replace_buffer_content(&format!("{}\n", long_line()));
    editor
}

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

/// Screen column where a pane's text starts, and how many columns it has.
fn text_area(editor: &Editor, pane_idx: usize) -> (usize, usize) {
    let pane = &editor.panes()[pane_idx];
    let gutter = editor.gutter_width(pane.buffer_idx);
    (
        usize::from(pane.rect.x) + gutter,
        usize::from(pane.rect.width) - gutter,
    )
}

fn pane_text_rows(editor: &Editor, pane_idx: usize, rows: usize) -> Vec<String> {
    let rendered = render_editor_to_string(editor);
    let (start, width) = text_area(editor, pane_idx);
    (0..rows)
        .map(|row| {
            let text: String = screen_row_text(&rendered, row)
                .chars()
                .skip(start)
                .take(width)
                .collect();
            text.trim_end().to_string()
        })
        .collect()
}

fn broken_at(width: usize, rows: usize) -> Vec<String> {
    let line: Vec<char> = long_line().chars().collect();
    let mut broken: Vec<String> = line.chunks(width).map(|row| row.iter().collect()).collect();
    broken.resize(rows, String::new());
    broken
}

/// `gj` from the start of the long line lands one row down, `width` cells on.
fn assert_display_lines_are(editor: &mut Editor, width: usize) {
    let (text_start, _) = text_area(editor, editor.active_pane_idx());
    feed(editor, "0gj");
    assert_eq!((editor.cursor.line, editor.cursor.col), (0, width));
    assert_eq!(
        final_cursor_cell(&render_editor_to_string(editor)),
        (1, text_start)
    );
    feed(editor, "g$");
    assert_eq!(editor.cursor.col, (2 * width - 1).min(199));
    feed(editor, "gk0");
    assert_eq!((editor.cursor.line, editor.cursor.col), (0, 0));
}

#[test]
fn wrap_follows_the_window_text_width_past_eighty_columns() {
    let mut editor = wrapped_editor(120);
    let (_, width) = text_area(&editor, 0);
    assert_eq!(width, 114, "120 columns less the gutter");

    assert_eq!(pane_text_rows(&editor, 0, 3), broken_at(114, 3));
    assert_display_lines_are(&mut editor, 114);
}

#[test]
fn a_numeric_wrap_width_still_wraps_there_on_a_wider_window() {
    let mut editor = wrapped_editor(120);
    editor.settings.editor.wrap_width = WrapWidth::Columns(80);

    assert_eq!(pane_text_rows(&editor, 0, 4), broken_at(80, 4));
    assert_display_lines_are(&mut editor, 80);
}

#[test]
fn window_wrap_width_follows_resizes_and_gutter_changes() {
    let mut editor = wrapped_editor(120);

    editor.set_size(100, 12);
    assert_eq!(pane_text_rows(&editor, 0, 4), broken_at(94, 4));
    assert_display_lines_are(&mut editor, 94);

    feed(&mut editor, ":set nonu<CR>");
    assert_eq!(pane_text_rows(&editor, 0, 4), broken_at(98, 4));
    assert_display_lines_are(&mut editor, 98);

    editor.set_size(160, 12);
    assert_eq!(pane_text_rows(&editor, 0, 3), broken_at(158, 3));
    assert_display_lines_are(&mut editor, 158);
}

#[test]
fn each_vertical_split_pane_wraps_at_its_own_width() {
    let mut editor = wrapped_editor(200);
    editor.vsplit(None).expect("split");
    feed(&mut editor, "<C-w>>");
    let widths = [text_area(&editor, 0).1, text_area(&editor, 1).1];
    assert_ne!(widths[0], widths[1]);

    for (pane_idx, width) in widths.into_iter().enumerate() {
        assert_eq!(
            pane_text_rows(&editor, pane_idx, 4),
            broken_at(width, 4),
            "pane {pane_idx}"
        );
    }
    for (pane_idx, width) in widths.into_iter().enumerate() {
        editor.focus_pane(pane_idx);
        assert_display_lines_are(&mut editor, width);
    }
}

#[test]
fn clicks_land_on_the_character_rendered_under_a_window_wrapped_row() {
    let mut editor = wrapped_editor(200);
    editor.vsplit(None).expect("split");
    feed(&mut editor, "<C-w>>");

    for pane_idx in [0, 1] {
        let (start, width) = text_area(&editor, pane_idx);
        let shown = pane_text_rows(&editor, pane_idx, 2);
        editor.click_at(pane_idx, (start + 3) as u16, 1);
        assert_eq!(
            (editor.cursor.line, editor.cursor.col),
            (0, width + 3),
            "pane {pane_idx}"
        );
        assert_eq!(
            long_line().chars().nth(editor.cursor.col),
            shown[1].chars().nth(3),
            "pane {pane_idx}"
        );
    }
}

fn assert_cursor_is_inside_its_pane(editor: &Editor, after: &str) {
    let rect = editor.panes()[editor.active_pane_idx()].rect;
    let (x, y) =
        super::super::Terminal::screen_cell_for(editor, editor.cursor.line, editor.cursor.col);
    assert!(
        (rect.y..rect.y + rect.height).contains(&y) && (rect.x..rect.x + rect.width).contains(&x),
        "after {after}: cursor at ({x}, {y}), pane {rect:?}"
    );
}

#[test]
fn the_cursor_stays_in_view_when_its_window_changes_size() {
    type Resize = fn(&mut Editor);
    let resizes: [(&str, Resize); 8] = [
        ("a narrower terminal", |e| e.set_size(110, 12)),
        ("a wider terminal", |e| e.set_size(400, 12)),
        ("a shorter terminal", |e| e.set_size(260, 6)),
        ("narrowing the window", |e| {
            for _ in 0..12 {
                e.decrease_window_width();
            }
        }),
        ("equalizing the windows", |e| {
            e.maximize_window_width();
            feed(e, "20GztL");
            e.equalize_windows();
        }),
        ("closing the other window", |e| e.close_other_panes()),
        ("opening the explorer", |e| e.open_explorer()),
        ("widening the explorer", |e| {
            e.open_explorer();
            e.scroll_to_cursor();
            for _ in 0..12 {
                e.widen_explorer();
            }
        }),
    ];
    for wrap in [true, false] {
        for (after, resize) in resizes {
            for keys in ["20GztL$", "20GzbH4j", "41G$"] {
                let mut editor = Editor::default();
                editor.set_size(260, 12);
                editor.settings.editor.wrap = wrap;
                let paragraphs = format!("{}\n", "word ".repeat(23)).repeat(40);
                editor.replace_buffer_content(&format!("{paragraphs}{}\n", long_line().repeat(8)));
                editor.vsplit(None).expect("split");
                feed(&mut editor, keys);
                assert_cursor_is_inside_its_pane(&editor, keys);

                resize(&mut editor);

                assert_cursor_is_inside_its_pane(
                    &editor,
                    &format!("{after} (wrap {wrap}, {keys})"),
                );
            }
        }
    }
}
