//! `gq`, `gw` and joins of comments where the oracle cannot go: file types,
//! `\r\n` endings, a missing final newline, narrow panes, 'noautoindent' and
//! read-only buffers.
//! The 'noautoindent' contents are what Neovim writes for the same text.

use super::handle_key;
use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use std::path::Path;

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

fn words(count: usize) -> String {
    vec!["word"; count].join(" ")
}

#[test]
fn comments_of_the_file_type_are_reflowed_as_comments() {
    let cases = [
        ("a.lua", "-- aa\n-- bb\n", "-- aa bb\n"),
        ("a.lua", "--- aa\n--- bb\n", "--- aa bb\n"),
        ("a.sql", "  -- aa\n  -- bb\n", "  -- aa bb\n"),
        ("a.rs", "/// aa\n/// bb\n", "/// aa bb\n"),
        ("a.rs", "//! aa\n//! bb\n", "//! aa bb\n"),
        ("a.py", "# aa\n# bb\n", "# aa bb\n"),
        ("a.clj", "; aa\n; bb\n", "; aa bb\n"),
        ("a.c", "/// aa\n/// bb\n", "/// aa bb\n"),
    ];
    for (path, text, expected) in cases {
        let mut editor = editor_with(text);
        editor.buffer_mut().path = Some(path.into());
        editor.syntax.set_language_from_path(Path::new(path));
        feed(&mut editor, "gqG");
        assert_eq!(editor.buffer().content(), expected, "{path}: {text:?}");
    }
}

#[test]
fn a_join_takes_off_the_comment_leaders_of_the_file_type() {
    let cases = [
        ("a.lua", "-- aa\n-- bb\n", "-- aa bb\n"),
        ("a.sql", "  -- aa\n  -- bb\n", "  -- aa bb\n"),
        ("a.rs", "/// aa\n/// bb\n", "/// aa bb\n"),
        ("a.rs", "//! aa\n//! bb\n", "//! aa bb\n"),
        ("a.py", "# aa\n# bb\n", "# aa bb\n"),
        ("a.clj", "; aa\n; bb\n", "; aa bb\n"),
        ("a.c", "int x; // aa\n// bb\n", "int x; // aa bb\n"),
    ];
    for (path, text, expected) in cases {
        let mut editor = editor_with(text);
        editor.buffer_mut().path = Some(path.into());
        editor.syntax.set_language_from_path(Path::new(path));
        feed(&mut editor, "J");
        assert_eq!(editor.buffer().content(), expected, "{path}: {text:?}");
    }
}

#[test]
fn a_long_lua_comment_repeats_its_leader() {
    let mut editor = editor_with(&format!("-- {}\n", words(20)));
    editor.buffer_mut().path = Some("a.lua".into());

    feed(&mut editor, "gqq");

    assert_eq!(
        editor.buffer().content(),
        format!("-- {}\n-- {}\n", words(15), words(5))
    );
}

#[test]
fn crlf_endings_are_kept_and_undone() {
    let mut editor = editor_with("aa\r\nbb\r\n\r\ncc\r\n");

    feed(&mut editor, "gqG");
    assert_eq!(editor.buffer().file_text(), "aa bb\r\n\r\ncc\r\n");

    feed(&mut editor, "u");
    assert_eq!(editor.buffer().file_text(), "aa\r\nbb\r\n\r\ncc\r\n");
}

#[test]
fn the_width_follows_the_pane() {
    let mut editor = editor_with(&format!("{}\n", words(10)));
    editor.set_size(31, 24);

    feed(&mut editor, "gqq");

    assert_eq!(
        editor.buffer().content(),
        format!("{}\n{}\n", words(6), words(4))
    );
}

#[test]
fn a_wide_window_still_breaks_at_79_columns() {
    let mut editor = editor_with(&format!("{}\n", words(20)));
    editor.set_size(200, 24);

    feed(&mut editor, "gqq");

    assert_eq!(
        editor.buffer().content(),
        format!("{}\n{}\n", words(16), words(4))
    );
}

#[test]
fn without_autoindent_new_lines_start_at_the_margin() {
    let cases = [
        (
            format!("    {}\n", "word ".repeat(20)),
            "gqq",
            format!("    {}\n{} \n", words(15), words(5)),
        ),
        (
            format!("    /* {w}\n     * {w}*/ {w}\n", w = "word ".repeat(20)),
            "gqG",
            format!(
                "    /* {}\n * {}\n * {} */ {}\n{}\nword \n",
                words(14),
                words(15),
                words(11),
                words(3),
                words(16),
            ),
        ),
    ];
    for (text, keys, expected) in cases {
        let mut editor = editor_with(&text);
        editor.settings.editor.auto_indent = false;
        feed(&mut editor, keys);
        assert_eq!(editor.buffer().content(), expected, "{text:?}");
    }
}

#[test]
fn a_read_only_buffer_is_left_alone() {
    let mut editor = editor_with("");
    editor.open_macros_view();
    let before = editor.buffer().content();

    feed(&mut editor, "gqG");

    assert_eq!(editor.buffer().content(), before);
}
