//! A recording that `:normal` starts or stops, where the oracle cannot look:
//! the recording sign in the status line.

use super::{handle_key, render_editor_to_string};
use crate::config::UiStyle;
use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;

fn editor() -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    // Minimal mode spells the sign out; rich mode draws a glyph.
    editor.settings.ui.style = Some(UiStyle::Minimal);
    editor.replace_buffer_content("ab\ncd\n");
    editor
}

fn keys(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn shows_recording(editor: &Editor, register: char) -> bool {
    render_editor_to_string(editor).contains(&format!("@{register}]"))
}

#[test]
fn normal_starts_a_recording_whose_sign_stays_after_the_command() {
    let mut editor = editor();

    keys(&mut editor, ":normal qax<CR>");

    assert!(shows_recording(&editor, 'a'));
    keys(&mut editor, "lq");
    assert!(!shows_recording(&editor, 'a'));
    assert_eq!(
        editor.registers.get(Some('a')).map(|text| text.as_str()),
        Some("l")
    );
}

#[test]
fn normal_stops_a_recording_and_takes_the_sign_away() {
    let mut editor = editor();

    keys(&mut editor, "qa:normal q<CR>");

    assert!(!shows_recording(&editor, 'a'));
    assert_eq!(
        editor.registers.get(Some('a')).map(|text| text.as_str()),
        Some(":normal q\r")
    );
}

#[test]
fn a_register_being_executed_leaves_the_recording_alone_in_normal() {
    let mut editor = editor();
    editor
        .macros
        .set_macro('z', parse_key_sequence(":normal qax<CR>").unwrap());

    keys(&mut editor, "@z");

    assert!(!shows_recording(&editor, 'a'));
}
