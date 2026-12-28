//! `gy` in Visual mode: a reference to the selection on the system clipboard,
//! for pasting into an AI prompt.

use std::path::PathBuf;

use super::handle_key;
use crate::config::Settings;
use crate::editor::{Editor, Mode, RegisterContent};
use crate::input::key_notation::parse_key_sequence;

const TEXT: &str = "fn main() {\n    let one = 1;\n    let two = 2;\n}\n";

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn source_path(name: &str) -> PathBuf {
    std::path::absolute(std::env::temp_dir().join("nevi_ai_reference").join(name)).unwrap()
}

fn editor_on(name: &str, text: &str) -> Editor {
    let mut editor = Editor::new(Settings::default());
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor.set_buffer_path(source_path(name));
    editor.buffer_mut().dirty = false;
    editor
}

fn after(keys: &str) -> Editor {
    let mut editor = editor_on("main.rs", TEXT);
    feed(&mut editor, keys);
    editor
}

fn clipboard(editor: &mut Editor) -> String {
    editor
        .registers
        .get_clipboard()
        .map(|content| content.as_str().to_string())
        .unwrap_or_default()
}

fn register(editor: &Editor, name: Option<char>) -> Option<&str> {
    editor.registers.get(name).map(RegisterContent::as_str)
}

fn reference(name: &str, lines: &str, language: &str, selected: &str) -> String {
    format!(
        "{}:{lines}\n```{language}\n{selected}```\n",
        source_path(name).display()
    )
}

#[test]
fn gy_copies_the_selection_with_its_path_lines_and_language() {
    for (keys, lines, selected) in [
        ("wvegy", "1", "main\n"),
        ("jwvjegy", "2-3", "let one = 1;\n    let\n"),
        ("jVgy", "2", "    let one = 1;\n"),
        ("jVjgy", "2-3", "    let one = 1;\n    let two = 2;\n"),
        ("j4l<C-v>jllgy", "2-3", "let\nlet\n"),
        ("j4l<C-v>j$gy", "2-3", "let one = 1;\nlet two = 2;\n"),
        ("jv$gy", "2", "    let one = 1;\n"),
        ("jv$jgy", "2-3", "    let one = 1;\n    let two = 2;\n"),
    ] {
        let mut editor = after(keys);

        assert_eq!(
            clipboard(&mut editor),
            reference("main.rs", lines, "rust", selected),
            "{keys}"
        );
        assert_eq!(editor.mode, Mode::Normal, "{keys}");
        assert_eq!(
            editor.status_message.as_deref(),
            Some(format!("Copied main.rs:{lines}").as_str()),
            "{keys}"
        );
    }
}

#[test]
fn gy_line_numbers_agree_with_the_text_up_to_an_empty_last_line() {
    for (keys, lines, selected) in [
        ("vGgy", "1-2", "alpha\nbeta\n"),
        ("VGgy", "1-3", "alpha\nbeta\n\n"),
    ] {
        let mut editor = editor_on("notes.txt", "alpha\nbeta\n\n");

        feed(&mut editor, keys);

        assert_eq!(
            clipboard(&mut editor),
            reference("notes.txt", lines, "", selected),
            "{keys}"
        );
    }

    let mut editor = editor_on("notes.txt", "alpha\nbeta\n\n");
    feed(&mut editor, "Gvgy");
    assert_eq!(clipboard(&mut editor), reference("notes.txt", "3", "", ""));
}

#[test]
fn gy_fence_is_longer_than_any_backtick_run_in_the_selection() {
    for (text, fence) in [
        ("a `b` ``c``\n", "```"),
        ("```\n", "````"),
        ("x ````` y ```\n", "``````"),
    ] {
        let mut editor = editor_on("notes.txt", text);

        feed(&mut editor, "Vgy");

        assert_eq!(
            clipboard(&mut editor),
            format!(
                "{}:1\n{fence}\n{text}{fence}\n",
                source_path("notes.txt").display()
            ),
            "{text:?}"
        );
    }
}

#[test]
fn gy_takes_wide_characters_whole() {
    let mut editor = editor_on("notes.txt", "中文內容\n");

    feed(&mut editor, "lvlgy");

    assert_eq!(
        clipboard(&mut editor),
        reference("notes.txt", "1", "", "文內\n")
    );
}

#[test]
fn gy_says_when_the_buffer_has_unsaved_changes() {
    let mut editor = editor_on("main.rs", TEXT);
    editor.buffer_mut().dirty = true;

    feed(&mut editor, "Vjgy");

    assert_eq!(
        editor.status_message.as_deref(),
        Some("Copied main.rs:1-2 (unsaved changes)")
    );
}

#[test]
fn gy_leaves_the_cursor_at_the_start_and_gv_reselects() {
    for (keys, mode, cursor, anchor) in [
        ("jj6lvk2hgy", Mode::Visual, (1, 4), (2, 6)),
        ("jj6lVkgy", Mode::VisualLine, (1, 6), (2, 6)),
        ("jj6l<C-v>k2hgy", Mode::VisualBlock, (1, 4), (2, 6)),
    ] {
        let mut editor = after(keys);

        assert_eq!((editor.cursor.line, editor.cursor.col), cursor, "{keys}");
        let first = clipboard(&mut editor);

        feed(&mut editor, "gv");

        assert_eq!(editor.mode, mode, "{keys}");
        assert_eq!(
            (editor.visual.anchor_line, editor.visual.anchor_col),
            anchor,
            "{keys}"
        );
        feed(&mut editor, "gy");
        assert_eq!(clipboard(&mut editor), first, "{keys}");
    }
}

#[test]
fn gy_leaves_the_cursor_where_y_would() {
    for keys in ["jj6lvk2h", "jj6lVk", "j6lVj", "jj6l<C-v>k2h", "j4l<C-v>j$"] {
        let yanked = after(&format!("{keys}y"));
        let referenced = after(&format!("{keys}gy"));

        assert_eq!(
            (referenced.cursor.line, referenced.cursor.col),
            (yanked.cursor.line, yanked.cursor.col),
            "{keys}"
        );
    }
}

#[test]
fn gy_writes_only_the_system_clipboard() {
    let mut editor = after("\"ayyjyy");
    let unnamed = register(&editor, None).map(str::to_string);

    feed(&mut editor, "kVgy");

    let copied = clipboard(&mut editor);
    assert_eq!(copied, reference("main.rs", "1", "rust", "fn main() {\n"));
    assert_eq!(register(&editor, None).map(str::to_string), unnamed);
    assert_eq!(register(&editor, Some('0')), Some("    let one = 1;\n"));
    assert_eq!(register(&editor, Some('a')), Some("fn main() {\n"));

    feed(&mut editor, "G'[");
    assert_eq!(editor.cursor.line, 1);
    feed(&mut editor, "G']");
    assert_eq!(editor.cursor.line, 1);

    feed(&mut editor, "G\"0p");
    assert_eq!(
        editor.buffer().line(4).unwrap().to_string(),
        "    let one = 1;\n"
    );
    feed(&mut editor, "Gp");
    assert_eq!(
        editor.buffer().line(5).unwrap().to_string(),
        format!("{}:1\n", source_path("main.rs").display())
    );
}

#[test]
fn gy_drops_a_count_and_a_register() {
    let mut editor = after("v3gy");
    assert_eq!(
        clipboard(&mut editor),
        reference("main.rs", "1", "rust", "f\n")
    );
    feed(&mut editor, "j");
    assert_eq!(editor.cursor.line, 1);

    let mut editor = after("v\"agy");
    assert_eq!(register(&editor, Some('a')), None);
    feed(&mut editor, "yy");
    assert_eq!(register(&editor, Some('a')), None);
    assert_eq!(register(&editor, Some('0')), Some("fn main() {\n"));
}

#[test]
fn gy_does_not_change_what_dot_repeats() {
    let mut editor = after("xjVgy.");

    assert_eq!(editor.buffer().line(0).unwrap().to_string(), "n main() {\n");
    assert_eq!(
        editor.buffer().line(1).unwrap().to_string(),
        "   let one = 1;\n"
    );
    assert_eq!(editor.mode, Mode::Normal);
    feed(&mut editor, "u");
    assert_eq!(
        editor.buffer().line(1).unwrap().to_string(),
        "    let one = 1;\n"
    );
}

#[test]
fn gy_is_not_the_operator_a_counted_v_takes_its_size_from() {
    let editor = after("vlyjVjgygg1v");

    assert_eq!(editor.mode, Mode::Visual);
    assert_eq!((editor.cursor.line, editor.cursor.col), (0, 1));
}

#[test]
fn gy_copies_nothing_without_a_file_path() {
    let mut unnamed = Editor::new(Settings::default());
    unnamed.set_size(80, 24);
    unnamed.replace_buffer_content(TEXT);

    let mut man_page = editor_on("main.rs", TEXT);
    man_page.open_virtual_read_only_buffer("man://printf(1)", "PRINTF(1)\n", None);

    let mut virtual_buffer = editor_on("main.rs", TEXT);
    virtual_buffer.open_virtual_read_only_buffer("[WhySlow]", "timings\n", None);

    for mut editor in [unnamed, man_page, virtual_buffer] {
        feed(&mut editor, "yy");
        let before = clipboard(&mut editor);

        feed(&mut editor, "Vgy");

        assert_eq!(clipboard(&mut editor), before);
        assert_eq!(
            editor.status_message.as_deref(),
            Some("No file path to copy")
        );
        assert_eq!(editor.mode, Mode::Normal);
    }
}

#[test]
fn gy_shows_the_clipboard_error_instead_of_saying_it_copied() {
    let mut editor = editor_on("main.rs", TEXT);
    editor
        .registers
        .fail_clipboard_writes("Clipboard write failed: busy");

    feed(&mut editor, "Vgy");

    assert_eq!(
        editor.status_message.as_deref(),
        Some("Clipboard write failed: busy")
    );
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn gy_in_normal_mode_does_nothing() {
    let mut editor = after("yy");
    let before = clipboard(&mut editor);

    feed(&mut editor, "gy");

    assert_eq!(clipboard(&mut editor), before);
    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(editor.buffer().content(), TEXT);
    feed(&mut editor, "j");
    assert_eq!(editor.cursor.line, 1);
}
