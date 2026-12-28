//! The keys of Insert and Replace mode that type or move (`:h
//! ins-special-keys`).

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{finish_cursor_key_while_typing, literal_of, retype_key};
use crate::editor::{Editor, ExpressionRegisterTarget, Typed, TypingMove};
use crate::input::Motion;
use crate::input::literal_key::LiteralKey;

/// The key `CTRL-V` waits for, which is read before any mapping. False when
/// none was waiting.
pub(super) fn handle_literal_key(editor: &mut Editor, key: KeyEvent) -> bool {
    if !editor.pending_insert_literal {
        return false;
    }
    let Some((ch, retype)) = literal_of(&mut editor.insert_literal_key, key) else {
        return true;
    };
    editor.pending_insert_literal = false;
    if let Some(ch) = ch {
        type_literal(editor, ch);
    }
    if retype {
        retype_key(editor, key);
    }
    true
}

fn type_literal(editor: &mut Editor, ch: char) {
    editor.type_in_insert(Typed::Literal(ch));
    editor.dot_repeat.redo_literal(ch);
}

/// The key after `CTRL-R` or `CTRL-G`. False when neither was waiting.
pub(super) fn handle_argument_key(editor: &mut Editor, key: KeyEvent) -> bool {
    if editor.pending_insert_register {
        handle_register_key(editor, key);
    } else if editor.pending_insert_ctrl_g {
        handle_ctrl_g_key(editor, key);
    } else {
        return false;
    }
    true
}

fn handle_register_key(editor: &mut Editor, key: KeyEvent) {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    match key.code {
        KeyCode::Char('r') if control => {
            editor.insert_register_literal = true;
            return;
        }
        KeyCode::Char('o') if control => editor.insert_register_put = Some(false),
        KeyCode::Char('p') if control => editor.insert_register_put = Some(true),
        KeyCode::Char('[' | 'c') if control => editor.insert_register_put = None,
        KeyCode::Char(register) => {
            editor.pending_insert_register = false;
            match editor.insert_register_put.take() {
                Some(fix_indent) => editor.type_in_insert(Typed::Put {
                    register,
                    fix_indent,
                }),
                None if register == '.' => {
                    if let Some(keys) = type_last_insert(editor) {
                        editor.dot_repeat.record_register(keys);
                    }
                }
                None if register == '=' => {
                    editor.start_expression_register(ExpressionRegisterTarget::Insert);
                }
                None => {
                    if let Some(typed) = editor.register_as_typed(register) {
                        editor.type_in_insert(typed.clone());
                        editor.dot_repeat.record_register(vec![typed]);
                    }
                }
            }
            return;
        }
        _ => editor.insert_register_put = None,
    }
    if editor.insert_register_put.is_none() {
        editor.pending_insert_register = false;
    }
}

fn handle_ctrl_g_key(editor: &mut Editor, key: KeyEvent) {
    editor.pending_insert_ctrl_g = false;
    let movement = match key.code {
        KeyCode::Char('u') if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            editor.sync_undo_while_typing();
            return;
        }
        KeyCode::Char('j') | KeyCode::Down => TypingMove::DownToInsertStart,
        KeyCode::Char('k') | KeyCode::Up => TypingMove::UpToInsertStart,
        _ => return,
    };
    editor.dot_repeat.replace_last_key(&[]);
    editor.dot_repeat.replace_last_key(&[key]);
    move_while_typing(editor, movement);
}

fn move_while_typing(editor: &mut Editor, movement: TypingMove) {
    let previous = editor.cursor;
    if editor.move_while_typing(movement) {
        finish_cursor_key_while_typing(editor, previous, 'i');
    } else {
        editor.dot_repeat.replace_last_key(&[]);
    }
}

/// A key of Insert or Replace mode. Ctrl chords with no meaning type nothing;
/// Ctrl+Alt is AltGr on some terminals, which types a character.
pub(super) fn handle_typing_key(editor: &mut Editor, key: KeyEvent) {
    let remapped = std::mem::take(&mut editor.insert_key_remapped);
    let control =
        key.modifiers.contains(KeyModifiers::CONTROL) && !key.modifiers.contains(KeyModifiers::ALT);
    let by_word = key
        .modifiers
        .intersects(KeyModifiers::SHIFT | KeyModifiers::CONTROL);
    match key.code {
        KeyCode::Char(ch) if control => {
            handle_control_key(editor, ch.to_ascii_lowercase(), remapped)
        }
        KeyCode::Esc => editor.enter_normal_mode(),
        KeyCode::Backspace => editor.type_in_insert(Typed::Backspace),
        KeyCode::Enter => editor.type_in_insert(Typed::Newline),
        KeyCode::Tab => editor.type_in_insert(Typed::Tab),
        KeyCode::Delete => editor.type_in_insert(Typed::Delete),
        KeyCode::Insert => editor.type_in_insert(Typed::ToggleReplace),
        KeyCode::Left if by_word => move_while_typing(editor, TypingMove::WordBack),
        KeyCode::Right if by_word => move_while_typing(editor, TypingMove::WordForward),
        KeyCode::Left => move_while_typing(editor, TypingMove::Left),
        KeyCode::Right => move_while_typing(editor, TypingMove::Right),
        KeyCode::Up => move_while_typing(editor, TypingMove::Up),
        KeyCode::Down => move_while_typing(editor, TypingMove::Down),
        KeyCode::Home if control => move_while_typing(editor, TypingMove::BufferStart),
        KeyCode::End if control => move_while_typing(editor, TypingMove::BufferEnd),
        KeyCode::Home => move_while_typing(editor, TypingMove::LineStart),
        KeyCode::End => move_while_typing(editor, TypingMove::LineEnd),
        KeyCode::PageUp if key.modifiers.is_empty() => {
            super::scroll_page_key_while_typing(editor, Motion::PageUp);
        }
        KeyCode::PageDown if key.modifiers.is_empty() => {
            super::scroll_page_key_while_typing(editor, Motion::PageDown);
        }
        KeyCode::Char(ch) if !ch.is_control() => editor.type_in_insert(Typed::Char(ch)),
        _ => {}
    }
}

fn handle_control_key(editor: &mut Editor, ch: char, remapped: bool) {
    match ch {
        '[' | 'c' => editor.enter_normal_mode(),
        'h' => editor.type_in_insert(Typed::Backspace),
        'j' | 'm' => editor.type_in_insert(Typed::Newline),
        'i' => editor.type_in_insert(Typed::Tab),
        'w' => editor.type_erasing_key(Typed::DeleteWord, remapped),
        'u' => editor.type_erasing_key(Typed::DeleteLine, remapped),
        't' => editor.type_in_insert(Typed::Indent),
        'd' => type_dedent(editor),
        'a' | '@' | ' ' => {
            if let Some(keys) = type_last_insert(editor) {
                editor.dot_repeat.record_typed(keys);
            }
            if ch != 'a' {
                editor.enter_normal_mode();
            }
        }
        'r' => {
            editor.pending_insert_register = true;
            editor.insert_register_put = None;
            editor.insert_register_literal = false;
        }
        'v' | 'q' => {
            editor.pending_insert_literal = true;
            editor.insert_literal_key = LiteralKey::default();
        }
        'g' => editor.pending_insert_ctrl_g = true,
        'e' | 'y' => type_adjacent_char(editor, ch == 'y'),
        'o' => {
            editor
                .dot_repeat
                .replace_last_key(&[KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)]);
            editor.start_one_command();
        }
        _ => {}
    }
}

fn type_dedent(editor: &mut Editor) {
    let typed = if editor.just_typed('0') {
        Typed::DropIndent { restore: false }
    } else if editor.just_typed('^') {
        Typed::DropIndent { restore: true }
    } else {
        Typed::Dedent
    };
    editor.type_in_insert(typed);
}

/// `CTRL-A` types the last insert again (:h i_CTRL-A).
fn type_last_insert(editor: &mut Editor) -> Option<Vec<Typed>> {
    let keys = editor.last_insert_keys()?;
    for typed in &keys {
        editor.type_in_insert(typed.clone());
    }
    Some(keys)
}

/// `CTRL-E` and `CTRL-Y`: `.` types the character, not the key.
fn type_adjacent_char(editor: &mut Editor, above: bool) {
    match editor.char_from_adjacent_line(above) {
        Some(ch) => {
            editor.type_in_insert(Typed::Literal(ch));
            editor.dot_repeat.record_typed(vec![Typed::Literal(ch)]);
        }
        None => editor.dot_repeat.replace_last_key(&[]),
    }
}
