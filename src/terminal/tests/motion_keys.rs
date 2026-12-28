//! What the oracle cannot check about the motion keys: the leader, which is
//! Space by default, the events a terminal sends, and the keys that go to
//! another window here.

use super::handle_key;
use crate::config::Settings;
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

const TEXT: &str = "alpha beta.gamma delta\nsecond line\nthird\n";

fn editor_with(settings: Settings) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content(TEXT);
    editor
}

fn editor() -> Editor {
    editor_with(Settings::default())
}

fn comma_leader() -> Editor {
    let mut settings = Settings::default();
    settings.keymap.leader = ",".to_string();
    editor_with(settings)
}

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn at(editor: &Editor) -> (usize, usize) {
    (editor.cursor.line, editor.cursor.col)
}

#[test]
fn space_alone_starts_the_default_leader() {
    let mut editor = editor();

    feed(&mut editor, "<Space>");

    assert_eq!(editor.leader_sequence.as_deref(), Some(""));
    assert_eq!(at(&editor), (0, 0));
}

#[test]
fn space_is_a_motion_where_the_leader_does_not_start() {
    for (keys, cursor, first_line) in [
        ("3<Space>", (0, 3), "alpha beta.gamma delta"),
        ("\"a3<Space>", (0, 3), "alpha beta.gamma delta"),
        ("d<Space>", (0, 0), "lpha beta.gamma delta"),
        ("d3<Space>", (0, 0), "ha beta.gamma delta"),
        ("3d<Space>", (0, 0), "ha beta.gamma delta"),
        ("v<Space><Space>d", (0, 0), "ha beta.gamma delta"),
    ] {
        let mut editor = editor();

        feed(&mut editor, keys);

        assert_eq!(editor.leader_sequence, None, "{keys}");
        assert_eq!(at(&editor), cursor, "{keys}");
        assert_eq!(editor.buffer().line(0).unwrap(), format!("{first_line}\n"));
    }
}

#[test]
fn space_is_a_motion_when_the_leader_is_another_key() {
    let mut editor = comma_leader();

    feed(&mut editor, "<Space><Space>");
    assert_eq!(at(&editor), (0, 2));
    assert_eq!(editor.leader_sequence, None);

    feed(&mut editor, ",");
    assert_eq!(editor.leader_sequence.as_deref(), Some(""));
}

#[test]
fn modified_cursor_keys_arrive_as_motions() {
    let control = KeyModifiers::CONTROL;
    let shift = KeyModifiers::SHIFT;
    let both = control | shift;
    for (keys, event, cursor) in [
        ("", KeyEvent::new(KeyCode::Right, shift), (0, 6)),
        ("2w", KeyEvent::new(KeyCode::Right, control), (0, 17)),
        ("2w", KeyEvent::new(KeyCode::Right, both), (0, 11)),
        ("$", KeyEvent::new(KeyCode::Left, shift), (0, 17)),
        ("3w", KeyEvent::new(KeyCode::Left, control), (0, 6)),
        ("3w", KeyEvent::new(KeyCode::Left, both), (0, 10)),
        ("j3l", KeyEvent::new(KeyCode::Home, shift), (1, 0)),
        ("j3l", KeyEvent::new(KeyCode::End, shift), (1, 10)),
        ("jj3l", KeyEvent::new(KeyCode::Home, control), (0, 3)),
        ("", KeyEvent::new(KeyCode::End, control), (2, 4)),
        ("3l", KeyEvent::new(KeyCode::Char('n'), control), (1, 3)),
        ("j3l", KeyEvent::new(KeyCode::Char('p'), control), (0, 3)),
        (
            "j",
            KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
            (0, 21),
        ),
        ("5l", KeyEvent::new(KeyCode::Char(' '), shift), (0, 6)),
    ] {
        let mut editor = comma_leader();
        feed(&mut editor, keys);

        handle_key(&mut editor, event);

        assert_eq!(at(&editor), cursor, "{keys} {event:?}");
    }
}

#[test]
fn the_insert_key_enters_insert_mode() {
    let mut editor = editor();

    handle_key(
        &mut editor,
        KeyEvent::new(KeyCode::Insert, KeyModifiers::NONE),
    );

    assert_eq!(editor.mode, Mode::Insert);
}

#[test]
fn control_h_and_control_j_change_windows_unless_an_operator_waits() {
    let mut editor = editor();
    feed(&mut editor, "<C-w>v");
    let right = editor.active_pane_idx();

    feed(&mut editor, "<C-h>");
    assert_ne!(editor.active_pane_idx(), right);

    feed(&mut editor, "<C-l>$d<C-h>");
    assert_eq!(editor.active_pane_idx(), right);
    assert_eq!(editor.buffer().line(0).unwrap(), "alpha beta.gamma dela\n");
    assert_eq!(at(&editor), (0, 20));
}

#[test]
fn a_count_typed_before_the_last_q_of_a_visual_recording_is_dropped() {
    let mut editor = editor();

    feed(&mut editor, "qav3ql");

    assert!(!editor.macros.is_recording());
    assert_eq!(at(&editor), (0, 1));
}
