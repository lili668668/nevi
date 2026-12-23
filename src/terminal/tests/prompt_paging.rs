use super::{handle_key, render_editor_to_string};
use crate::commands::CommandPopupMode;
use crate::config::{CommandModeMapping, Settings, UiStyle};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

const OLDER_KEYS: [&str; 2] = ["<PageUp>", "<S-Up>"];
const NEWER_KEYS: [&str; 2] = ["<PageDown>", "<S-Down>"];

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_with_settings(settings: Settings, height: u16) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(80, height);
    let text: String = (1..=100).map(|n| format!("line {n:03}\n")).collect();
    editor.replace_buffer_content(&text);
    editor
}

fn editor_with_history(height: u16, entries: usize) -> Editor {
    let mut editor = editor_with_settings(Settings::default(), height);
    editor.command_line.history = history_entries(entries);
    editor
}

fn history_entries(count: usize) -> Vec<String> {
    (0..count).map(|n| format!("entry{n:02}")).collect()
}

fn open_history_popup(editor: &mut Editor) {
    feed(editor, ":");
    handle_key(editor, KeyEvent::new(KeyCode::Char('r'), KeyModifiers::ALT));
    assert_eq!(editor.command_line.popup_mode, CommandPopupMode::History);
}

fn selections_after(editor: &mut Editor, key: &str, presses: usize) -> Vec<usize> {
    (0..presses)
        .map(|_| {
            feed(editor, key);
            editor.command_line.history_popup_index
        })
        .collect()
}

#[test]
fn page_keys_page_through_the_history_popup_without_wrapping() {
    for (down, up) in [("<PageDown>", "<PageUp>"), ("<S-Down>", "<S-Up>")] {
        let mut editor = editor_with_history(24, 20);
        open_history_popup(&mut editor);

        assert_eq!(selections_after(&mut editor, down, 4), [8, 16, 19, 19]);
        assert_eq!(selections_after(&mut editor, up, 4), [11, 3, 0, 0]);
        assert_eq!(editor.command_line.popup_mode, CommandPopupMode::History);
        assert_eq!(editor.command_line.input, "");
    }
}

#[test]
fn a_history_popup_page_is_the_number_of_rows_on_screen() {
    for style in [UiStyle::Rich, UiStyle::Minimal] {
        for height in [24, 11, 8, 6] {
            let mut settings = Settings::default();
            settings.ui.style = Some(style);
            let mut editor = editor_with_settings(settings, height);
            editor.command_line.history = history_entries(20);
            open_history_popup(&mut editor);

            let screen = render_editor_to_string(&editor);
            let rows_on_screen = history_entries(20)
                .iter()
                .filter(|entry| screen.contains(entry.as_str()))
                .count();
            feed(&mut editor, "<PageDown>");

            assert!(rows_on_screen > 0, "{style:?} height {height}");
            assert_eq!(
                editor.command_line.history_popup_index, rows_on_screen,
                "{style:?} height {height}"
            );
        }
    }
}

#[test]
fn page_keys_recall_history_while_completions_are_listed() {
    for (older, newer) in OLDER_KEYS.into_iter().zip(NEWER_KEYS) {
        let mut editor = editor_with_history(24, 3);
        feed(&mut editor, ":se");
        assert_eq!(editor.command_line.popup_mode, CommandPopupMode::Completion);

        feed(&mut editor, older);
        assert_eq!(editor.command_line.input, "entry02", "{older}");
        feed(&mut editor, newer);
        assert_eq!(editor.command_line.input, "se", "{newer}");
    }
}

#[test]
fn page_keys_at_a_prompt_leave_the_buffer_view_alone() {
    for prompt in [":", "/", "?"] {
        for key in OLDER_KEYS.into_iter().chain(NEWER_KEYS) {
            let mut editor = editor_with_history(24, 3);
            feed(&mut editor, "50G");
            let before = (editor.cursor.line, editor.viewport_offset);
            feed(&mut editor, prompt);

            feed(&mut editor, key);

            assert_eq!(
                (editor.cursor.line, editor.viewport_offset),
                before,
                "{prompt} {key}"
            );
            assert!(matches!(editor.mode, Mode::Command | Mode::Search));
        }
    }
}

#[test]
fn a_command_mapping_on_shift_up_wins_over_history_recall() {
    let mut settings = Settings::default();
    settings.keymap.command_mappings.push(CommandModeMapping {
        key: "<S-Up>".to_string(),
        action: "history_toggle".to_string(),
        desc: None,
    });
    let mut editor = editor_with_settings(settings, 24);
    editor.command_line.history = history_entries(3);

    feed(&mut editor, ":<S-Up>");

    assert_eq!(editor.command_line.popup_mode, CommandPopupMode::History);
    assert_eq!(editor.command_line.input, "");
}

#[test]
fn a_pending_command_line_key_takes_the_page_key_first() {
    for pending in ['v', 'k', 'r'] {
        for key in OLDER_KEYS {
            let mut editor = editor_with_history(24, 3);
            feed(&mut editor, ":");
            handle_key(
                &mut editor,
                KeyEvent::new(KeyCode::Char(pending), KeyModifiers::CONTROL),
            );

            feed(&mut editor, key);

            assert_eq!(editor.command_line.input, "", "Ctrl+{pending} {key}");
            feed(&mut editor, key);
            assert_eq!(editor.command_line.input, "entry02", "Ctrl+{pending} {key}");
        }
    }
}
