//! Select mode where the oracle cannot see: mappings from the config, paste,
//! read-only buffers and a pending `CTRL-R`.

use super::handle_key;
use crate::config::{KeymapEntry, Settings};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_with(settings: Settings) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content("abc def\nghi jkl\n");
    editor
}

fn mapped(from: &str, to: &str) -> Editor {
    let mut settings = Settings::default();
    settings.keymap.visual = vec![KeymapEntry {
        from: from.to_string(),
        to: to.to_string(),
    }];
    editor_with(settings)
}

fn text(editor: &Editor) -> String {
    editor.buffer().content()
}

#[test]
fn a_visual_mapping_on_a_printable_key_leaves_it_typed_in_select_mode() {
    let mut editor = mapped("X", "d");

    feed(&mut editor, "ghX<Esc>");

    assert_eq!(text(&editor), "Xbc def\nghi jkl\n");

    let mut editor = mapped("X", "d");

    feed(&mut editor, "gh<C-g>X");

    assert_eq!(text(&editor), "bc def\nghi jkl\n");
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn a_visual_mapping_on_a_key_that_types_nothing_applies_and_keeps_select_mode() {
    let mut editor = mapped("<C-e>", "l");

    feed(&mut editor, "gh<C-e>");

    assert!(editor.is_select_mode());

    feed(&mut editor, "X<Esc>");

    assert_eq!(text(&editor), "Xc def\nghi jkl\n");
}

#[test]
fn a_visual_mapping_that_ends_the_selection_ends_select_mode() {
    let mut editor = mapped("<C-e>", "d");

    feed(&mut editor, "gh<C-e>");

    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(text(&editor), "bc def\nghi jkl\n");
}

#[test]
fn a_paste_replaces_the_selection_and_fills_no_register() {
    let mut editor = editor_with(Settings::default());
    feed(&mut editor, "yiwwgh<Right><Right>");

    editor.paste_text("xyz");

    assert_eq!(text(&editor), "abc xyz\nghi jkl\n");
    feed(&mut editor, "<Esc>0P");
    assert_eq!(text(&editor), "abcabc xyz\nghi jkl\n");
}

#[test]
fn typing_over_a_selection_leaves_a_read_only_buffer_alone() {
    for keys in ["wghX", "wgh<BS>", "gHX", "g<C-h>jX"] {
        let mut editor = editor_with(Settings::default());
        editor.open_virtual_read_only_buffer("[read-only]", "abc def\nghi jkl\n", None);

        feed(&mut editor, keys);

        assert_eq!(text(&editor), "abc def\nghi jkl\n", "{keys}");
        assert_eq!(editor.mode, Mode::Normal, "{keys}");
    }
}

#[test]
fn the_register_name_after_ctrl_r_is_not_typed_over_the_selection() {
    let mut editor = editor_with(Settings::default());

    feed(&mut editor, "gh<C-r>a");

    assert!(editor.is_select_mode());
    assert_eq!(text(&editor), "abc def\nghi jkl\n");
}
