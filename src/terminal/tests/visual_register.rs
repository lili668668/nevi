//! `"{reg}` in Visual mode where the oracle cannot look: the system clipboard,
//! mappings, the expression prompt, the status line and Ctrl-C, whose
//! behavior was measured in Neovim 0.11.6.

use super::handle_key;
use crate::config::{KeymapEntry, Settings};
use crate::editor::{Editor, Mode, RegisterContent};
use crate::input::key_notation::parse_key_sequence;

const TEXT: &str = "abcdef ghi\nsecond line\n";

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_with(settings: Settings) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content(TEXT);
    editor
}

fn after(keys: &str) -> Editor {
    let mut editor = editor_with(Settings::default());
    feed(&mut editor, keys);
    editor
}

fn register(editor: &Editor, name: Option<char>) -> Option<&str> {
    editor.registers.get(name).map(RegisterContent::as_str)
}

fn clipboard(editor: &mut Editor) -> Option<String> {
    editor
        .registers
        .get_clipboard()
        .map(|content| content.as_str().to_string())
}

#[test]
fn clipboard_registers_take_yanks_and_deletes() {
    for (keys, expected) in [
        ("vl\"+y", "ab"),
        ("vl\"*y", "ab"),
        ("vl\"+d", "ab"),
        ("vl\"*c", "ab"),
        ("vl\"+x", "ab"),
        ("V\"+y", "abcdef ghi\n"),
        ("V\"*d", "abcdef ghi\n"),
        ("<C-v>jl\"+y", "ab\nse"),
        ("<C-v>jl\"+d", "ab\nse"),
    ] {
        let mut editor = after(keys);

        assert_eq!(clipboard(&mut editor).as_deref(), Some(expected), "{keys}");
        assert_eq!(register(&editor, None), Some(expected), "{keys}");
    }
}

#[test]
fn a_put_reads_the_clipboard_register() {
    let mut editor = editor_with(Settings::default());
    editor
        .registers
        .set_clipboard(&RegisterContent::Chars("CLIP".to_string()));

    feed(&mut editor, "vl\"+p");

    assert_eq!(editor.buffer().content(), "CLIPcdef ghi\nsecond line\n");
}

#[test]
fn the_black_hole_leaves_the_clipboard_and_registers_alone() {
    for keys in ["vl\"_d", "vl\"_c", "V\"_y", "<C-v>jl\"_d"] {
        let mut editor = after("yiw");

        feed(&mut editor, keys);

        assert_eq!(clipboard(&mut editor).as_deref(), Some("abcdef"), "{keys}");
        assert_eq!(register(&editor, None), Some("abcdef"), "{keys}");
    }
}

#[test]
fn an_appending_yank_puts_the_whole_register_on_the_clipboard() {
    let mut editor = after("vl\"ayfgvl\"Ay");

    assert_eq!(register(&editor, Some('a')), Some("abgh"));
    assert_eq!(clipboard(&mut editor).as_deref(), Some("abgh"));
}

#[test]
fn mapped_keys_use_the_register_and_the_name_is_not_mapped() {
    let mut settings = Settings::default();
    settings.keymap.visual = vec![
        KeymapEntry {
            from: "a".to_string(),
            to: "l".to_string(),
        },
        KeymapEntry {
            from: "Y".to_string(),
            to: "ly".to_string(),
        },
        KeymapEntry {
            from: "X".to_string(),
            to: "d".to_string(),
        },
    ];
    for (keys, expected) in [("v\"aX", "a"), ("vl\"aX", "ab"), ("v\"ay", "a")] {
        let mut editor = editor_with(settings.clone());

        feed(&mut editor, keys);

        assert_eq!(register(&editor, Some('a')), Some(expected), "{keys}");
    }

    // The mapping's `l` is a motion, which drops the register before `y`.
    let mut editor = editor_with(settings);
    feed(&mut editor, "v\"aY");
    assert_eq!(register(&editor, Some('a')), None);
    assert_eq!(register(&editor, None), Some("ab"));
}

#[test]
fn macros_keep_the_register_they_were_recorded_with() {
    // `"q` names register q rather than stopping the recording.
    let editor = after("qzvl\"qyqj0@z");

    assert_eq!(register(&editor, Some('q')), Some("se"));
}

#[test]
fn a_register_never_reaches_normal_mode_or_the_next_selection() {
    for keys in [
        "vl\"a<Esc>yy",
        "vl\"a<C-c>yy",
        "vl\"av yy",
        "\"avd",
        "\"aVd",
        "vl<Esc>\"agvd",
        "vl\"a<Esc>vd",
    ] {
        let editor = after(keys);

        assert_eq!(register(&editor, Some('a')), None, "{keys}");
        assert_eq!(editor.input_state.selected_register, None, "{keys}");
    }
}

#[test]
fn cancelling_the_name_stays_in_visual_mode() {
    for cancel in ["<Esc>", "<C-c>", "<C-[>", "<CR>", "!", "<Left>", "<C-a>"] {
        let mut editor = after("vl\"");

        feed(&mut editor, cancel);

        assert_eq!(editor.mode, Mode::Visual, "{cancel}");
        assert_eq!((editor.cursor.line, editor.cursor.col), (0, 1), "{cancel}");
        assert!(!editor.input_state.has_pending_sequence(), "{cancel}");
    }
}

#[test]
fn escape_or_ctrl_c_after_the_name_ends_visual_mode() {
    for cancel in ["<Esc>", "<C-c>", "<C-[>"] {
        let mut editor = after("vl\"a");

        feed(&mut editor, cancel);

        assert_eq!(editor.mode, Mode::Normal, "{cancel}");
    }
}

#[test]
fn the_expression_register_can_be_put_over_a_selection() {
    let editor = after("vl\"=1+1<CR>p");

    assert_eq!(editor.buffer().content(), "2cdef ghi\nsecond line\n");
}

#[test]
fn a_cancelled_expression_leaves_the_selection() {
    let mut editor = after("vl\"=1+1<Esc>");
    assert_eq!(editor.mode, Mode::Visual);

    feed(&mut editor, "y");

    assert_eq!(register(&editor, None), Some("ab"));
}

#[test]
fn the_status_line_shows_the_counts_around_the_register() {
    for (keys, shown) in [
        ("v\"", "\""),
        ("v2\"", "2\""),
        ("v2\"a", "2\"a"),
        ("v2\"a3", "2\"a3"),
    ] {
        let editor = after(keys);
        let mut pending = String::new();
        crate::terminal::visual_register::push_pending(&editor.input_state, &mut pending);
        if let Some(count) = editor.input_state.count {
            pending.push_str(&count.to_string());
        }

        assert_eq!(pending, shown, "{keys}");
    }
}
