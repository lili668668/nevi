//! The keys Neovim gives a motion to besides letters: `<Space>`, `<BS>`,
//! `CTRL-N`, `CTRL-P`, and the cursor keys with Shift or Control held.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::Motion;

/// The motion of `key`. `line_count` is the count typed, which `<C-Home>` and
/// `<C-End>` read as a line number.
pub(crate) fn cursor_key_motion(key: KeyEvent, line_count: Option<usize>) -> Option<Motion> {
    if key.modifiers.contains(KeyModifiers::ALT) {
        return None;
    }
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    Some(match key.code {
        KeyCode::Right if shift => Motion::WordForward,
        KeyCode::Right if control => Motion::BigWordForward,
        KeyCode::Left if shift => Motion::WordBackward,
        KeyCode::Left if control => Motion::BigWordBackward,
        KeyCode::Home if control => line_count.map_or(Motion::FileStart, Motion::GotoLine),
        KeyCode::End if control => Motion::BufferEnd(line_count),
        KeyCode::Home if shift => Motion::LineStart,
        KeyCode::End if shift => Motion::LineEnd,
        KeyCode::Char(' ') if !control => Motion::NextCharacter,
        KeyCode::Backspace if !control => Motion::PreviousCharacter {
            takes_line_break: false,
        },
        KeyCode::Char('n') if control => Motion::Down,
        KeyCode::Char('p') if control => Motion::Up,
        _ => return None,
    })
}
