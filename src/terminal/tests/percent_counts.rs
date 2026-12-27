//! What the oracle cannot check: `ys{count}%` is Nevi-native, horizontal
//! scroll is not part of its snapshot, and it compares without file types.

use super::handle_key;
use crate::config::Settings;
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;

const TEXT: &str = "one\ntwo\nthree\nfour\nfive\n";

fn after(text: &str, keys: &str) -> Editor {
    let mut editor = Editor::new(Settings::default());
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(&mut editor, key);
    }
    assert_eq!(editor.mode, Mode::Normal, "keys: {keys}");
    editor
}

#[test]
fn surround_add_takes_a_percent_count_as_its_motion() {
    let editor = after(TEXT, "ys40%)");

    // Lines 1 and 2, the range `ysj` covers.
    assert_eq!(
        editor.buffer().content(),
        after(TEXT, "ysj)").buffer().content()
    );
    assert_ne!(editor.buffer().content(), TEXT);
}

#[test]
fn surround_add_with_a_percent_above_one_hundred_changes_nothing() {
    let editor = after("(ab) c\n", "ys200%]");

    assert_eq!(editor.buffer().content(), "(ab) c\n");
}

#[test]
fn surround_add_with_a_plain_percent_still_covers_the_brackets() {
    let editor = after("(ab) c\n", "ys%]");

    assert_eq!(editor.buffer().content(), "[(ab)] c\n");
}

#[test]
fn jumps_to_the_last_line_keep_a_far_column_on_screen() {
    let text = format!("{}\n", "x".repeat(120)).repeat(40);
    for keys in ["100l100%", "100lvG", "100lv100%"] {
        let mut settings = Settings::default();
        settings.editor.wrap = false;
        let mut editor = Editor::new(settings);
        editor.set_size(80, 24);
        editor.replace_buffer_content(&text);
        for key in parse_key_sequence(keys).unwrap() {
            handle_key(&mut editor, key);
        }

        assert_eq!(editor.cursor.line, 39, "keys: {keys}");
        assert_eq!(editor.cursor.col, 100, "keys: {keys}");
        // 100 is past the first screen, so the view must have moved right.
        assert!(
            editor.h_offset > 0 && editor.h_offset <= 100,
            "keys: {keys}, h_offset: {}",
            editor.h_offset
        );
    }
}

#[test]
fn percent_matches_angle_brackets_only_where_the_file_type_says_so() {
    for (path, expected) in [
        ("a.html", "  c\n"),
        ("a.htm", "  c\n"),
        ("a.md", "  c\n"),
        ("a.php", "  c\n"),
        ("a.rs", "  c\n"),
        ("a.js", "<a> <b> c\n"),
        ("a.tsx", "<a> <b> c\n"),
        ("a.txt", "<a> <b> c\n"),
    ] {
        let mut editor = Editor::new(Settings::default());
        editor.set_size(80, 24);
        editor.replace_buffer_content("<a> <b> c\n");
        editor
            .syntax
            .set_language_from_path(std::path::Path::new(path));
        let keys = if expected == "  c\n" { "d%ld%" } else { "d%" };
        for key in parse_key_sequence(keys).unwrap() {
            handle_key(&mut editor, key);
        }

        assert_eq!(editor.buffer().content(), expected, "{path}");
    }
}
