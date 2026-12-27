//! `Backwards range given, OK to swap (y/n)?`, where the oracle cannot look:
//! the question on the screen and what waits behind it.

use super::{handle_key, render_editor_to_string};
use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;

const QUESTION: &str = "Backwards range given, OK to swap (y/n)?";
const TEXT: &str = "a1\nb2\nc3\nd4\n";

fn editor() -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.replace_buffer_content(TEXT);
    editor
}

fn keys(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn asks(editor: &Editor) -> bool {
    render_editor_to_string(editor).contains(QUESTION)
}

#[test]
fn the_question_stays_until_it_is_answered() {
    let mut editor = editor();

    keys(&mut editor, ":3,1d<CR>");
    assert!(asks(&editor));
    keys(&mut editor, "xq <CR>");
    assert!(asks(&editor));
    assert_eq!(editor.buffer().content(), TEXT);

    keys(&mut editor, "y");
    assert!(!asks(&editor));
    assert_eq!(editor.buffer().content(), "d4\n");
}

#[test]
fn a_refusal_takes_the_question_away() {
    for answer in ["n", "<Esc>", "<C-c>"] {
        let mut editor = editor();

        keys(&mut editor, ":3,1d<CR>");
        keys(&mut editor, answer);

        assert!(!asks(&editor), "{answer}");
        assert_eq!(editor.buffer().content(), TEXT, "{answer}");
    }
}

#[test]
fn a_change_of_text_while_it_waits_gives_the_command_up() {
    let mut editor = editor();

    keys(&mut editor, ":3,1d<CR>");
    editor.replace_buffer_content("other\n");
    keys(&mut editor, "y");

    assert!(!asks(&editor));
    assert_eq!(editor.buffer().content(), "other\n");
}

#[test]
fn a_global_command_fails_instead_of_asking() {
    let mut editor = editor();

    keys(&mut editor, ":g/a1/3,1d<CR>");

    assert!(!asks(&editor));
    assert_eq!(
        editor.status_message.as_deref(),
        Some("E493: Backwards range given")
    );
}
