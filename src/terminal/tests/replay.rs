use super::handle_key;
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
    editor.replace_buffer_content(text);
    editor
}

fn set_macro(editor: &mut Editor, register: char, keys: &str) {
    editor
        .macros
        .set_macro(register, parse_key_sequence(keys).unwrap());
}

fn assert_interrupted(editor: &Editor) {
    assert!(!editor.should_quit);
    assert_eq!(editor.mode, Mode::Normal);
    assert!(!editor.pending_insert_normal_once);
    assert!(!editor.input_state.has_pending_sequence());
    assert_eq!(editor.status_message.as_deref(), Some("Interrupted"));
}

#[test]
fn dot_repeats_only_text_typed_after_insert_arrow() {
    let mut editor = editor_with("original\n");
    feed(&mut editor, "ifoo<Left>bar<Esc>.");
    assert_eq!(editor.buffer().content(), "fobabarrooriginal\n");
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn dot_keeps_previous_insert_when_arrow_is_followed_by_escape() {
    let mut editor = editor_with("original\n");
    feed(&mut editor, "ifoo<Left><Esc>.");
    assert_eq!(editor.buffer().content(), "ffoooooriginal\n");
    assert_eq!(editor.cursor.col, 3);
}

#[test]
fn blocked_insert_arrow_does_not_split_dot_repeat() {
    let mut editor = editor_with("original\n");
    feed(&mut editor, "Afoo<Right>bar<Esc>.");
    assert_eq!(editor.buffer().content(), "originalfoobarfoobar\n");
}

// #338: the dot typed after Ctrl-O was replayed as a normal-mode `.`, which
// repeated the same keys again until the stack overflowed.
#[test]
fn dot_typed_after_insert_ctrl_o_repeats_as_text() {
    let mut editor = editor_with("original\n");
    feed(&mut editor, "i<C-o>h.<Esc>.");
    assert_eq!(editor.buffer().content(), "..original\n");
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn nested_macros_and_dot_repeat_still_work() {
    let mut editor = editor_with("abcdefghijklmnop\n");
    set_macro(&mut editor, 'a', "x.");
    set_macro(&mut editor, 'b', "@a@a");
    feed(&mut editor, "2@b");
    assert_eq!(editor.buffer().content(), "ijklmnop\n");
    feed(&mut editor, "u");
    assert_eq!(editor.buffer().content(), "abcdefghijklmnop\n");
}

#[test]
fn counted_macro_is_not_limited_by_nesting() {
    let mut editor = editor_with("original\n");
    set_macro(&mut editor, 'a', "A!<Esc>");
    feed(&mut editor, "100@a");
    assert_eq!(
        editor.buffer().content(),
        format!("original{}\n", "!".repeat(100))
    );
    feed(&mut editor, "u");
    assert_eq!(editor.buffer().content(), "original\n");
}

#[test]
fn a_recursive_macro_runs_to_the_last_line_without_using_the_stack() {
    let lines = 3000;
    let mut editor = editor_with(&"line\n".repeat(lines));
    set_macro(&mut editor, 'a', "A!<Esc>j@a");

    feed(&mut editor, "@a");

    assert_eq!(editor.buffer().content(), "line!\n".repeat(lines));
    assert_eq!(editor.replay.most_queued(), 1);
    feed(&mut editor, "u");
    assert_eq!(editor.buffer().content(), "line\n".repeat(lines));
}

#[test]
fn ctrl_c_stops_an_endless_macro_and_keeps_its_changes() {
    let mut editor = editor_with("original\n");
    editor.replay.limit_replayed_keys(usize::MAX);
    let mut checks_left = 2;
    editor.set_interrupt_check(move || {
        checks_left -= 1;
        checks_left == 0
    });
    set_macro(&mut editor, 'a', "~h@a");

    let started = std::time::Instant::now();
    feed(&mut editor, "@a");

    assert_interrupted(&editor);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert!(editor.replay.most_queued() <= 2);
    assert!(editor.buffer().content().eq_ignore_ascii_case("original\n"));
    feed(&mut editor, "A!<Esc>");
    assert!(editor.buffer().content().ends_with("!\n"));
}

#[test]
fn a_test_playback_ends_without_anyone_interrupting_it() {
    let mut editor = editor_with("original\n");
    set_macro(&mut editor, 'a', "ix<Esc>@a");

    feed(&mut editor, "@a");

    assert_interrupted(&editor);
    assert!(editor.buffer().content().starts_with("xx"));
    feed(&mut editor, "u");
    assert_eq!(editor.buffer().content(), "original\n");
}

#[test]
fn an_interrupted_macro_leaves_insert_mode_and_ctrl_o() {
    let mut editor = editor_with("original\n");
    editor.replay.limit_replayed_keys(500);
    set_macro(&mut editor, 'a', "A<C-o>@a");

    feed(&mut editor, "@a");

    assert_interrupted(&editor);
    feed(&mut editor, "l");
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn a_macro_calling_itself_twice_is_stopped() {
    let mut editor = editor_with("original\n");
    editor.replay.limit_replayed_keys(2000);
    set_macro(&mut editor, 'a', "@a@a");

    feed(&mut editor, "@a");

    assert_interrupted(&editor);
    assert_eq!(editor.buffer().content(), "original\n");
}

#[test]
fn macros_nested_over_visual_lines_stop_before_the_stack_runs_out() {
    let mut editor = editor_with("original\n");
    set_macro(&mut editor, 'a', "V@a");

    feed(&mut editor, "@a");

    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(
        editor.status_message.as_deref(),
        Some("Macro stopped: nested too deeply")
    );
    feed(&mut editor, "x");
    assert_eq!(editor.buffer().content(), "riginal\n");
}

#[test]
fn a_failing_command_stops_the_macro_and_says_why() {
    let mut editor = editor_with("original\n");
    set_macro(&mut editor, 'a', "fzx");

    feed(&mut editor, "@a");
    assert_eq!(editor.buffer().content(), "original\n");

    set_macro(&mut editor, 'a', "/zzz<CR>x");
    feed(&mut editor, "@a");
    assert_eq!(editor.buffer().content(), "original\n");
    assert_eq!(
        editor.status_message.as_deref(),
        Some("E486: Pattern not found: zzz")
    );

    feed(&mut editor, "fzx");
    assert_eq!(editor.buffer().content(), "riginal\n");
}

#[test]
fn q_in_an_executing_macro_does_not_start_recording() {
    let mut editor = editor_with("one two\n");
    set_macro(&mut editor, 'a', "qwx");

    feed(&mut editor, "@a");

    assert!(!editor.macros.is_recording());
    assert_eq!(editor.buffer().content(), "one wo\n");
}

#[test]
fn a_refused_labeled_jump_stops_the_macro() {
    let mut editor = editor_with("original\n");
    set_macro(&mut editor, 'a', "sx");

    feed(&mut editor, "@a");

    assert_eq!(editor.buffer().content(), "original\n");
}

#[test]
fn typing_after_a_macro_that_ends_in_insert_mode_is_one_undo_step() {
    let mut editor = editor_with("original\n");
    set_macro(&mut editor, 'a', "xi");

    feed(&mut editor, "@aZ<Esc>");
    assert_eq!(editor.buffer().content(), "Zriginal\n");
    feed(&mut editor, "u");

    assert_eq!(editor.buffer().content(), "original\n");
}

#[test]
fn keys_typed_during_a_playback_are_kept_in_order_up_to_ctrl_c() {
    use crate::terminal::interrupt::read_ahead_to_interrupt;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use std::collections::VecDeque;

    let key = |code, modifiers| Event::Key(KeyEvent::new(code, modifiers));
    let typed = key(KeyCode::Char('c'), KeyModifiers::NONE);
    let pasted = Event::Paste("text".to_string());
    let interrupt = key(KeyCode::Char('c'), KeyModifiers::CONTROL);
    let later = key(KeyCode::Char('x'), KeyModifiers::NONE);
    let mut waiting = VecDeque::from([typed.clone(), pasted.clone(), interrupt, later.clone()]);
    let mut typed_ahead = VecDeque::new();

    let interrupted = read_ahead_to_interrupt(&mut typed_ahead, || Ok(waiting.pop_front()));
    assert!(interrupted);
    assert_eq!(typed_ahead, [typed.clone(), pasted.clone()]);

    let interrupted = read_ahead_to_interrupt(&mut typed_ahead, || Ok(waiting.pop_front()));
    assert!(!interrupted);
    assert_eq!(typed_ahead, [typed, pasted, later]);
}
