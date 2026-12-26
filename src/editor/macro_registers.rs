//! A recorded macro is the text of a register (:h q), and `@` types any
//! register's text (:h @). The keys as they were pressed are kept beside a
//! recording, for what text cannot spell, and are typed while the register
//! still holds that text.

use std::rc::Rc;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Editor, RegisterContent};
use crate::replay::{keys_of_register, text_of_keys};

impl Editor {
    /// `q{register}`. An uppercase register appends to the lowercase one.
    pub(crate) fn start_macro_recording(&mut self, register: char) {
        let so_far = if register.is_ascii_uppercase() {
            self.macro_keys(register.to_ascii_lowercase())
                .map(|keys| keys.to_vec())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        self.macros.start_recording(register, so_far);
    }

    pub(crate) fn stop_macro_recording(&mut self) {
        if let Some((register, keys)) = self.macros.stop_recording() {
            self.store_macro(register, keys);
        }
    }

    /// Put `keys` in `register`. The unnamed register and the clipboard stay
    /// as they are.
    pub(crate) fn store_macro(&mut self, register: char, keys: Vec<KeyEvent>) {
        let content = RegisterContent::Chars(text_of_keys(&keys));
        self.registers.set(Some(register), content);
        self.macros.set_macro(register, keys);
    }

    /// What `@{register}` types, or None when there is nothing in it.
    pub(crate) fn macro_keys(&mut self, register: char) -> Option<Rc<[KeyEvent]>> {
        let recorded = self.macros.get_macro(register).cloned();
        let content = self.content_to_paste(Some(register));
        let keys: Rc<[KeyEvent]> = match (recorded, content) {
            (Some(keys), Some(content)) if text_of_keys(&keys) == content.as_str() => keys.into(),
            (_, Some(content)) => keys_of_register(content.as_str()),
            (Some(keys), None) => keys.into(),
            (None, None) => return None,
        };
        (!keys.is_empty()).then_some(keys)
    }

    /// The macros `@` would still type as they were recorded.
    pub(super) fn current_recordings(&self) -> Vec<(char, Vec<KeyEvent>)> {
        self.macros
            .recorded()
            .into_iter()
            .filter(|(register, keys)| {
                self.registers
                    .get(Some(*register))
                    .is_none_or(|content| content.as_str() == text_of_keys(keys))
            })
            .map(|(register, keys)| (register, keys.to_vec()))
            .collect()
    }

    /// A line break in a register is Vim's NL key, which moves down like `j`
    /// in Normal mode and breaks the line while typing.
    pub(crate) fn line_feed_key(&self, key: KeyEvent) -> KeyEvent {
        if key.code != KeyCode::Char('\n') {
            return key;
        }
        let command = self.mode == super::Mode::Normal || self.mode.is_visual();
        let (code, modifiers) = match command {
            true if self.input_state.is_awaiting_key() => {
                (KeyCode::Char('j'), KeyModifiers::CONTROL)
            }
            true => (KeyCode::Char('j'), KeyModifiers::NONE),
            false => (KeyCode::Enter, KeyModifiers::NONE),
        };
        KeyEvent::new(code, modifiers)
    }
}
