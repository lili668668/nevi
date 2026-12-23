//! References rows show the code with the symbol marked; code actions are
//! numbered and tagged, and 1-9 apply one.

use super::{handle_key, render_editor_to_string, screen_row_text};
use crate::editor::Editor;
use crate::lsp::{CodeActionItem, Location, TextEdit, path_to_uri};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::PathBuf;

fn temp_file(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nevi-lsp-pickers-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("main.go");
    std::fs::write(&path, text).unwrap();
    path
}

fn editor_on(path: &PathBuf) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(100, 30);
    editor.open_file(path.clone()).unwrap();
    editor
}

fn screen(editor: &Editor) -> Vec<String> {
    let rendered = render_editor_to_string(editor);
    (0..30).map(|row| screen_row_text(&rendered, row)).collect()
}

fn row_with<'a>(screen: &'a [String], needle: &str) -> &'a str {
    screen
        .iter()
        .find(|row| row.contains(needle))
        .unwrap_or_else(|| panic!("no row with {needle:?} in {screen:#?}"))
}

#[test]
#[cfg_attr(
    windows,
    ignore = "row paths only shrink at '/', so the code text is cut; see WINDOWS.md"
)]
fn references_show_each_line_of_code_with_the_symbol_title() {
    let path = temp_file(
        "refs",
        "package main\n\nfunc total(orders []int) int {\n\treturn 0\n}\n\nfunc main() {\n\tprintln(total(nil))\n}\n",
    );
    let mut editor = editor_on(&path);
    let uri = path_to_uri(&path);
    editor.show_references_picker(vec![
        Location {
            uri: uri.clone(),
            line: 2,
            col: 5,
        },
        Location {
            uri,
            line: 7,
            col: 9,
        },
    ]);
    let screen = screen(&editor);

    assert!(row_with(&screen, "╭─ References · total · 2 ─").ends_with('╮'));
    let first = row_with(&screen, "main.go:3: func total(orders []int)");
    assert!(first.contains("│▌"), "selected row has the bar: {first:?}");
    let second = row_with(&screen, "main.go:8: println(total(nil))");
    assert!(second.contains("│ "), "{second:?}");
    assert!(row_with(&screen, "╰─ Enter go · Esc close ─").ends_with('╯'));
    assert!(
        editor
            .status_message
            .as_deref()
            .is_none_or(|m| !m.contains("j/k to navigate"))
    );

    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

fn action(title: &str, kind: Option<&str>, uri: &str, text: &str) -> CodeActionItem {
    CodeActionItem {
        title: title.to_string(),
        kind: kind.map(str::to_string),
        is_preferred: false,
        edits: vec![(
            uri.to_string(),
            vec![TextEdit {
                start_line: 0,
                start_col: 0,
                end_line: 0,
                end_col: 0,
                new_text: text.to_string(),
            }],
        )],
        command: None,
    }
}

#[test]
fn code_actions_are_numbered_and_tagged_and_a_digit_applies_one() {
    let path = temp_file("actions", "package main\n");
    let mut editor = editor_on(&path);
    let uri = path_to_uri(&path);
    editor.show_code_actions_picker(vec![
        action(
            "Add test for total",
            Some("source.addTest"),
            &uri,
            "// test\n",
        ),
        action(
            "Extract function",
            Some("refactor.extract.function"),
            &uri,
            "// extract\n",
        ),
        action("Fix it", Some("quickfix"), &uri, "// fix\n"),
    ]);
    let screen = screen(&editor);

    assert!(row_with(&screen, "─ Code actions · 3 ─").contains('╮'));
    let row = |needle| {
        row_with(&screen, needle)
            .split('│')
            .nth(1)
            .unwrap()
            .to_string()
    };
    assert_eq!(row("Add test"), " 1  Add test for total     test ");
    assert_eq!(row("Extract"), " 2  Extract function    extract ");
    assert_eq!(row("Fix it"), " 3  Fix it                  fix ");
    assert!(row_with(&screen, "─ 1-9 pick · Enter apply ─").contains('╯'));

    // 4 has no action, so nothing happens and the picker stays.
    handle_key(
        &mut editor,
        KeyEvent::new(KeyCode::Char('4'), KeyModifiers::NONE),
    );
    assert!(editor.code_actions_picker.is_some());

    handle_key(
        &mut editor,
        KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE),
    );
    assert!(editor.code_actions_picker.is_none());
    assert_eq!(editor.buffer().content(), "// extract\npackage main\n");

    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

fn press(editor: &mut Editor, code: KeyCode) {
    handle_key(editor, KeyEvent::new(code, KeyModifiers::NONE));
}

fn selections_after(
    editor: &mut Editor,
    code: KeyCode,
    presses: usize,
    selected: fn(&Editor) -> usize,
) -> Vec<usize> {
    (0..presses)
        .map(|_| {
            press(editor, code);
            selected(editor)
        })
        .collect()
}

fn references_editor(name: &str, count: usize) -> (PathBuf, Editor) {
    let path = temp_file(name, &"total\n".repeat(count));
    let mut editor = editor_on(&path);
    let uri = path_to_uri(&path);
    editor.show_references_picker(
        (0..count)
            .map(|line| Location {
                uri: uri.clone(),
                line,
                col: 0,
            })
            .collect(),
    );
    (path, editor)
}

fn selected_reference(editor: &Editor) -> usize {
    editor.references_picker.as_ref().unwrap().selected
}

fn selected_action(editor: &Editor) -> usize {
    editor.code_actions_picker.as_ref().unwrap().selected
}

#[test]
fn page_keys_move_the_references_picker_by_the_rows_it_shows() {
    let (path, mut editor) = references_editor("refs-page", 40);
    let rows_on_screen = screen(&editor)
        .iter()
        .filter(|row| row.contains("main.go:"))
        .count();

    let down = selections_after(&mut editor, KeyCode::PageDown, 4, selected_reference);
    let up = selections_after(&mut editor, KeyCode::PageUp, 4, selected_reference);

    assert_eq!(rows_on_screen, 13);
    assert_eq!(down, [13, 26, 39, 39]);
    assert_eq!(up, [26, 13, 0, 0]);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn a_page_in_a_short_references_picker_stops_at_its_ends() {
    let (path, mut editor) = references_editor("refs-short", 5);

    let down = selections_after(&mut editor, KeyCode::PageDown, 2, selected_reference);
    let up = selections_after(&mut editor, KeyCode::PageUp, 2, selected_reference);

    assert_eq!(down, [4, 4]);
    assert_eq!(up, [0, 0]);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn page_keys_move_the_code_actions_picker_by_the_rows_it_shows() {
    let path = temp_file("actions-page", "package main\n");
    let mut editor = editor_on(&path);
    let uri = path_to_uri(&path);
    editor.show_code_actions_picker(
        (0..25)
            .map(|n| action(&format!("Choice {n:02}"), None, &uri, "// x\n"))
            .collect(),
    );
    let rows_on_screen = screen(&editor)
        .iter()
        .filter(|row| row.contains("Choice "))
        .count();

    let down = selections_after(&mut editor, KeyCode::PageDown, 4, selected_action);
    let up = selections_after(&mut editor, KeyCode::PageUp, 4, selected_action);

    assert_eq!(rows_on_screen, 10);
    assert_eq!(down, [10, 20, 24, 24]);
    assert_eq!(up, [14, 4, 0, 0]);
    assert_eq!(editor.buffer().content(), "package main\n");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}
