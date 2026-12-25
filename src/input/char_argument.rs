//! The character a key stands for where Vim reads one, after `f`, `t` or `r`.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// `\r` for Enter and Ctrl+M, `\n` for Ctrl+J, which each command reads its
/// own way. None for a key that cancels the command.
pub(crate) fn char_argument(key: KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Tab => Some('\t'),
        KeyCode::Enter => Some('\r'),
        KeyCode::Char(ch) if is_control_chord(key) => match ch.to_ascii_lowercase() {
            'i' => Some('\t'),
            'm' => Some('\r'),
            'j' => Some('\n'),
            // Ctrl+C interrupts, and Ctrl+K starts a digraph, which is not
            // supported.
            'c' | 'k' => None,
            letter @ 'a'..='z' => Some(char::from(letter as u8 - b'a' + 1)),
            _ => None,
        },
        KeyCode::Char(ch) => Some(ch),
        _ => None,
    }
}

/// Whether `key` is Ctrl with one of `letters`.
pub(crate) fn is_control_of(key: KeyEvent, letters: &str) -> bool {
    matches!(key.code, KeyCode::Char(ch)
        if is_control_chord(key) && letters.contains(ch.to_ascii_lowercase()))
}

/// The target of `f`, `F`, `t` and `T`.
pub(crate) fn find_target(key: KeyEvent) -> Option<char> {
    // Vim stores a NUL byte of a line as NL.
    char_argument(key).map(|ch| if ch == '\n' { '\0' } else { ch })
}

/// Ctrl+Alt is AltGr on some terminals, which types a plain character.
fn is_control_chord(key: KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) && !key.modifiers.contains(KeyModifiers::ALT)
}
