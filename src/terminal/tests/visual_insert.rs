//! Visual `I`, `A` and `c` where the oracle cannot go: bracketed paste and
//! read-only buffers.

use super::handle_key;
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_with(text: &str) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor
}

#[test]
fn text_pasted_into_a_block_insert_goes_to_every_line() {
    for (keys, expected) in [
        ("l<C-v>jI", "aZZbc\ndZZef\n"),
        ("l<C-v>jA", "abZZc\ndeZZf\n"),
        ("l<C-v>jc", "aZZc\ndZZf\n"),
    ] {
        let mut editor = editor_with("abc\ndef\n");

        feed(&mut editor, keys);
        editor.paste_text("ZZ");
        feed(&mut editor, "<Esc>");

        assert_eq!(editor.buffer().content(), expected, "{keys}");
    }
}

#[test]
fn a_pasted_line_break_keeps_a_block_insert_on_the_first_line() {
    let mut editor = editor_with("abc\ndef\n");

    feed(&mut editor, "l<C-v>jI");
    editor.paste_text("Z\nZ");
    feed(&mut editor, "<Esc>");

    assert_eq!(editor.buffer().content(), "aZ\nZbc\ndef\n");
}

#[test]
fn pasting_over_a_selection_down_to_an_empty_last_line_keeps_the_final_newline() {
    let mut editor = editor_with("abc\n\n");

    feed(&mut editor, "llvG");
    editor.paste_text("Z");

    assert_eq!(editor.buffer().content(), "abZ\n");
}

#[test]
fn a_read_only_buffer_refuses_visual_insert_and_append() {
    for keys in ["vlI", "vlA", "VI", "VA"] {
        let mut editor = Editor::default();
        editor.set_size(80, 24);
        editor.open_virtual_read_only_buffer("preview", "open line\nnext\n", None);

        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Normal, "{keys}");
        assert_eq!(
            editor.status_message.as_deref(),
            Some("Buffer is read-only"),
            "{keys}"
        );
        assert_eq!(editor.buffer().content(), "open line\nnext\n", "{keys}");
    }
}
