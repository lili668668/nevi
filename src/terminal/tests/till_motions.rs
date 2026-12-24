//! `t`/`T` under operators, where Neovim cannot be the oracle.

use super::handle_key;
use crate::config::{KeymapEntry, Settings};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_with(settings: Settings, text: &str) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor
}

#[test]
fn indent_accepts_a_till_that_does_not_move() {
    for keys in [">tb", "ll>Tb"] {
        let mut editor = editor_with(Settings::default(), "abc\ndef\n");

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().content(), "    abc\ndef\n", "{keys}");
    }
}

#[test]
fn indent_ignores_a_till_without_a_target() {
    let mut editor = editor_with(Settings::default(), "abc\n");

    feed(&mut editor, ">tz");

    assert_eq!(editor.buffer().content(), "abc\n");
}

#[test]
fn normal_mapping_can_delete_a_repeated_till() {
    let mut settings = Settings::default();
    settings.keymap.normal.push(KeymapEntry {
        from: "X".to_string(),
        to: "dt,".to_string(),
    });
    let mut editor = editor_with(settings, "a, bb, c\n");

    feed(&mut editor, "X");
    assert_eq!(editor.buffer().content(), ", bb, c\n");

    feed(&mut editor, "d;");
    assert_eq!(editor.buffer().content(), ", c\n");
    assert_eq!(editor.mode, Mode::Normal);
}
