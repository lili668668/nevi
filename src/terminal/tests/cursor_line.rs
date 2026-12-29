//! The `cursor_line` background: when it shows and how it repaints.

use super::transparent::{COLS, ROWS, Screen, cell, draw, find, replay};
use super::{
    UNNECESSARY_TEXT_KEEP, fade_toward, handle_key, render_editor_to_string, unique_temp_dir,
};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crate::lsp::types::{Diagnostic, DiagnosticSeverity, DiagnosticTags};
use crate::mouse::handle_mouse_event;
use crate::theme::Theme;
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

const SOURCE: &str = "fn main() {\n    let answer = 42;\n    let other = \"text\";\n}\n";

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).expect("parse keys") {
        handle_key(editor, key);
    }
}

fn editor_with(content: &str) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(COLS, ROWS);
    editor.replace_buffer_content(content);
    editor
}

fn theme(editor: &Editor) -> Theme {
    editor.theme_manager.theme().clone()
}

/// The backgrounds of one screen row, across the pane.
fn row_backgrounds(screen: &Screen, row: usize) -> Vec<crossterm::style::Color> {
    screen[row].iter().map(|cell| cell.bg).collect()
}

#[test]
fn the_cursor_line_is_highlighted_by_default() {
    let mut editor = editor_with("alpha\nbravo\n");
    let theme = theme(&editor);

    let screen = draw(&editor);
    assert_eq!(
        row_backgrounds(&screen, 0),
        vec![theme.ui.cursor_line; COLS as usize]
    );
    assert!(!row_backgrounds(&screen, 1).contains(&theme.ui.cursor_line));

    feed(&mut editor, ":set nocul<CR>");
    assert!(!row_backgrounds(&draw(&editor), 0).contains(&theme.ui.cursor_line));
}

/// Draws with `cursor_line` off and on, and expects every cell to keep its text
/// and text color.
fn assert_cursor_line_keeps_text_colors(editor: &mut Editor) -> Screen {
    editor.settings.editor.cursor_line = false;
    let off = draw(editor);
    editor.settings.editor.cursor_line = true;
    let on = draw(editor);
    for (row, (off, on)) in off.iter().zip(&on).enumerate() {
        for (col, (off, on)) in off.iter().zip(on).enumerate() {
            assert_eq!(off.ch, on.ch, "text at {row},{col}");
            assert_eq!(off.fg, on.fg, "text color at {row},{col}");
        }
    }
    assert_ne!(on, off, "the cursor line is drawn");
    on
}

#[test]
fn the_cursor_line_never_changes_a_text_color() {
    let dir = unique_temp_dir("nevi_cursor_line_colors");
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let file = dir.join("main.rs");
    std::fs::write(&file, SOURCE).expect("write file");
    let mut editor = Editor::default();
    editor.set_size(COLS, ROWS);
    editor.open_file(file.clone()).expect("open file");
    editor.maybe_update_syntax();
    feed(&mut editor, "j");
    let theme = theme(&editor);

    let screen = assert_cursor_line_keeps_text_colors(&mut editor);
    assert_ne!(cell(&screen, "let answer").fg, theme.ui.foreground);
    let syntax = cell(&screen, "answer").fg;

    editor.set_diagnostics(
        crate::lsp::path_to_uri(&file),
        vec![Diagnostic {
            line: 1,
            col_start: 8,
            end_line: 1,
            col_end: 14,
            message: "unused".to_string(),
            severity: DiagnosticSeverity::Warning,
            source: None,
            code: None,
            tags: DiagnosticTags {
                unnecessary: true,
                deprecated: false,
            },
        }],
    );
    let screen = assert_cursor_line_keeps_text_colors(&mut editor);
    assert_eq!(
        cell(&screen, "answer").fg,
        fade_toward(syntax, theme.ui.background, UNNECESSARY_TEXT_KEEP)
    );

    feed(&mut editor, "s");
    assert!(editor.labeled_jump.is_some());
    let screen = assert_cursor_line_keeps_text_colors(&mut editor);
    assert_ne!(cell(&screen, "answer").fg, syntax, "dimmed by the jump");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn visual_mode_hides_the_cursor_line_until_it_ends() {
    for wrap in [false, true] {
        for enter in ["v", "V", "<C-v>", "gh", "v/br"] {
            let long = "bravo ".repeat(30);
            let mut editor = editor_with(&format!("alpha\n{long}\ncharlie\n"));
            editor.settings.editor.cursor_line = true;
            editor.settings.editor.wrap = wrap;
            feed(&mut editor, "j");
            let theme = theme(&editor);
            let rows = if wrap { 1..3 } else { 1..2 };
            let assert_highlighted = |editor: &Editor, when: &str| {
                let screen = draw(editor);
                for row in rows.clone() {
                    assert_eq!(
                        row_backgrounds(&screen, row),
                        vec![theme.ui.cursor_line; COLS as usize],
                        "{when}, wrap={wrap}, row {row}"
                    );
                }
            };
            assert_highlighted(&editor, "before");

            feed(&mut editor, enter);
            assert!(editor.selection_mode().is_visual(), "{enter}");
            let screen = draw(&editor);
            for row in 0..editor.text_rows() {
                assert!(
                    !row_backgrounds(&screen, row).contains(&theme.ui.cursor_line),
                    "{enter}, wrap={wrap}, row {row}"
                );
            }
            let (row, col) = find(&screen, "2 ");
            assert_eq!(row, 1, "{enter}");
            assert_eq!(screen[row][col].fg, theme.ui.line_number_active, "{enter}");

            feed(&mut editor, "<Esc>");
            if editor.mode.is_visual() {
                feed(&mut editor, "<Esc>");
            }
            assert_eq!(editor.mode, Mode::Normal, "{enter}");
            feed(&mut editor, "0");
            assert_highlighted(&editor, enter);
        }
    }
}

/// A terminal screen that only ever gets the frames the damage asks for.
struct Frames {
    bytes: String,
}

impl Frames {
    fn new(editor: &mut Editor) -> Self {
        let bytes = render_editor_to_string(editor);
        editor.render_damage.clear_after_full_render();
        Self { bytes }
    }

    /// Draws one frame and expects the screen a full redraw would give, the
    /// command line aside.
    fn assert_next_matches_full_redraw(&mut self, editor: &mut Editor, step: &str) {
        self.bytes.push_str(&render_editor_to_string(editor));
        editor.render_damage.mark_full();
        let full = draw(editor);
        editor.render_damage.clear_after_full_render();
        let shown = replay(&self.bytes);
        let rows = usize::from(ROWS) - 1;
        for (row, (shown, full)) in shown.iter().zip(&full).take(rows).enumerate() {
            assert_eq!(shown, full, "{step}: row {row}");
        }
    }
}

fn click(editor: &mut Editor, column: u16, row: u16) {
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        handle_mouse_event(
            editor,
            MouseEvent {
                kind,
                column,
                row,
                modifiers: KeyModifiers::NONE,
            },
        );
    }
    editor.sync_active_pane_view();
}

#[test]
fn repainting_in_and_out_of_visual_mode_matches_a_full_redraw() {
    for wrap in [false, true] {
        let long = "bravo ".repeat(30);
        let mut editor = editor_with(&format!("alpha\n{long}\ncharlie\ndelta\necho\n"));
        editor.settings.editor.cursor_line = true;
        editor.settings.editor.wrap = wrap;
        let mut frames = Frames::new(&mut editor);

        // Each step is what one frame has to catch up with.
        let steps = [
            "j", "j", "k", "v", "j", "<Esc>", "j", "k", "V", "k", "<Esc>", "<C-v>", "j", "<Esc>",
            "gv", "<Esc>", "k", "V", "d", "j", "u", "v", "y", "j", "i", "<C-o>", "v", "l", "<Esc>",
            "<Esc>", "j", "gh", "<Esc>", "gg", "V", "j", "j", "<Esc>k",
        ];
        for step in steps {
            feed(&mut editor, step);
            frames.assert_next_matches_full_redraw(&mut editor, &format!("{step}, wrap={wrap}"));
        }

        feed(&mut editor, "v");
        frames.assert_next_matches_full_redraw(&mut editor, "v before a click");
        click(&mut editor, 6, 0);
        assert_eq!(editor.mode, Mode::Normal);
        frames.assert_next_matches_full_redraw(&mut editor, &format!("click, wrap={wrap}"));
    }
}

/// Keys typed faster than frames are drawn share one repaint.
#[test]
fn keys_sharing_a_frame_leave_no_cursor_line_behind() {
    for (frame, partial_rows) in [
        ("jj", Some(vec![0, 1, 2])),
        ("jjk", Some(vec![0, 1, 2])),
        ("V<Esc>j", None),
    ] {
        let mut editor = editor_with("alpha\nbravo\ncharlie\ndelta\n");
        editor.settings.editor.cursor_line = true;
        let mut frames = Frames::new(&mut editor);

        feed(&mut editor, frame);

        let damage = &editor.render_damage;
        assert_eq!(
            (!damage.requires_full_render()).then(|| damage.dirty_editor_rows()),
            partial_rows,
            "{frame}"
        );
        frames.assert_next_matches_full_redraw(&mut editor, frame);
    }
}
