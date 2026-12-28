//! What the user's mappings do once their keys are typed (`:h :map-modes`).

use crossterm::event::KeyEvent;

use super::ex_commands;
use crate::config::LeaderAction;
use crate::editor::{Editor, Mode};
use crate::remap::{Trigger, type_keys};
use crate::replay::keys_of_text;

/// Run the right side of a mapping. `.` repeats what that types, so the key
/// that set it off is taken out of the change.
pub(super) fn run_mapping(editor: &mut Editor, action: &LeaderAction, trigger: Trigger) {
    editor.dot_repeat.replace_last_key(&[]);
    match action {
        LeaderAction::Keys(keys) => type_keys(editor, keys, trigger),
        LeaderAction::Command(command) if colon_takes_along(editor) => {
            type_keys(editor, &keys_of_text(&format!(":{command}\r")), trigger);
        }
        LeaderAction::Command(command) => ex_commands::run_command_line(editor, command),
    }
}

/// Whether a typed `:` would take something with it into the command line: the
/// selection or a count as its range, or a pending register.
fn colon_takes_along(editor: &Editor) -> bool {
    editor.mode.is_visual()
        || editor.mode == Mode::Normal
            && editor.input_state.pending_operator.is_none()
            && (editor.input_state.count.is_some()
                || editor.input_state.selected_register.is_some())
}

/// The key Insert mode gets for `key`. `[[keymap.insert]]` applies to keys that
/// can be mapped, and `.` keeps what they became.
pub(super) fn insert_mode_key(editor: &mut Editor, key: KeyEvent) -> KeyEvent {
    if !editor.applies_mappings() {
        return key;
    }
    let mapped = editor.keymap.remap_insert(key);
    editor.insert_key_remapped = mapped != key;
    if mapped != key {
        editor.dot_repeat.replace_last_key(&[mapped]);
    }
    mapped
}
