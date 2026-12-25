use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use crate::terminal::handle_key;

/// Vim strips the carriage returns of a CRLF file, so motions and operators
/// must not see one.
fn crlf_editor(keys: &str) -> Editor {
    let mut editor = Editor::default();
    editor.replace_buffer_content("one two\r\nsix\r\n\r\nten\r\n");
    for key in parse_key_sequence(keys).expect("parse keys") {
        handle_key(&mut editor, key);
    }
    editor
}

#[test]
fn word_and_paragraph_motions_ignore_carriage_returns() {
    for (keys, cursor) in [
        ("we", (0, 6)),
        ("2w", (1, 0)),
        ("3w", (2, 0)),
        ("9w", (3, 2)),
        ("}", (2, 0)),
        ("2}", (3, 2)),
        (")", (2, 0)),
    ] {
        let editor = crlf_editor(keys);
        assert_eq!((editor.cursor.line, editor.cursor.col), cursor, "{keys}");
    }
}

#[test]
fn delete_word_on_the_last_word_keeps_the_crlf_line_break() {
    let editor = crlf_editor("wdw");

    assert_eq!(editor.buffer().content(), "one \r\nsix\r\n\r\nten\r\n");
}
