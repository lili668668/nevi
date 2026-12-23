use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Neovim treats Shift+Up and Shift+Down as PageUp and PageDown
pub(crate) fn shift_arrow_as_page_key(key: KeyEvent) -> KeyEvent {
    let page_key = match (key.modifiers, key.code) {
        (KeyModifiers::SHIFT, KeyCode::Up) => KeyCode::PageUp,
        (KeyModifiers::SHIFT, KeyCode::Down) => KeyCode::PageDown,
        _ => return key,
    };
    KeyEvent::new(page_key, KeyModifiers::NONE)
}
