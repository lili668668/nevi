//! `f`/`F`/`t`/`T`/`;`/`,` in Visual mode, where Neovim cannot be the oracle.

use super::handle_key;
use crate::config::{KeymapEntry, Settings};
use crate::editor::{Editor, Mode};
use crate::input::FindCharType;
use crate::input::key_notation::parse_key_sequence;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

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

fn editor(text: &str) -> Editor {
    editor_with(Settings::default(), text)
}

fn editor_with_visual_mappings(mappings: &[(&str, &str)], text: &str) -> Editor {
    let mut settings = Settings::default();
    for (from, to) in mappings {
        settings.keymap.visual.push(KeymapEntry {
            from: from.to_string(),
            to: to.to_string(),
        });
    }
    editor_with(settings, text)
}

#[test]
fn visual_find_target_is_not_remapped() {
    let mut editor = editor_with_visual_mappings(&[("x", "l")], "abxcd\n");

    feed(&mut editor, "vfx");

    assert_eq!(editor.mode, Mode::Visual);
    assert_eq!(editor.cursor.col, 2);
}

#[test]
fn visual_find_keys_can_still_be_mapped() {
    for from in ["f", "F", "t", "T", ";", ","] {
        let mut editor = editor_with_visual_mappings(&[(from, "l")], "abcabc\n");

        feed(&mut editor, "v");
        feed(&mut editor, from);

        assert_eq!(editor.cursor.col, 1, "{from}");
        assert!(!editor.input_state.has_pending_sequence(), "{from}");
    }
}

#[test]
fn visual_mapping_can_expand_to_a_find() {
    let mut editor = editor_with_visual_mappings(&[("X", "fa")], "one a two a end\n");

    feed(&mut editor, "vX");
    assert_eq!(editor.cursor.col, 4);

    feed(&mut editor, "<Esc>0v2X");
    assert_eq!(editor.cursor.col, 10);
}

#[test]
fn visual_mapping_ending_in_find_takes_the_next_typed_key_unmapped() {
    let mut editor = editor_with_visual_mappings(&[("X", "f"), ("a", "l")], "one a end\n");

    feed(&mut editor, "vXa");

    assert_eq!(editor.cursor.col, 4);
}

#[test]
fn visual_find_accepts_digit_and_wide_character_targets() {
    let mut editor = editor("ab 中文 10\n");

    feed(&mut editor, "vf文");
    assert_eq!(editor.cursor.col, 4);

    feed(&mut editor, "f0");
    assert_eq!(editor.cursor.col, 7);
    assert_eq!(editor.input_state.count, None);
}

#[test]
fn visual_and_normal_mode_share_the_last_find() {
    let mut editor = editor("one a two a three a end\n");

    feed(&mut editor, "fa");
    assert_eq!(editor.cursor.col, 4);
    feed(&mut editor, "v;");
    assert_eq!(editor.cursor.col, 10);
    feed(&mut editor, "<Esc>0vtw<Esc>");
    assert_eq!(
        editor.input_state.last_find_char,
        Some((FindCharType::TillForward, 'w'))
    );
    feed(&mut editor, "0;");
    assert_eq!(editor.cursor.col, 6);
}

#[test]
fn visual_pending_find_is_cancelled_by_non_character_keys() {
    let cancel_keys = [
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('['), KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
    ];

    for cancel in cancel_keys {
        let mut editor = editor("one a two f end\nsecond\n");
        feed(&mut editor, "vfa3f");
        handle_key(&mut editor, cancel);

        assert_eq!(editor.mode, Mode::Visual, "{cancel:?}");
        assert_eq!(
            (editor.cursor.line, editor.cursor.col),
            (0, 4),
            "{cancel:?}"
        );
        assert_eq!(
            (editor.visual.anchor_line, editor.visual.anchor_col),
            (0, 0)
        );
        assert!(!editor.input_state.has_pending_sequence(), "{cancel:?}");
        assert_eq!(
            editor.input_state.last_find_char,
            Some((FindCharType::Forward, 'a')),
            "{cancel:?}"
        );
    }
}

#[test]
fn visual_find_searches_for_tab_enter_and_control_keys() {
    let keys = [
        (KeyCode::Tab, KeyModifiers::NONE, '\t'),
        (KeyCode::Enter, KeyModifiers::NONE, '\r'),
        (KeyCode::Char('d'), KeyModifiers::CONTROL, '\u{4}'),
    ];
    for (code, modifiers, target) in keys {
        let mut editor = editor("one a two f end\nsecond\n");
        feed(&mut editor, "vfa3f");
        handle_key(&mut editor, KeyEvent::new(code, modifiers));

        assert_eq!(editor.mode, Mode::Visual, "{target:?}");
        assert_eq!(editor.cursor.col, 4, "{target:?}");
        assert!(!editor.input_state.has_pending_sequence(), "{target:?}");
        assert_eq!(
            editor.input_state.last_find_char,
            Some((FindCharType::Forward, target))
        );
    }
}

#[test]
fn visual_find_accepts_an_altgr_character() {
    let mut editor = editor("ab@cd\n");

    feed(&mut editor, "vf");
    handle_key(
        &mut editor,
        KeyEvent::new(
            KeyCode::Char('@'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        ),
    );

    assert_eq!(editor.cursor.col, 2);
}

#[test]
fn leaving_visual_mode_drops_a_pending_find() {
    let mut editor = editor("abc\n");

    feed(&mut editor, "vf");
    editor.enter_normal_mode();

    assert!(!editor.input_state.has_pending_sequence());
}

#[test]
fn visual_g_prefixed_keys_do_not_start_a_find() {
    for keys in ["gf", "gF", "gt", "gT", "g;", "g,"] {
        let mut editor = editor("abcabc\n");
        feed(&mut editor, "fbv0");
        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Visual, "{keys}");
        assert_eq!(editor.cursor.col, 0, "{keys}");
        assert!(!editor.input_state.has_pending_sequence(), "{keys}");
    }
}
