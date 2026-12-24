//! A left press while a command is half typed, handled like Neovim: it ends a
//! pending operator as its motion, is swallowed by a command waiting for a
//! character, and otherwise drops what was typed and clicks as usual.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::editor::{ClickOperator, Editor, Mode};
use crate::input::InputState;

pub(crate) enum PendingPress {
    /// Nothing was half typed.
    Idle,
    /// The command was dropped; the press still clicks.
    Cancelled,
    /// The command took the press.
    Consumed,
}

pub(crate) fn interrupt_pending_command(editor: &mut Editor, col: u16, row: u16) -> PendingPress {
    editor.dashboard_harpoon_pending = false;

    if editor.labeled_jump.is_some() {
        editor.cancel_labeled_jump();
        resume_insert(editor);
        return PendingPress::Consumed;
    }

    if editor.pending_insert_register || editor.pending_insert_literal {
        editor.pending_insert_register = false;
        editor.pending_insert_literal = false;
        editor.macros.discard_pending_command();
        editor.dot_repeat.replace_last_key(&[]);
        return PendingPress::Consumed;
    }

    if editor.leader_sequence.is_some() || editor.explorer_key_sequence.is_some() {
        editor.leader_sequence = None;
        editor.leader_sequence_start = None;
        editor.leader_pending_action = None;
        editor.explorer_key_sequence = None;
        editor.clear_status();
        drop_recorded_keys(editor);
        return PendingPress::Cancelled;
    }

    let input = &editor.input_state;
    if !input.has_pending_sequence() {
        return PendingPress::Idle;
    }
    // `dg` and `d[` click through to the operator, and a lone `g`, `[` or `]`
    // does not eat the press either.
    let waits_for_key = input.pending_surround_add
        || input.is_awaiting_key() && !matches!(input.partial_key, Some('g' | '[' | ']'));
    if waits_for_key {
        editor.input_state.reset();
        drop_recorded_keys(editor);
        resume_insert(editor);
        return PendingPress::Consumed;
    }

    let operator = click_operator(input).filter(|_| editor.mode == Mode::Normal);
    if let Some(operator) = operator {
        if crate::mouse::pane_at(editor, col, row) == Some(editor.active_pane_idx()) {
            operate(editor, operator, col, row);
            return PendingPress::Consumed;
        }
    }

    editor.input_state.reset();
    drop_recorded_keys(editor);
    PendingPress::Cancelled
}

fn click_operator(input: &InputState) -> Option<ClickOperator> {
    if let Some(operator) = input.pending_operator {
        Some(ClickOperator::Edit(operator))
    } else if let Some(case) = input.pending_case_operator {
        Some(ClickOperator::Case(case))
    } else {
        input.pending_comment.then_some(ClickOperator::Comment)
    }
}

fn operate(editor: &mut Editor, operator: ClickOperator, col: u16, row: u16) {
    let register = editor.input_state.take_register();
    editor.input_state.reset();
    // `.` would have to replay the mouse, so the change before stays the last.
    editor.dot_repeat.poison_candidate();
    editor.hover = None;
    editor.show_diagnostic_float = false;
    editor.operate_to_click(operator, register, col, row);

    // A macro does not record the click; keep what is typed after a change as
    // inserted text.
    let stand_in = if editor.mode == Mode::Insert {
        Some(KeyCode::Char('i'))
    } else {
        editor.pending_insert_normal_once.then_some(KeyCode::Esc)
    };
    replace_recorded_keys(editor, stand_in);
    resume_insert(editor);
}

fn drop_recorded_keys(editor: &mut Editor) {
    // A recorded Ctrl-O still needs a command after it.
    let stand_in = editor.pending_insert_normal_once.then_some(KeyCode::Esc);
    replace_recorded_keys(editor, stand_in);
}

fn replace_recorded_keys(editor: &mut Editor, stand_in: Option<KeyCode>) {
    if !editor.macros.is_recording() {
        return;
    }
    editor.macros.discard_pending_command();
    if let Some(code) = stand_in {
        editor
            .macros
            .record_key(KeyEvent::new(code, KeyModifiers::NONE));
    }
}

fn resume_insert(editor: &mut Editor) {
    if editor.pending_insert_normal_once {
        super::settle_insert_normal_once(editor);
    }
}
