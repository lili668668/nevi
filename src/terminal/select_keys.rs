//! Select mode's keys (`:h Select-mode`): what is typed replaces the
//! selection, and every other key means what it does in Visual mode. Visual
//! mode mappings apply to the keys that type nothing, and run with the
//! selection in Visual mode as Vim's `:vmap` does.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::mappings::run_mapping;
use super::{handle_insert_mode, handle_replace_mode};
use crate::editor::{Editor, Mode};
use crate::remap::Trigger;

pub(super) fn handle_select_key(editor: &mut Editor, key: KeyEvent) {
    if editor.input_state.pending_select_register {
        choose_register(editor, key);
        return;
    }
    if let Some(typed) = as_typed_text(key) {
        replace_with_typed(editor, typed);
        return;
    }
    if editor.applies_mappings()
        && let Some(mapping) = editor.keymap.get_visual_mapping(key).cloned()
    {
        editor.visual.select = false;
        run_mapping(editor, &mapping, Trigger::Key);
        if editor.mode.is_visual() {
            editor.visual.select = true;
        }
        return;
    }
    let control = key.modifiers == KeyModifiers::CONTROL;
    match key.code {
        KeyCode::Backspace => delete_selection(editor),
        KeyCode::Delete if key.modifiers == KeyModifiers::NONE => delete_selection(editor),
        KeyCode::Char('h') if control => delete_selection(editor),
        KeyCode::Char('r') if control => editor.input_state.pending_select_register = true,
        KeyCode::Char('o') if control => editor.start_one_visual_command(),
        KeyCode::Tab | KeyCode::BackTab => editor.fail_command(),
        KeyCode::Char('i' | 'w') if control => editor.fail_command(),
        KeyCode::Char('l' | 's') if control => {}
        KeyCode::Insert | KeyCode::F(_) => {}
        _ => super::handle_visual_mode(editor, key),
    }
}

/// The key Insert mode gets for a key that types in Select mode: a character or
/// a line break. Ctrl+Alt is AltGr on some terminals.
fn as_typed_text(key: KeyEvent) -> Option<KeyEvent> {
    let control =
        key.modifiers.contains(KeyModifiers::CONTROL) && !key.modifiers.contains(KeyModifiers::ALT);
    let line_break = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    match key.code {
        KeyCode::Enter | KeyCode::Char('\n') => Some(line_break),
        KeyCode::Char('j' | 'm') if control => Some(line_break),
        KeyCode::Char(ch) if !control && !ch.is_control() => Some(key),
        _ => None,
    }
}

fn replace_with_typed(editor: &mut Editor, typed: KeyEvent) {
    let restart = editor.insert_restart.take();
    let extent = editor.change_selection_by_typing();
    if editor.mode != Mode::Insert {
        return;
    }
    let plain = |ch| KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE);
    match restart {
        Some(restart) => {
            editor.resume_typing_over_selection(restart.start_key() == 'R');
            editor.dot_repeat.redo_as_typed(&[plain('i'), typed]);
        }
        None => editor
            .dot_repeat
            .redo_over_selection(extent, &[plain('c'), typed]),
    }
    if editor.mode == Mode::Replace {
        handle_replace_mode(editor, typed);
    } else {
        handle_insert_mode(editor, typed);
    }
}

fn delete_selection(editor: &mut Editor) {
    let extent = editor.delete_selection_by_key();
    let delete = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
    editor.dot_repeat.redo_over_selection(extent, &[delete]);
}

fn choose_register(editor: &mut Editor, key: KeyEvent) {
    editor.input_state.pending_select_register = false;
    let name = match key.code {
        KeyCode::Char(name) if !key.modifiers.contains(KeyModifiers::CONTROL) => Some(name),
        _ => None,
    };
    editor.choose_select_register(name);
}
