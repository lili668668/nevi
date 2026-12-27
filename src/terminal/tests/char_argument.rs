//! Tab, Enter and control keys as the character of `f`, `t` and `r`, where
//! the oracle cannot go: mappings, rendering, saving, CRLF files and keys that
//! Nevi does not support as a character.

use super::{handle_key, render_editor_to_string, screen_row_text};
use crate::config::{KeymapEntry, Settings};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_with_settings(settings: Settings, text: &str) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor
}

fn editor_with(text: &str) -> Editor {
    editor_with_settings(Settings::default(), text)
}

#[test]
fn normal_mappings_do_not_take_the_character_of_find_or_replace() {
    let mut settings = Settings::default();
    for from in ["<Tab>", "<CR>", "x"] {
        settings.keymap.normal.push(KeymapEntry {
            from: from.to_string(),
            to: "dd".to_string(),
        });
    }
    let mut editor = editor_with_settings(settings, "ab\tcxd\nkeep\n");

    feed(&mut editor, "f<Tab>");
    assert_eq!(editor.cursor.col, 2);
    feed(&mut editor, "0fx");
    assert_eq!(editor.cursor.col, 4);
    feed(&mut editor, "0f<CR>0rx");
    assert_eq!(editor.buffer().content(), "xb\tcxd\nkeep\n");
    feed(&mut editor, "r<Tab>");
    assert_eq!(editor.buffer().content(), "\tb\tcxd\nkeep\n");
}

#[test]
fn carriage_returns_from_visual_replace_draw_as_neovim_shows_them_and_are_saved() {
    let path = std::env::temp_dir().join(format!("nevi-replace-cr-{}.txt", std::process::id()));
    std::fs::write(&path, "abcdef\n").unwrap();
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.open_file(path.clone()).unwrap();

    feed(&mut editor, "vlr<CR>");

    let row = screen_row_text(&render_editor_to_string(&editor), 0);
    assert!(!row.contains('\r'), "{row:?}");
    assert!(row.contains("^M^Mcdef"), "{row:?}");
    editor.buffer_mut().save().unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"\r\rcdef\n");

    let _ = std::fs::remove_file(path);
}

#[test]
fn enter_does_not_find_the_line_endings_of_a_crlf_file() {
    let text = "abcd\r\nefgh\r\n";
    for keys in ["f<CR>", "t<CR>", "df<CR>", "ct<CR>", "vf<CR>"] {
        let mut editor = editor_with(text);

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().file_text(), text, "{keys}");
        assert_eq!((editor.cursor.line, editor.cursor.col), (0, 0), "{keys}");
        assert!(!editor.input_state.has_pending_sequence(), "{keys}");
    }
}

#[test]
fn replace_with_enter_at_the_end_of_a_crlf_line_leaves_no_indent_behind() {
    let mut editor = editor_with("    abc\r\n");

    feed(&mut editor, "0fcr<CR>");

    assert_eq!(editor.buffer().file_text(), "    ab\r\n\r\n");
}

#[test]
fn replace_leaves_the_line_endings_of_a_crlf_file_alone() {
    let text = "\r\nab\r\n";
    for keys in ["r<CR>", "rx", "j3rx", "j3r<CR>"] {
        let mut editor = editor_with(text);

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().file_text(), text, "{keys}");
    }

    // The empty line ends before the block, as it does in Neovim.
    let mut editor = editor_with(text);
    feed(&mut editor, "<C-v>jr<CR>");
    assert_eq!(editor.buffer().file_text(), "\r\n\r\nb\r\n");
}

#[test]
fn enter_finds_a_carriage_return_typed_at_the_end_of_an_lf_line() {
    let mut editor = editor_with("x\nab\r\n");

    feed(&mut editor, "jf<CR>");

    assert_eq!((editor.cursor.line, editor.cursor.col), (1, 2));
}

#[test]
fn ctrl_j_replaces_a_visual_selection_with_nul_characters() {
    let mut editor = editor_with("abc\n");

    feed(&mut editor, "vlr<C-j>");

    assert_eq!(editor.buffer().content(), "\0\0c\n");
}

#[test]
fn replace_is_cancelled_by_keys_it_does_not_take() {
    for keys in ["r<BS>", "r<Del>", "r<Left>", "r<C-v><BS>", "r<C-v>ud800"] {
        let mut editor = editor_with("abc\ndef\n");

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().content(), "abc\ndef\n", "{keys}");
        assert_eq!(editor.mode, Mode::Normal, "{keys}");
        assert!(!editor.input_state.has_pending_sequence(), "{keys}");
    }
}

/// The oracle cannot read a line that holds a NUL.
#[test]
fn a_literal_nul_or_line_feed_code_is_kept_as_a_nul() {
    for keys in ["r<C-v>000", "r<C-v>10<Esc>", "r<C-v><C-j>"] {
        let mut editor = editor_with("abc\n");

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().content(), "\0bc\n", "{keys}");
    }
}

/// Digraphs are not supported, unlike in Neovim.
#[test]
fn replace_with_a_digraph_takes_both_keys_and_fails() {
    for keys in ["r<C-k>a:", "r<C-k><Esc>", "r<C-k>a<Esc>", "vlr<C-k>a:<Esc>"] {
        let mut editor = editor_with("abc\ndef\n");

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().content(), "abc\ndef\n", "{keys}");
        assert_eq!(editor.mode, Mode::Normal, "{keys}");
        assert!(!editor.input_state.has_pending_sequence(), "{keys}");
    }
}

#[test]
fn a_failed_digraph_replace_stops_a_macro() {
    let mut editor = editor_with("abc\ndef\n");

    feed(&mut editor, "qqr<C-k>a:xq@q");

    assert_eq!(editor.buffer().content(), "bc\ndef\n");
}

#[test]
fn a_code_ended_by_q_stops_the_recording() {
    let mut editor = editor_with("abc\n");

    feed(&mut editor, "qqr<C-v>65qx");

    assert!(!editor.macros.is_recording());
    assert_eq!(editor.buffer().content(), "bc\n");
}

#[test]
fn a_code_ended_by_a_key_after_ctrl_o_types_it_in_insert_mode() {
    let mut editor = editor_with("abc\n");

    feed(&mut editor, "i<C-o>r<C-v>65lQ<Esc>");

    assert_eq!(editor.buffer().content(), "lQAbc\n");
}

#[test]
fn tab_after_a_visual_surround_or_object_prompt_runs_nothing() {
    for keys in ["vS<Tab>", "vi<Tab>", "va<Tab>"] {
        let mut editor = editor_with("abc\ndef\n");

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().content(), "abc\ndef\n", "{keys}");
        assert_eq!(editor.mode, Mode::Visual, "{keys}");
        assert_eq!((editor.cursor.line, editor.cursor.col), (0, 0), "{keys}");
        assert!(!editor.input_state.has_pending_sequence(), "{keys}");
    }
}

#[test]
fn replace_with_enter_keeps_the_blanks_without_auto_indent() {
    let mut settings = Settings::default();
    settings.editor.auto_indent = false;
    let mut editor = editor_with_settings(settings, "    ab  cd\n");

    feed(&mut editor, "0fbr<CR>");

    assert_eq!(editor.buffer().content(), "    a\n  cd\n");
    assert_eq!((editor.cursor.line, editor.cursor.col), (1, 0));
}
