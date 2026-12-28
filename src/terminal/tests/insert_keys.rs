//! Insert mode where the oracle cannot look: the mode in the status line while
//! the command after `i_CTRL-O` runs, and error messages.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::handle_key;
use crate::config::{KeymapEntry, KeymapLookup, KeymapSettings};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;

fn editor_with(text: &str) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor
}

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

#[test]
fn the_status_line_names_the_mode_ctrl_o_goes_back_to() {
    for (keys, label) in [("i<C-o>", "(INSERT)"), ("R<C-o>", "(REPLACE)")] {
        let mut editor = editor_with("abc\n");

        feed(&mut editor, keys);
        let shown = editor.insert_restart.map(|restart| restart.label());
        assert_eq!(shown, Some(label), "{keys}");
        assert_eq!(editor.mode, Mode::Normal, "{keys}");

        feed(&mut editor, "l");
        assert!(editor.insert_restart.is_none(), "{keys}");
    }
}

#[test]
fn the_last_inserted_text_before_any_insert_is_reported() {
    let mut editor = editor_with("abc\n");

    feed(&mut editor, "vl\".p");

    assert_eq!(
        editor.status_message.as_deref(),
        Some("E29: No inserted text yet")
    );
    assert_eq!(editor.buffer().content(), "abc\n");
    assert_eq!(editor.mode, Mode::Visual);
}

#[test]
fn ctrl_w_from_an_insert_mapping_does_not_start_an_undo_step() {
    let mut editor = editor_with("one two\n");
    editor.keymap = KeymapLookup::from_settings(&KeymapSettings {
        insert: vec![KeymapEntry {
            from: "<C-l>".to_string(),
            to: "<C-w>".to_string(),
        }],
        ..KeymapSettings::default()
    })
    .0;

    feed(&mut editor, "A xy");
    handle_key(
        &mut editor,
        KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL),
    );
    feed(&mut editor, "z<Esc>u");

    assert_eq!(editor.buffer().content(), "one two\n");
}
