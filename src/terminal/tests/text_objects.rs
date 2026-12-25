//! Text objects where the oracle cannot look: surround, which Neovim does not
//! have, operators whose result depends on 'shiftwidth' or comment settings,
//! and a failed selection, which makes Neovim drop the rest of the keys.

use super::handle_key;
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;

fn after(text: &str, keys: &str) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(&mut editor, key);
    }
    editor
}

#[test]
fn surround_takes_counts_and_every_text_object() {
    for (text, keys, expected) in [
        ("one two three\n", "ysaw)", "(one) two three\n"),
        ("one two three\n", "ys3iw)", "(one two) three\n"),
        ("one two three\n", "ys2aw]", "[one two] three\n"),
        ("one two three\n", "2ysaw)", "(one two) three\n"),
        ("say \"hi\" now\n", "ysa\"]", "say [\"hi\"] now\n"),
        ("(ab) c\n", "lysi(}", "({ab}) c\n"),
        ("a\nb\n\nc\n", "ysip)", "(a\nb)\n\nc\n"),
    ] {
        let editor = after(text, keys);

        assert_eq!(editor.buffer().content(), expected, "{keys}");
    }
}

#[test]
fn a_count_reaches_indent_and_comment_over_text_objects() {
    let text = "a\n\nb\n\nc\n";
    assert_eq!(
        after(text, ">2ap").buffer().content(),
        "    a\n\n    b\n\nc\n"
    );
    for keys in ["gc2ap", "2gcap"] {
        assert_eq!(
            after(text, keys).buffer().content(),
            "// a\n\n// b\n\nc\n",
            "{keys}"
        );
    }
}

#[test]
fn a_visual_text_object_that_is_not_there_keeps_the_selection() {
    for keys in ["vli(", "vlit", "vl2i\""] {
        let editor = after("abcdef\n", keys);

        assert_eq!(editor.mode, Mode::Visual, "{keys}");
        assert_eq!(
            (editor.visual.anchor_col, editor.cursor.col),
            (0, 1),
            "{keys}"
        );
    }
}
