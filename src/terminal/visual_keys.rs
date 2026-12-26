//! Visual mode's two-key commands and the motions it shares with Normal mode.
//! `process_normal_key` parses them, so the second key always belongs to the
//! prefix, and what means nothing in Visual mode is dropped.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{ex_commands, leave_visual_for_command, retype_key, run_normal_action};
use crate::editor::{Editor, Mode, OperatedArea, VisualPut};
use crate::input::replace_argument::ReplaceArgument;
use crate::input::{KeyAction, Motion, Operator, signed_count};
use crate::replay::{play_macro_on_lines, refuse_record_key};

/// The argument of `{Visual}r`. `CTRL-E` and `CTRL-Y` are plain control
/// characters here.
pub(super) fn handle_replace_argument(editor: &mut Editor, key: KeyEvent) {
    if key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('c') {
        editor.input_state.reset();
        editor.exit_visual_mode();
        return;
    }
    let argument = editor.input_state.read_replace_argument(key);
    if argument == ReplaceArgument::More {
        return;
    }
    editor.input_state.reset();
    let ch = match argument {
        ReplaceArgument::With(ch) => ch,
        ReplaceArgument::Literal { ch, .. } => ch,
        ReplaceArgument::FromLine { above: true } => '\u{19}',
        ReplaceArgument::FromLine { above: false } => '\u{5}',
        ReplaceArgument::Fail => return editor.fail_command(),
        ReplaceArgument::More | ReplaceArgument::Cancel => return,
    };
    editor.remember_operated_area(OperatedArea::AsSelected);
    if let ReplaceArgument::Literal { retype, .. } = argument {
        editor.dot_repeat.redo_literal(ch);
        editor.replace_visual_selection(ch);
        if retype {
            retype_key(editor, key);
        }
    } else {
        editor.replace_visual_with_key_char(ch);
    }
}

/// The shifted and control cursor keys and `CTRL-N`, `CTRL-P` and `CTRL-M`,
/// which are motions in Visual and Select mode (:h visual-index).
pub(super) fn handle_cursor_key(editor: &mut Editor, key: KeyEvent, count: Option<usize>) -> bool {
    if key.modifiers.contains(KeyModifiers::ALT) {
        return false;
    }
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    let times = count.unwrap_or(1);
    match key.code {
        KeyCode::Right if shift || control => editor.apply_motion(Motion::BigWordForward, times),
        KeyCode::Left if shift || control => editor.apply_motion(Motion::BigWordBackward, times),
        KeyCode::Home if control => editor.apply_motion(Motion::GotoLine(times), 1),
        KeyCode::End if control => {
            editor.apply_motion(count.map_or(Motion::FileEnd, Motion::GotoLine), 1);
            editor.apply_motion(Motion::LineEnd, 1);
        }
        KeyCode::Home if shift => editor.apply_motion(Motion::LineStart, 1),
        KeyCode::End if shift => editor.apply_motion(Motion::LineEnd, times),
        KeyCode::PageUp if shift => editor.apply_page_motion(Motion::PageUp, count),
        KeyCode::PageDown if shift => editor.apply_page_motion(Motion::PageDown, count),
        KeyCode::Char('n') if control => editor.apply_motion(Motion::Down, times),
        KeyCode::Char('p') if control => editor.apply_motion(Motion::Up, times),
        KeyCode::Char('m') if control => {
            editor.input_state.count = count;
            let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
            handle_parsed_key(editor, enter);
        }
        _ => return false,
    }
    true
}

/// Keys Visual mode hands to Normal mode's parser.
pub(super) fn is_parsed_key(key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Char('w') if key.modifiers == KeyModifiers::CONTROL => true,
        KeyCode::Char(c) => {
            key.modifiers != KeyModifiers::CONTROL && "gzZ[]m'`q@Q/?nN()HML|+-".contains(c)
        }
        KeyCode::Enter => key.modifiers == KeyModifiers::NONE,
        _ => false,
    }
}

/// The key after `g`, `z`, `m`, Ctrl-W and the other prefixes.
pub(super) fn handle_pending_prefix(editor: &mut Editor, key: KeyEvent) {
    match (key.modifiers, key.code) {
        (KeyModifiers::NONE, KeyCode::Esc) | (KeyModifiers::CONTROL, KeyCode::Char('[')) => {
            editor.input_state.reset();
        }
        (KeyModifiers::CONTROL, KeyCode::Char('c')) => {
            // Neovim also ends Visual mode after `g`, `[`, `]` and Ctrl-W.
            let ends_visual = matches!(editor.input_state.partial_key, Some('g' | '[' | ']'))
                || editor.input_state.pending_window_cmd;
            editor.input_state.reset();
            if ends_visual {
                editor.leave_visual_mode();
            }
        }
        (KeyModifiers::CONTROL, KeyCode::Char(c @ ('a' | 'x')))
            if editor.input_state.partial_key == Some('g') =>
        {
            let count = signed_count(editor.input_state.effective_count());
            editor.input_state.reset();
            editor.remember_operated_area(OperatedArea::AsSelected);
            editor.add_to_selected_numbers(if c == 'a' { count } else { -count }, true);
        }
        _ => handle_parsed_key(editor, key),
    }
}

pub(super) fn handle_parsed_key(editor: &mut Editor, key: KeyEvent) {
    if refuse_record_key(editor, key) {
        return;
    }
    let window_command = editor.input_state.pending_window_cmd;
    // The parser drops the register as it finishes `gp` or `]p`.
    let register = editor.input_state.selected_register;
    let action = editor.input_state.process_normal_key(key);

    if let KeyAction::Pending = action {
        // `gc`, `gu`, `gU`, `g~`, `gq` and `gw` wait for a motion in Normal mode;
        // here the selection is their operand.
        match editor.input_state.pending_operator {
            Some(Operator::Comment) => {
                editor.remember_operated_area(OperatedArea::AsSelected);
                editor.input_state.reset();
                editor.comment_selection();
            }
            Some(Operator::Case(case)) => {
                editor.remember_operated_area(OperatedArea::AsSelected);
                editor.input_state.reset();
                editor.case_visual(case);
            }
            Some(Operator::Format { keep_cursor }) => {
                editor.remember_operated_area(OperatedArea::AsSelected);
                editor.input_state.reset();
                editor.format_selection(keep_cursor);
            }
            Some(Operator::Fold) => {
                editor.remember_operated_area(OperatedArea::AsSelected);
                editor.input_state.reset();
                editor.create_visual_fold();
            }
            _ => {}
        }
        return;
    }
    editor.input_state.reset();

    let max_count = editor.buffer().len_chars().saturating_add(1);
    match action {
        KeyAction::Unknown => editor.fail_command(),
        KeyAction::Motion(motion @ Motion::GoToByte, count) => editor.apply_motion(motion, count),
        KeyAction::Motion(motion, count) => editor.apply_motion(motion, count.min(max_count)),
        KeyAction::JoinLinesNoSpace(_) => {
            editor.remember_operated_area(OperatedArea::AsSelected);
            editor.join_visual(false);
        }
        KeyAction::ReselectVisual => editor.swap_visual_selection(),
        KeyAction::OperatorLine(Operator::Fold, _) => {
            editor.remember_operated_area(OperatedArea::AsSelected);
            editor.create_visual_fold();
        }
        KeyAction::EnterSelect(mode, _) => editor.switch_to_select_mode(mode),
        KeyAction::PasteAfterMove(_)
        | KeyAction::PasteBeforeMove(_)
        | KeyAction::PasteAfterAdjustIndent(_)
        | KeyAction::PasteBeforeAdjustIndent(_) => put(editor, register, &action),

        KeyAction::ScrollCenter(..)
        | KeyAction::Fold(..)
        | KeyAction::ScrollTop(..)
        | KeyAction::ScrollBottom(..)
        | KeyAction::ScrollColumns(_)
        | KeyAction::ScrollHalfScreenColumns(_)
        | KeyAction::ScrollCursorToScreenStart
        | KeyAction::ScrollCursorToScreenEnd
        | KeyAction::SetMark(_)
        | KeyAction::SearchNext(_)
        | KeyAction::SearchPrev(_)
        | KeyAction::EnterSearchForward(_)
        | KeyAction::EnterSearchBackward(_)
        | KeyAction::SearchSelectNext(_)
        | KeyAction::SearchSelectPrev(_)
        | KeyAction::StartRecordMacro(_) => run_normal_action(editor, action, None),

        // Neovim's default `xmap @` / `xmap Q`: linewise Visual mode runs the
        // macro on each selected line instead of extending the selection.
        KeyAction::PlayMacro(register, _) if editor.mode == Mode::VisualLine => {
            play_on_selected_lines(editor, Some(register));
        }
        KeyAction::ReplayLastMacro(_) if editor.mode == Mode::VisualLine => {
            play_on_selected_lines(editor, editor.macros.last_executed());
        }
        KeyAction::ReplayLastRecordedMacro(_) if editor.mode == Mode::VisualLine => {
            play_on_selected_lines(editor, editor.macros.last_recorded());
        }
        KeyAction::RepeatLastExCommand(count) => repeat_ex_command(editor, count),
        KeyAction::ReplayLastMacro(count) if editor.macros.last_executed() == Some(':') => {
            repeat_ex_command(editor, count);
        }
        KeyAction::PlayMacro(..)
        | KeyAction::PlayExpression(_)
        | KeyAction::ReplayLastMacro(_)
        | KeyAction::ReplayLastRecordedMacro(_) => {
            run_normal_action(editor, action, None);
        }

        KeyAction::GotoMarkLine(_)
        | KeyAction::GotoMarkExact(_)
        | KeyAction::JumpToPreviousPosition
        | KeyAction::JumpToPreviousPositionExact
        | KeyAction::JumpToLastChange
        | KeyAction::JumpToLastChangeExact
        | KeyAction::JumpToLastInsert
        | KeyAction::JumpToLastInsertExact
        | KeyAction::JumpToSpecialMark(..) => jump_to_mark(editor, action),

        KeyAction::WindowNext
        | KeyAction::WindowPrev
        | KeyAction::WindowLastAccessed
        | KeyAction::WindowTopLeft
        | KeyAction::WindowBottomRight
        | KeyAction::WindowLeft
        | KeyAction::WindowRight
        | KeyAction::WindowUp
        | KeyAction::WindowDown
        | KeyAction::WindowExchangeNext
        | KeyAction::WindowMoveFarLeft
        | KeyAction::WindowMoveFarRight
        | KeyAction::WindowMoveTop
        | KeyAction::WindowMoveBottom => change_window(editor, action),

        KeyAction::WindowSplitVertical
        | KeyAction::WindowSplitHorizontal
        | KeyAction::WindowNew
        | KeyAction::WindowClose
        | KeyAction::WindowCloseKeepLast
        | KeyAction::WindowCloseOthers
        | KeyAction::WindowRotateDownRight
        | KeyAction::WindowRotateUpLeft => {
            editor.leave_visual_mode();
            run_normal_action(editor, action, None);
        }

        KeyAction::WindowEqualize
        | KeyAction::WindowIncreaseHeight
        | KeyAction::WindowDecreaseHeight
        | KeyAction::WindowIncreaseWidth
        | KeyAction::WindowDecreaseWidth
        | KeyAction::WindowMaximizeHeight
        | KeyAction::WindowMaximizeWidth => run_normal_action(editor, action, None),
        // `<C-w>d` only; `gl` is not a Visual command.
        KeyAction::ShowDiagnosticFloat if window_command => {
            run_normal_action(editor, action, None);
        }

        _ => editor.fail_command(),
    }
}

/// `gp`, `gP`, `]p`, `[p` and the rest. Only plain `P` keeps the registers.
fn put(editor: &mut Editor, register: Option<char>, action: &KeyAction) {
    let put = VisualPut {
        before: matches!(
            action,
            KeyAction::PasteBeforeMove(_) | KeyAction::PasteBeforeAdjustIndent(_)
        ),
        cursor_after: matches!(
            action,
            KeyAction::PasteAfterMove(_) | KeyAction::PasteBeforeMove(_)
        ),
        adjust_indent: matches!(
            action,
            KeyAction::PasteAfterAdjustIndent(_) | KeyAction::PasteBeforeAdjustIndent(_)
        ),
        keep_registers: false,
        count: match action {
            KeyAction::PasteAfterMove(count)
            | KeyAction::PasteBeforeMove(count)
            | KeyAction::PasteAfterAdjustIndent(count)
            | KeyAction::PasteBeforeAdjustIndent(count) => *count,
            _ => 1,
        },
    };
    editor.remember_operated_area(OperatedArea::AsSelected);
    editor.visual_put(register, put);
}

/// `@:` in Visual mode. Linewise runs it on each line, as any `@` does;
/// otherwise the `:` it types brings `'<,'>` along.
fn repeat_ex_command(editor: &mut Editor, count: usize) {
    let linewise = editor.mode == Mode::VisualLine;
    let Some(command) = editor.command_line.last_executed.clone() else {
        if linewise {
            editor.exit_visual_mode();
        }
        run_normal_action(editor, KeyAction::RepeatLastExCommand(count), None);
        return;
    };
    editor.macros.set_last_executed(':');
    editor.dot_repeat.abandon_candidate();
    editor.remember_operated_area(OperatedArea::AsSelected);
    leave_visual_for_command(editor);
    if linewise {
        ex_commands::run_command_line(editor, "'<,'>normal! @:");
    } else {
        ex_commands::repeat_on_selection(editor, &command, count);
    }
}

fn play_on_selected_lines(editor: &mut Editor, register: Option<char>) {
    if register == Some(':') {
        repeat_ex_command(editor, 1);
        return;
    }
    editor.remember_operated_area(OperatedArea::AsSelected);
    let (first, _, last, _) = editor.get_visual_range();
    editor.exit_visual_mode();
    match register {
        Some(register) => play_macro_on_lines(editor, register, first, last),
        None => {
            editor.set_status("No macro recorded");
            editor.fail_command();
        }
    }
}

/// A mark in another file is reached from Normal mode.
fn jump_to_mark(editor: &mut Editor, action: KeyAction) {
    let selection = editor.current_visual_selection();
    let buffer = editor.current_buffer_index();
    run_normal_action(editor, action, None);
    if editor.current_buffer_index() != buffer {
        editor.leave_visual_behind(selection);
    }
}

/// A window on the same buffer takes over the selection, cursor and all.
fn change_window(editor: &mut Editor, action: KeyAction) {
    let selection = editor.current_visual_selection();
    let buffer = editor.current_buffer_index();
    let cursor = editor.cursor;
    run_normal_action(editor, action, None);
    if !editor.mode.is_visual() || editor.current_buffer_index() != buffer {
        editor.leave_visual_behind(selection);
    } else {
        editor.cursor = cursor;
        editor.scroll_to_cursor();
    }
}
