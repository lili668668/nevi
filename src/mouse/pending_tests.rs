//! A left press while a command is half typed. What Neovim also does is
//! covered by the oracle in `selection_tests`.

use super::handle_mouse_event;
use crate::config::SignColumn;
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crate::terminal::handle_key;
use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

const TEXT: &str = "alpha one\nbeta two\ngamma three\ndelta four\n";

fn editor() -> Editor {
    let mut editor = Editor::default();
    editor.replace_buffer_content(TEXT);
    editor.settings.editor.line_numbers = false;
    editor.settings.editor.sign_column = SignColumn::No;
    editor.settings.editor.wrap = false;
    editor.set_size(80, 24);
    editor.update_pane_rects();
    editor
}

fn keys(editor: &mut Editor, notation: &str) {
    for key in parse_key_sequence(notation).unwrap() {
        handle_key(editor, key);
    }
}

fn mouse(editor: &mut Editor, kind: MouseEventKind, col: u16, row: u16) -> bool {
    let event = MouseEvent {
        kind,
        column: col,
        row,
        modifiers: KeyModifiers::NONE,
    };
    handle_mouse_event(editor, event)
}

fn click(editor: &mut Editor, col: u16, row: u16) -> bool {
    let handled = mouse(editor, MouseEventKind::Down(MouseButton::Left), col, row);
    mouse(editor, MouseEventKind::Up(MouseButton::Left), col, row);
    handled
}

fn drag(editor: &mut Editor, from: (u16, u16), to: (u16, u16)) {
    mouse(
        editor,
        MouseEventKind::Down(MouseButton::Left),
        from.0,
        from.1,
    );
    mouse(editor, MouseEventKind::Drag(MouseButton::Left), to.0, to.1);
    mouse(editor, MouseEventKind::Up(MouseButton::Left), to.0, to.1);
}

fn cursor(editor: &Editor) -> (usize, usize) {
    (editor.cursor.line, editor.cursor.col)
}

fn recorded(editor: &Editor) -> String {
    editor
        .macros
        .get_macro('q')
        .into_iter()
        .flatten()
        .map(|key| match key.code {
            KeyCode::Char(c) if key.modifiers == KeyModifiers::CONTROL => format!("^{c}"),
            KeyCode::Char(c) => c.to_string(),
            KeyCode::Esc => "<Esc>".to_string(),
            code => format!("{code:?}"),
        })
        .collect()
}

#[test]
fn a_text_object_cut_short_by_a_click_does_not_take_the_next_key() {
    let mut editor = editor();
    keys(&mut editor, "vi");
    click(&mut editor, 2, 2);
    assert_eq!(editor.mode, Mode::Visual);
    assert_eq!(cursor(&editor), (0, 0));

    keys(&mut editor, "wx");
    assert_eq!(editor.buffer().content(), TEXT.replacen("alpha o", "", 1));
}

#[test]
fn a_click_after_visual_g_does_not_comment_lines() {
    let mut editor = editor();
    keys(&mut editor, "vg");
    click(&mut editor, 2, 2);
    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(cursor(&editor), (2, 2));

    keys(&mut editor, "gg0x");
    assert_eq!(editor.buffer().content(), TEXT.replacen('a', "", 1));
}

#[test]
fn the_leader_key_works_after_a_click_cuts_a_visual_command_short() {
    for pending in ["vr", "vS", "vi"] {
        let mut editor = editor();
        keys(&mut editor, pending);
        click(&mut editor, 2, 2);
        keys(&mut editor, "<Esc><Space>");
        assert!(editor.leader_sequence.is_some(), "{pending}");
    }
}

#[test]
fn a_click_closes_a_leader_sequence() {
    let mut editor = editor();
    keys(&mut editor, "<Space>f");
    assert!(editor.leader_sequence.is_some());

    click(&mut editor, 2, 2);
    assert!(editor.leader_sequence.is_none());
    assert!(editor.leader_pending_action.is_none());
    assert_eq!(cursor(&editor), (2, 2));
}

#[test]
fn a_surround_command_swallows_the_click() {
    for pending in ["ds", "cs", "ys", "ysiw"] {
        let mut editor = editor();
        keys(&mut editor, pending);
        assert!(click(&mut editor, 2, 2), "{pending}");
        assert_eq!(cursor(&editor), (0, 0), "{pending}");
        assert!(!editor.input_state.has_pending_sequence(), "{pending}");
        assert_eq!(editor.buffer().content(), TEXT, "{pending}");
    }
}

#[test]
fn a_labeled_jump_swallows_the_click() {
    let mut editor = editor();
    keys(&mut editor, "s");
    assert!(editor.labeled_jump.is_some());

    assert!(click(&mut editor, 2, 2));
    assert!(editor.labeled_jump.is_none());
    assert_eq!(cursor(&editor), (0, 0));
}

#[test]
fn a_comment_operator_takes_the_click_as_its_motion() {
    let mut editor = editor();
    keys(&mut editor, "jgc");
    click(&mut editor, 2, 2);
    assert_eq!(
        editor.buffer().content(),
        "alpha one\n// beta two\n// gamma three\ndelta four\n"
    );
    assert_eq!(cursor(&editor), (1, 0));

    keys(&mut editor, "u");
    assert_eq!(editor.buffer().content(), TEXT);
}

#[test]
fn one_undo_reverts_a_clicked_indent() {
    let mut editor = editor();
    keys(&mut editor, ">");
    click(&mut editor, 2, 2);
    assert!(editor.buffer().content().starts_with("    alpha"));

    keys(&mut editor, "u");
    assert_eq!(editor.buffer().content(), TEXT);
}

#[test]
fn a_drag_after_a_swallowed_or_used_press_selects_nothing() {
    for pending in ["r", "d"] {
        let mut editor = editor();
        keys(&mut editor, pending);
        drag(&mut editor, (2, 1), (4, 2));
        assert_eq!(editor.mode, Mode::Normal, "{pending}");
    }
}

#[test]
fn a_drag_after_a_dropped_count_selects() {
    let mut editor = editor();
    keys(&mut editor, "3");
    drag(&mut editor, (2, 1), (4, 2));
    assert_eq!(editor.mode, Mode::Visual);
}

#[test]
fn a_click_outside_the_window_cancels_an_operator() {
    // The status line, the command line and the explorer.
    for (col, row, explorer) in [(2, 22, false), (2, 23, false), (1, 3, true)] {
        let mut editor = editor();
        if explorer {
            editor.explorer.show();
            editor.update_pane_rects();
        }
        keys(&mut editor, "d");
        assert!(click(&mut editor, col, row), "{col},{row}");
        assert!(!editor.input_state.has_pending_sequence(), "{col},{row}");
        assert_eq!(editor.buffer().content(), TEXT, "{col},{row}");
    }
}

#[test]
fn a_click_in_another_window_cancels_an_operator_and_moves_there() {
    let mut editor = editor();
    editor.vsplit(None).expect("vsplit");
    editor.update_pane_rects();
    let other = 1 - editor.active_pane_idx();
    let rect = editor.panes()[other].rect;

    keys(&mut editor, "d");
    click(&mut editor, rect.x + 2, 2);

    assert_eq!(editor.active_pane_idx(), other);
    assert_eq!(cursor(&editor), (2, 2));
    assert_eq!(editor.buffer().content(), TEXT);
    assert!(!editor.input_state.has_pending_sequence());
}

#[test]
fn dot_repeats_the_change_before_a_clicked_operator() {
    for (operator, typed) in [("d", ""), ("c", "Z<Esc>")] {
        let mut editor = editor();
        keys(&mut editor, "x");
        keys(&mut editor, operator);
        click(&mut editor, 4, 1);
        keys(&mut editor, typed);
        let before = editor.buffer().content();

        keys(&mut editor, "j0.");
        assert_eq!(
            editor.buffer().content(),
            before.replacen("gamma", "amma", 1),
            "{operator}"
        );
    }
}

#[test]
fn a_recorded_macro_holds_no_half_typed_command() {
    for (typed, then, expected) in [
        ("d", "x", "x"),
        ("\"a3d", "x", "x"),
        ("c", "Z<Esc>", "iZ<Esc>"),
        ("r", "x", "x"),
        ("3", "x", "x"),
        ("g", "x", "x"),
        ("<Space>", "x", "x"),
        ("vr", "<Esc>", "v<Esc>"),
        ("vi", "<Esc>", "v<Esc>"),
        ("v3", "<Esc>", "v<Esc>"),
        ("i<C-r>", "Q<Esc>", "iQ<Esc>"),
        ("i<C-v>", "Q<Esc>", "iQ<Esc>"),
        ("i<C-o>d", "<Esc>", "i^o<Esc><Esc>"),
        ("i<C-o>r", "<Esc>", "i^o<Esc><Esc>"),
        ("i<C-o>c", "<Esc>", "i^oi<Esc>"),
    ] {
        let mut editor = editor();
        keys(&mut editor, "qq");
        keys(&mut editor, typed);
        click(&mut editor, 4, 1);
        keys(&mut editor, then);
        keys(&mut editor, "q");
        assert_eq!(recorded(&editor), expected, "{typed}");
    }
}

#[test]
fn a_click_during_insert_register_or_literal_drops_only_that_key() {
    for prefix in ["<C-r>", "<C-v>"] {
        let mut editor = editor();
        keys(&mut editor, "i");
        keys(&mut editor, prefix);
        assert!(click(&mut editor, 4, 1));
        assert_eq!(cursor(&editor), (0, 0), "{prefix}");

        keys(&mut editor, "a<Esc>");
        assert_eq!(editor.buffer().content(), format!("a{TEXT}"), "{prefix}");
        keys(&mut editor, "j0.");
        assert!(editor.buffer().content().contains("\nabeta"), "{prefix}");
    }
}

#[test]
fn insert_normal_mode_returns_to_insert_after_a_click() {
    for (pending, changed) in [("d", true), ("y", false), ("r", false), ("3", false)] {
        let mut editor = editor();
        keys(&mut editor, "i<C-o>");
        keys(&mut editor, pending);
        click(&mut editor, 4, 1);
        assert_eq!(editor.mode, Mode::Insert, "{pending}");
        assert!(!editor.pending_insert_normal_once, "{pending}");
        assert_eq!(editor.buffer().content() != TEXT, changed, "{pending}");
    }
}
