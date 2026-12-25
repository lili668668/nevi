//! Visual `p` and friends where the oracle cannot go: the system clipboard,
//! read-only buffers and bracketed paste.

use super::handle_key;
use crate::editor::{Editor, Mode, RegisterContent};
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

/// What another program copied: only the text, with nothing to say its kind.
fn copy_elsewhere(editor: &mut Editor, text: &str) {
    editor
        .registers
        .set(Some('+'), RegisterContent::Chars(text.to_string()));
}

#[test]
fn clipboard_text_ending_in_a_newline_is_still_pasted_as_lines() {
    for (keys, expected) in [
        ("p", "one two\nXX\n"),
        ("wviwp", "one \nXX\n\n"),
        ("wviw\"+gp", "one \nXX\n\n"),
    ] {
        let mut editor = editor_with("one two\n");
        copy_elsewhere(&mut editor, "XX\n");

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().content(), expected, "{keys}");
    }
}

#[test]
fn text_yanked_through_the_line_break_stays_characterwise() {
    let mut editor = editor_with("ab\none two\n");

    feed(&mut editor, "v$yj0wviwp");

    assert_eq!(editor.buffer().content(), "ab\none ab\n\n");
}

#[test]
fn a_block_with_an_empty_last_row_is_not_put_over_a_block_as_lines() {
    for copy in ["y", "d", "c<Esc>"] {
        let mut editor = editor_with("abc\nx\nmnop\nqrst\n");
        feed(&mut editor, "l<C-v>j");
        feed(&mut editor, copy);
        let before = editor.buffer().content().lines().count();

        feed(&mut editor, "2jgg2j0<C-v>jp");

        assert_eq!(editor.buffer().content().lines().count(), before, "{copy}");
    }
}

#[test]
fn visual_gp_on_a_read_only_buffer_changes_nothing() {
    let mut editor = editor_with("");
    editor.open_virtual_read_only_buffer("report", "one two\n", None);

    feed(&mut editor, "yiwwviwgp");

    assert_eq!(editor.buffer().content(), "one two\n");
    assert_eq!(editor.mode, Mode::Normal);
    assert!(!editor.input_state.has_pending_sequence());
}

#[test]
fn a_register_named_before_an_unused_prefix_is_dropped() {
    let mut editor = editor_with("one two\n");
    feed(&mut editor, "\"ayiwwyiw0");

    feed(&mut editor, "viw\"ag<Esc>p");

    assert_eq!(editor.buffer().content(), "two two\n");
}

#[test]
fn bracketed_paste_over_a_block_still_fills_short_lines() {
    let mut editor = editor_with("abcd\ne\nfghi\n");
    feed(&mut editor, "ll<C-v>2j");

    editor.paste_text("Z");

    assert_eq!(editor.buffer().content(), "abZd\neZ\nfgZi\n");
}
