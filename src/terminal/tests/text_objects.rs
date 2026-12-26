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
        ("a\nb\n\nc\n", "ysip)", "(\na\nb\n)\n\nc\n"),
        (
            "  a\n    b  \n\nc\n",
            "ysip)",
            "  (\n  a\n    b  \n  )\n\nc\n",
        ),
        (
            "    alpha one\n  beta two\ngamma\n",
            "ysj)",
            "    (\n    alpha one\n  beta two\n    )\ngamma\n",
        ),
        ("  a\n    b\nc\n", "jysk(", "  (\n  a\n    b\n  )\nc\n"),
        ("a\n  b\n  c\n", "ys2j]", "[\na\n  b\n  c\n]\n"),
        ("a\n b\nc\n", "jysG{", "a\n {\n b\nc\n }\n"),
        ("a\n\n", "ysj)", "(\na\n)\n"),
        ("a\nb\n\nc\n", "ysap)", "(\na\nb\n)\nc\n"),
        ("a\n  \nc\n", "ysj\"", "\"\na\n  \"\nc\n"),
        ("\na\nb\n", "ysj)", "(\na\n)\nb\n"),
        ("a\nb\n\nc\n", "ys})", "(\na\nb\n)\n\nc\n"),
        ("  a b  \nc\n", "$yss)", "  (a b)  \nc\n"),
        ("  a\n  b\nc\n", "2yss\"", "  \"a\n  b\"\nc\n"),
        ("\nc\n", "yss)", "()\nc\n"),
        ("a\nb\nc\nd\n", "ysj)4j.", "(\na\nb\n)\n(\nc\nd\n)\n"),
        ("a\nb\n", "ysj)u", "a\nb\n"),
    ] {
        let editor = after(text, keys);

        assert_eq!(editor.buffer().content(), expected, "{keys}");
    }
}

#[test]
fn surround_over_lines_leaves_the_cursor_on_the_opening_line_and_the_register() {
    let editor = after("x\n    a\n    b\n", "yyjysj)");

    assert_eq!(editor.buffer().content(), "x\n    (\n    a\n    b\n    )\n");
    assert_eq!((editor.cursor.line, editor.cursor.col), (1, 0));
    let mut editor = editor;
    for key in parse_key_sequence("p").unwrap() {
        handle_key(&mut editor, key);
    }
    assert_eq!(editor.buffer().line(2).unwrap().to_string(), "x\n");
}

#[test]
fn surround_over_lines_indents_them_where_the_language_has_brackets() {
    for (path, expected, col) in [
        (
            "a.rs",
            "fn f() {\n    {\n        a();\n        b();\n    }\n}\n",
            4,
        ),
        ("a.py", "fn f() {\n    {\n    a();\n    b();\n    }\n}\n", 0),
    ] {
        let mut editor = Editor::default();
        editor.set_size(80, 24);
        editor.replace_buffer_content("fn f() {\n    a();\n    b();\n}\n");
        editor
            .syntax
            .set_language_from_path(std::path::Path::new(path));
        for key in parse_key_sequence("jysj{").unwrap() {
            handle_key(&mut editor, key);
        }

        assert_eq!(editor.buffer().content(), expected, "{path}");
        assert_eq!((editor.cursor.line, editor.cursor.col), (1, col), "{path}");
        for key in parse_key_sequence("u").unwrap() {
            handle_key(&mut editor, key);
        }
        assert_eq!(
            editor.buffer().content(),
            "fn f() {\n    a();\n    b();\n}\n",
            "{path}"
        );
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
            "// a\n//\n// b\n//\nc\n",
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

#[test]
fn ctrl_c_and_esc_cancel_a_surround_instead_of_naming_it() {
    for start in ["wvllS", "wVS", "wysiw", "wcs(", "wds"] {
        for cancel in ["<C-c>", "<Esc>", "<C-[>"] {
            let keys = format!("{start}{cancel}");

            let editor = after("a (bc) d\n", &keys);

            assert_eq!(editor.buffer().content(), "a (bc) d\n", "{keys}");
        }
    }
}
