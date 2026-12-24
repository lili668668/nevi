use crossterm::event::KeyEvent;
use std::collections::HashMap;

/// Macro recording and playback state
#[derive(Debug, Clone, Default)]
pub struct MacroState {
    /// Stored macros by register (a-z)
    macros: HashMap<char, Vec<KeyEvent>>,
    /// Currently recording to this register (None if not recording)
    recording: Option<char>,
    /// Keys being recorded for the current macro
    current_recording: Vec<KeyEvent>,
    /// Where the command being typed starts in `current_recording`
    command_start: usize,
    /// Where the keys not yet acted on start; unlike `command_start` this
    /// follows the commands typed in Visual and Insert mode
    pending_start: usize,
    /// Last executed macro register (for @@)
    last_executed: Option<char>,
    /// Last register recorded into (for Q)
    last_recorded: Option<char>,
}

impl MacroState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Check if currently recording a macro
    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }

    /// Get the register currently being recorded to
    pub fn recording_register(&self) -> Option<char> {
        self.recording
    }

    /// Start recording a macro to the given register
    ///
    /// An uppercase register (`qA`) appends to the lowercase macro, as in
    /// Vim (`:h q`): the keys recorded so far start with the stored ones.
    pub fn start_recording(&mut self, register: char) {
        self.recording = Some(register);
        self.current_recording = if register.is_ascii_uppercase() {
            self.macros
                .get(&register.to_ascii_lowercase())
                .cloned()
                .unwrap_or_default()
        } else {
            Vec::new()
        };
    }

    /// Stop recording and save the macro
    pub fn stop_recording(&mut self) {
        if let Some(register) = self.recording.take() {
            let register = register.to_ascii_lowercase();
            // An empty recording (`qaq`) empties the register, as in Vim.
            let keys = std::mem::take(&mut self.current_recording);
            self.set_macro(register, keys);
            self.last_recorded = Some(register);
        }
    }

    /// Record a key event (called during recording)
    pub fn record_key(&mut self, key: KeyEvent) {
        if self.recording.is_some() {
            self.current_recording.push(key);
        }
    }

    /// Note that the next recorded key begins a new command
    pub fn mark_command_start(&mut self) {
        self.command_start = self.current_recording.len();
    }

    /// Leave the command being typed, its count included, out of the macro
    pub fn discard_current_command(&mut self) {
        self.current_recording.truncate(self.command_start);
    }

    /// Note that nothing is half typed before the next recorded key
    pub fn mark_pending_start(&mut self) {
        self.pending_start = self.current_recording.len();
    }

    /// Leave the half-typed command out of the macro
    pub fn discard_pending_command(&mut self) {
        self.current_recording.truncate(self.pending_start);
    }

    /// Get a stored macro by register
    pub fn get_macro(&self, register: char) -> Option<&Vec<KeyEvent>> {
        self.macros.get(&register)
    }

    /// Replace a macro's keys directly (macro-lens editing); empty clears it.
    pub fn set_macro(&mut self, register: char, keys: Vec<KeyEvent>) {
        if keys.is_empty() {
            self.macros.remove(&register);
        } else {
            self.macros.insert(register, keys);
        }
    }

    /// All recorded macros, sorted by register for stable display.
    pub fn recorded(&self) -> Vec<(char, &[KeyEvent])> {
        let mut entries: Vec<(char, &[KeyEvent])> = self
            .macros
            .iter()
            .map(|(register, keys)| (*register, keys.as_slice()))
            .collect();
        entries.sort_by_key(|(register, _)| *register);
        entries
    }

    /// Get the last executed macro register
    pub fn last_executed(&self) -> Option<char> {
        self.last_executed
    }

    /// Get the register recorded into last (for Q)
    pub fn last_recorded(&self) -> Option<char> {
        self.last_recorded
    }

    /// Set the last executed macro register
    pub fn set_last_executed(&mut self, register: char) {
        self.last_executed = Some(register);
    }

    /// Check if a register name is valid for macros (a-z)
    pub fn is_valid_register(c: char) -> bool {
        c.is_ascii_lowercase()
    }
}
