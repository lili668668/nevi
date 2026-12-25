//! `"{reg}` in Visual mode. It is for the next command only: an operator takes
//! it, and any other command drops it.

use crossterm::event::{KeyEvent, KeyModifiers};

use crate::editor::{Editor, ExpressionRegisterTarget};
use crate::input::{InputState, KeyAction};

/// The count of the next command. One typed before the register name multiplies
/// one typed after it.
pub(super) fn take_count(input: &mut InputState) -> Option<usize> {
    match (input.operator_count.take(), input.count.take()) {
        (None, None) => None,
        (before, after) => Some(before.unwrap_or(1).saturating_mul(after.unwrap_or(1))),
    }
}

/// `"` was typed, after `count`.
pub(super) fn start(editor: &mut Editor, count: Option<usize>) {
    editor.input_state.operator_count = count;
    editor.input_state.pending_register_select = true;
}

/// The name after `"`. Anything else cancels it and leaves Visual mode on.
pub(super) fn handle_name(editor: &mut Editor, key: KeyEvent) {
    // AltGr arrives as Ctrl+Alt on some terminals.
    if key.modifiers.contains(KeyModifiers::CONTROL) && !key.modifiers.contains(KeyModifiers::ALT) {
        editor.input_state.reset();
        return;
    }
    // Normal mode's parser knows the names.
    if let KeyAction::Unknown = editor.input_state.process_normal_key(key) {
        editor.fail_command();
    }
    if editor.input_state.selected_register == Some('=') {
        editor.input_state.selected_register = None;
        editor.start_expression_register(ExpressionRegisterTarget::Normal);
    }
}

/// `2"a` as the status line shows it, ahead of any count typed since.
pub(super) fn push_pending(input: &InputState, pending: &mut String) {
    if !input.pending_register_select && input.selected_register.is_none() {
        return;
    }
    if let Some(count) = input.operator_count {
        pending.push_str(&count.to_string());
    }
    pending.push('"');
    pending.extend(input.selected_register);
}

/// Forget everything a command line mapping replaces.
pub(super) fn forget(input: &mut InputState) {
    input.count = None;
    input.operator_count = None;
    input.forget_register();
}
