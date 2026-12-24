//! What the oracle cannot check about Visual mode's two-key commands: windows,
//! other files, recording, the open search prompt and user mappings. The
//! window and Ctrl-C behavior was measured in Neovim 0.11.6.

use super::{handle_key, unique_temp_dir};
use crate::config::{KeymapEntry, Settings};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use std::path::PathBuf;

const TEXT: &str = "alpha beta\nsecond line\nthird line\nfourth\n";

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_with(settings: Settings, text: &str) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor
}

fn editor() -> Editor {
    editor_with(Settings::default(), TEXT)
}

fn after(keys: &str) -> Editor {
    let mut editor = editor();
    feed(&mut editor, keys);
    editor
}

fn fixture(name: &str, content: &str) -> (PathBuf, PathBuf) {
    let dir = unique_temp_dir("nevi_visual_keys");
    std::fs::create_dir_all(&dir).expect("create fixture directory");
    let path = dir.join(name);
    std::fs::write(&path, content).expect("write fixture");
    (dir, path)
}

fn selection(editor: &Editor) -> ((usize, usize), (usize, usize)) {
    (
        (editor.visual.anchor_line, editor.visual.anchor_col),
        (editor.cursor.line, editor.cursor.col),
    )
}

#[test]
fn window_navigation_to_the_same_buffer_takes_the_selection_along() {
    for keys in [
        "<C-w>w", "<C-w>W", "<C-w>h", "<C-w>l", "<C-w>t", "<C-w>b", "<C-w>x", "<C-w>H", "<C-w>J",
    ] {
        let mut editor = after("<C-w>vjj<C-w>wwvl");
        let before = selection(&editor);

        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Visual, "{keys}");
        assert_eq!(selection(&editor), before, "{keys}");
        assert_eq!(
            editor.panes()[editor.active_pane_idx()].cursor,
            editor.cursor
        );
    }
}

#[test]
fn window_navigation_to_another_buffer_ends_visual_mode() {
    let (dir, path) = fixture("other.txt", "x\n");
    let mut editor = editor();
    editor.vsplit(Some(path)).expect("split");
    feed(&mut editor, "<C-w>wjwv3l");
    let before = selection(&editor);

    feed(&mut editor, "<C-w>w");

    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(editor.buffer().content(), "x\n");
    assert_eq!((editor.cursor.line, editor.cursor.col), (0, 0));
    feed(&mut editor, "<C-w>wgv");
    assert_eq!(selection(&editor), before);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn splitting_closing_and_rotating_windows_leave_visual_mode_first() {
    for (keys, panes) in [
        ("<C-w>s", 3),
        ("<C-w>v", 3),
        ("<C-w>n", 3),
        ("<C-w>q", 1),
        ("<C-w>c", 1),
        ("<C-w>o", 1),
        ("<C-w>r", 2),
        ("<C-w>R", 2),
    ] {
        let mut editor = after("<C-w>vwvl");

        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Normal, "{keys}");
        assert_eq!(editor.panes().len(), panes, "{keys}");
    }
}

#[test]
fn resizing_windows_and_unknown_window_keys_keep_the_selection() {
    for keys in [
        "<C-w>=",
        "<C-w>+",
        "<C-w>-",
        "<C-w><lt>",
        "<C-w>>",
        "<C-w>_",
        "<C-w>|",
        "<C-w>y",
        "<C-w><Esc>",
    ] {
        let mut editor = after("<C-w>vwvl");
        let before = selection(&editor);

        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Visual, "{keys}");
        assert_eq!(selection(&editor), before, "{keys}");
        assert_eq!(editor.buffer().content(), TEXT, "{keys}");
    }
}

#[test]
fn a_mark_in_another_file_is_reached_from_normal_mode() {
    let (dir, path) = fixture("marked.txt", "one\n  two\n");
    let (other_dir, other) = fixture("start.txt", TEXT);
    let mut editor = editor();
    editor.open_file(path).expect("open");
    feed(&mut editor, "jmA");

    for keys in ["'A", "`A"] {
        editor.open_file(other.clone()).expect("open");
        feed(&mut editor, "kklvl");

        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Normal, "{keys}");
        assert_eq!(editor.buffer().content(), "one\n  two\n", "{keys}");
        assert_eq!(editor.cursor.line, 1, "{keys}");
    }
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(other_dir);
}

#[test]
fn recording_stops_in_the_mode_it_is_in_and_not_on_a_target_q() {
    for (keys, recorded) in [
        ("vqallq", "ll"),
        ("qavllq", "vll"),
        ("vqall<Esc>q", "ll<Esc>"),
        ("vqafqq", "fq"),
        ("vqatqq", "tq"),
        ("qafqq", "fq"),
        ("qadtqq", "dtq"),
        ("qarqq", "rq"),
        ("qaf<Esc>q", "f<Esc>"),
    ] {
        let editor = after(keys);

        assert!(!editor.macros.is_recording(), "{keys}");
        assert_eq!(
            editor.macros.get_macro('a'),
            Some(&parse_key_sequence(recorded).unwrap()),
            "{keys}"
        );
    }
}

#[test]
fn ex_command_repeat_and_unknown_macro_registers_keep_the_selection() {
    for keys in ["@:", "@@", "@1", "@<Esc>"] {
        let mut editor = after(":1<CR>wvl");
        let before = selection(&editor);

        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Visual, "{keys}");
        assert_eq!(selection(&editor), before, "{keys}");
    }
}

#[test]
fn ctrl_c_cancels_a_prefix_and_only_some_end_visual_mode() {
    for (prefix, mode) in [
        ("g", Mode::Normal),
        ("[", Mode::Normal),
        ("]", Mode::Normal),
        ("<C-w>", Mode::Normal),
        ("z", Mode::Visual),
        ("Z", Mode::Visual),
        ("m", Mode::Visual),
        ("'", Mode::Visual),
        ("`", Mode::Visual),
        ("q", Mode::Visual),
        ("@", Mode::Visual),
    ] {
        for start in ["v", "V", "<C-v>"] {
            let mut editor = after(&format!("w{start}{prefix}<C-c>"));

            assert_eq!(editor.mode.is_visual(), mode.is_visual(), "{start}{prefix}");
            assert!(
                !editor.input_state.has_pending_sequence(),
                "{start}{prefix}"
            );
            assert_eq!(editor.buffer().content(), TEXT, "{start}{prefix}");
            feed(&mut editor, "<Esc>");
        }
    }
}

#[test]
fn escape_cancels_a_prefix_and_keeps_the_selection() {
    for prefix in ["g", "z", "Z", "[", "]", "<C-w>", "m", "'", "`", "q", "@"] {
        for cancel in ["<Esc>", "<C-[>"] {
            let mut editor = after(&format!("wvl{prefix}{cancel}"));

            assert_eq!(editor.mode, Mode::Visual, "{prefix}{cancel}");
            assert_eq!(selection(&editor), ((0, 6), (0, 7)), "{prefix}{cancel}");
            assert!(!editor.input_state.has_pending_sequence());
            feed(&mut editor, "d");
            assert!(editor.buffer().content().starts_with("alpha ta\n"));
        }
    }
}

#[test]
fn ctrl_c_and_ctrl_bracket_cancel_replace_without_replacing() {
    let editor = after("vlr<C-c>");
    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(editor.buffer().content(), TEXT);

    let editor = after("vlr<C-[>");
    assert_eq!(editor.mode, Mode::Visual);
    assert_eq!(editor.buffer().content(), TEXT);
}

#[test]
fn sideways_scroll_commands_keep_visual_mode() {
    for keys in ["zl", "zh", "zL", "zH", "zs", "ze", "3zl"] {
        let mut editor = after("wvl");

        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Visual, "{keys}");
        assert!(!editor.input_state.has_pending_sequence(), "{keys}");
    }
}

#[test]
fn the_selection_stays_while_the_search_prompt_is_open() {
    for (start, kind) in [
        ("v", Mode::Visual),
        ("V", Mode::VisualLine),
        ("<C-v>", Mode::VisualBlock),
    ] {
        let mut editor = after(&format!("w{start}/line"));

        assert_eq!(editor.mode, Mode::Search, "{start}");
        assert_eq!(*editor.selection_mode(), kind, "{start}");
        let (first, _, last, _) = editor.get_visual_range();
        assert_eq!((first, last), (0, 1), "{start}");

        feed(&mut editor, "<CR>");
        assert_eq!(editor.mode, kind, "{start}");
        feed(&mut editor, "<Esc>");
        assert_eq!(*editor.selection_mode(), Mode::Normal, "{start}");
    }
}

#[test]
fn cancelling_a_search_from_visual_mode_restores_the_selection() {
    for cancel in ["<Esc>", "<C-c>", "<C-[>", "<BS><BS><BS><BS><BS>"] {
        let editor = after(&format!("wvl/line{cancel}"));

        assert_eq!(editor.mode, Mode::Visual, "{cancel}");
        assert_eq!(selection(&editor), ((0, 6), (0, 7)), "{cancel}");
    }
}

#[test]
fn a_search_from_normal_mode_after_one_from_visual_stays_normal() {
    let editor = after("v/line<CR><Esc>/third<CR>");

    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn a_click_does_not_move_the_selection_under_the_search_prompt() {
    let mut editor = after("wv/second");
    let cursor = editor.cursor;

    editor.click_at(0, 6, 3);

    assert_eq!(editor.cursor, cursor);
    assert_eq!(editor.mode, Mode::Search);
}

#[test]
fn pasting_into_the_prompt_extends_the_selection() {
    let mut editor = after("v/");

    editor.paste_text("third");

    assert_eq!(*editor.selection_mode(), Mode::Visual);
    assert_eq!(editor.cursor.line, 2);
}

#[test]
fn visual_mappings_win_over_the_builtin_prefixes() {
    let mut settings = Settings::default();
    for (from, to) in [("m", "d"), ("q", "l"), ("z", "/line<CR>d")] {
        settings.keymap.visual.push(KeymapEntry {
            from: from.to_string(),
            to: to.to_string(),
        });
    }

    let mut editor = editor_with(settings.clone(), TEXT);
    feed(&mut editor, "vm");
    assert!(editor.buffer().content().starts_with("lpha beta\n"));

    // A mapped `q` is not the end of a recording.
    let mut editor = editor_with(settings.clone(), TEXT);
    feed(&mut editor, "qavqq");
    assert!(editor.macros.is_recording());
    assert_eq!(selection(&editor), ((0, 0), (0, 2)));

    // The keys of a mapping run on through the search prompt.
    let mut editor = editor_with(settings, TEXT);
    feed(&mut editor, "vz");
    assert_eq!(editor.mode, Mode::Normal);
    assert!(editor.buffer().content().starts_with("ine\n"));
}

#[test]
fn method_motions_extend_the_selection() {
    let (dir, path) = fixture(
        "methods.rs",
        "fn a() {\n    one();\n}\n\nfn b() {\n    two();\n}\n",
    );
    for (keys, end) in [
        ("jv]m", (4, 0)),
        ("jv[m", (0, 0)),
        ("jv]M", (2, 0)),
        ("v2]M", (6, 0)),
        ("5Gv[M", (2, 0)),
    ] {
        let mut editor = editor();
        editor.open_file(path.clone()).expect("open");

        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Visual, "{keys}");
        assert_eq!((editor.cursor.line, editor.cursor.col), end, "{keys}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
