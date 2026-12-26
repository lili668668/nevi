use crossterm::event::KeyEvent;
use std::collections::HashMap;

/// Macro recording and playback state
#[derive(Debug, Clone, Default)]
pub struct MacroState {
    /// The keys recorded into each register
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

    /// Start recording into `register`, after the keys `so_far`.
    pub(crate) fn start_recording(&mut self, register: char, so_far: Vec<KeyEvent>) {
        self.recording = Some(register);
        self.current_recording = so_far;
    }

    /// Stop recording, and return the register and what goes into it. An empty
    /// recording (`qaq`) empties the register, as in Vim, and `q"` records into
    /// `"0` while `Q` goes on to play `""`.
    pub(crate) fn stop_recording(&mut self) -> Option<(char, Vec<KeyEvent>)> {
        let register = self.recording.take()?.to_ascii_lowercase();
        self.last_recorded = Some(register);
        let target = if register == '"' { '0' } else { register };
        Some((target, std::mem::take(&mut self.current_recording)))
    }

    /// Record a key event (called during recording)
    pub fn record_key(&mut self, key: KeyEvent) {
        if self.recording.is_some() {
            self.current_recording.push(key);
        }
    }

    /// Take back the key recorded last, which turned out to end the recording
    pub(crate) fn drop_last_key(&mut self) {
        self.current_recording.pop();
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

    /// Whether the macro editor takes this register (a-z)
    pub fn is_valid_register(c: char) -> bool {
        c.is_ascii_lowercase()
    }
}
