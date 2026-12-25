//! `.` after a Visual change where the oracle cannot go: Nevi's own operators,
//! its tab width, paste, mappings and read-only buffers.

use super::handle_key;
use crate::config::{KeymapEntry, Settings};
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
    editor.settings.editor.tab_width = 4;
    editor.replace_buffer_content(text);
    editor
}

#[test]
fn surround_is_repeated_on_a_selection_of_the_same_size() {
    let mut editor = editor_with("foo bar\nbaz qux\n");

    feed(&mut editor, "viwS)j0.");

    assert_eq!(editor.buffer().content(), "(foo) bar\n(baz) qux\n");
}

#[test]
fn comment_toggle_is_repeated_on_as_many_lines() {
    let mut editor = editor_with("abc\ndef\nghi\njkl\nmno\n");

    feed(&mut editor, "Vjgc3G.");

    assert_eq!(
        editor.buffer().content(),
        "// abc\n// def\n// ghi\n// jkl\nmno\n"
    );
}

#[test]
fn tabs_count_the_columns_they_take_on_screen() {
    let mut editor = editor_with("\tabc\nabcdefghij\n");

    feed(&mut editor, "vldj0.");

    assert_eq!(editor.buffer().content(), "bc\nfghij\n");
}

#[test]
fn a_paste_over_a_selection_is_not_repeated() {
    let mut editor = editor_with("abcdef\nabcdef\n");

    feed(&mut editor, "xvl");
    editor.paste_text("ZZ");
    feed(&mut editor, "j0.");

    assert_eq!(editor.buffer().content(), "ZZdef\nbcdef\n");
}

#[test]
fn text_pasted_into_a_visual_change_is_repeated() {
    let mut editor = editor_with("abcdef\nabcdef\n");

    feed(&mut editor, "vlc");
    editor.paste_text("ZZ");
    feed(&mut editor, "<Esc>j0.");

    assert_eq!(editor.buffer().content(), "ZZcdef\nZZcdef\n");
}

#[test]
fn a_mapped_key_is_repeated_through_its_mapping() {
    let mut settings = Settings::default();
    settings.keymap.visual.push(KeymapEntry {
        from: "K".to_string(),
        to: "d".to_string(),
    });
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content("abcdef\nabcdef\n");

    feed(&mut editor, "vlKj0.");

    assert_eq!(editor.buffer().content(), "cdef\ncdef\n");
}

#[test]
fn a_read_only_buffer_refuses_the_whole_repeat() {
    let mut editor = editor_with("abcdef\n");
    feed(&mut editor, "vlcZZ<Esc>0");
    editor.open_virtual_read_only_buffer("preview", "open line\nnext\n", None);

    feed(&mut editor, ".");

    assert_eq!(editor.buffer().content(), "open line\nnext\n");
    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(
        editor.status_message.as_deref(),
        Some("Buffer is read-only")
    );
}

#[test]
fn gv_and_its_marks_stay_on_the_selection_the_user_made() {
    let mut editor = editor_with("abcdef\nabcdef\n");
    feed(&mut editor, "vld");
    let selected = editor.last_visual_selection.clone().unwrap();

    feed(&mut editor, "j03l.");

    let after = editor.last_visual_selection.clone().unwrap();
    assert_eq!(
        (after.anchor_line, after.anchor_col),
        (selected.anchor_line, selected.anchor_col)
    );
    assert_eq!(
        (after.cursor_line, after.cursor_col),
        (selected.cursor_line, selected.cursor_col)
    );
}

#[test]
fn a_smaller_buffer_takes_what_it_can() {
    let changes = [
        "lvld",
        "llvjjd",
        "Vjjd",
        "llvjjcZ<Esc>",
        "Vjc<Esc>",
        "l<C-v>jjld",
        "l<C-v>jj$d",
        "l<C-v>jjlIZ<Esc>",
        "l<C-v>jjlAZ<Esc>",
        "l<C-v>jj$AZ<Esc>",
        "l<C-v>jjlcZ<Esc>",
        "l<C-v>jjlrx",
        "yll<C-v>jjlp",
        "yyVjp",
        "llvjjp",
        "lv$S)",
        "Vjjgc",
        "Vjj>",
        "lvjjJ",
        "lvjj~",
    ];
    for change in changes {
        for text in ["", "a\n", "\n\n", "ab\n\ncd\n"] {
            let mut editor = editor_with("abcdefgh\nabcdefgh\nabcdefgh\nabcdefgh\n");
            feed(&mut editor, change);
            editor.replace_buffer_content(text);

            feed(&mut editor, "..G$.");

            assert_eq!(editor.mode, Mode::Normal, "{change} on {text:?}");
        }
    }
}
