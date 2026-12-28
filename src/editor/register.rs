use std::collections::HashMap;

/// Type of register content
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterContent {
    /// Character-wise (inline) content
    Chars(String),
    /// Line-wise content (includes trailing newline semantically)
    Lines(String),
    /// Block-wise content (Vim's `CTRL-V` register): the rows joined by line
    /// breaks, with none after the last, and the block's width in cells.
    Block { text: String, width: usize },
}

/// Check if a register is the black hole register
pub fn is_black_hole_register(name: Option<char>) -> bool {
    matches!(name, Some('_'))
}

/// Registers Vim refuses to delete or yank into
pub fn is_read_only_register(name: Option<char>) -> bool {
    matches!(name, Some('%' | ':' | '.' | '/' | '='))
}

/// Check if a register is a clipboard register
pub fn is_clipboard_register(name: Option<char>) -> bool {
    matches!(name, Some('+') | Some('*'))
}

impl RegisterContent {
    pub fn as_str(&self) -> &str {
        match self {
            RegisterContent::Chars(s) => s,
            RegisterContent::Lines(s) => s,
            RegisterContent::Block { text, .. } => text,
        }
    }

    pub(super) fn with_crlf_as_line_breaks(self) -> Self {
        let breaks = |text: String| text.replace("\r\n", "\n");
        match self {
            Self::Chars(text) => Self::Chars(breaks(text)),
            Self::Lines(text) => Self::Lines(breaks(text)),
            Self::Block { text, width } => Self::Block {
                text: breaks(text),
                width,
            },
        }
    }

    pub fn is_linewise(&self) -> bool {
        matches!(self, RegisterContent::Lines(_))
    }

    /// The content after appending `new` to it, as an uppercase register name
    /// does (:h quote_alpha). Either part being linewise makes the whole
    /// linewise; otherwise the kind already there stays, and a block keeps
    /// its width.
    fn appended(self, new: Self) -> Self {
        use RegisterContent::{Block, Chars, Lines};
        match (self, new) {
            (Lines(old), Lines(new)) => Lines(old + &new),
            (Lines(old), new @ (Chars(_) | Block { .. })) => {
                Lines(format!("{old}{}\n", new.as_str()))
            }
            (old @ (Chars(_) | Block { .. }), Lines(new)) => {
                Lines(format!("{}\n{new}", old.as_str()))
            }
            (Chars(old), new @ (Chars(_) | Block { .. })) => Chars(old + new.as_str()),
            (Block { text, width }, new @ (Chars(_) | Block { .. })) => Block {
                text: format!("{text}\n{}", new.as_str()),
                width,
            },
        }
    }

    pub fn to_shada_entry(&self) -> crate::shada::RegisterEntry {
        let block_width = match self {
            RegisterContent::Block { width, .. } => Some(*width),
            RegisterContent::Chars(_) | RegisterContent::Lines(_) => None,
        };
        crate::shada::RegisterEntry {
            text: self.as_str().to_string(),
            linewise: self.is_linewise(),
            block_width,
        }
    }

    pub fn from_shada_entry(entry: crate::shada::RegisterEntry) -> Self {
        match entry.block_width {
            Some(width) => RegisterContent::Block {
                text: entry.text,
                width,
            },
            None if entry.linewise => RegisterContent::Lines(entry.text),
            None => RegisterContent::Chars(entry.text),
        }
    }
}

/// What goes on the system clipboard. As in Neovim, linewise and blockwise
/// content end with a line break.
fn clipboard_text_for_content(content: &RegisterContent) -> String {
    match content {
        RegisterContent::Chars(text) => text.clone(),
        RegisterContent::Lines(text) if text.ends_with('\n') => text.clone(),
        RegisterContent::Lines(text) => format!("{text}\n"),
        RegisterContent::Block { text, .. } => format!("{text}\n"),
    }
}

fn register_content_from_clipboard_text(text: String) -> Option<RegisterContent> {
    if text.is_empty() {
        None
    } else if text.ends_with('\n') {
        Some(RegisterContent::Lines(text))
    } else {
        Some(RegisterContent::Chars(text))
    }
}

/// Vim-style register system
#[derive(Debug, Clone, Default)]
pub struct Registers {
    /// Named registers (a-z)
    named: HashMap<char, RegisterContent>,
    /// Unnamed register (default for yank/delete)
    unnamed: Option<RegisterContent>,
    /// The unnamed register stays characterwise even if it ends in a line break
    keep_charwise: bool,
    /// Small delete register (for deletes less than one line)
    small_delete: Option<RegisterContent>,
    /// Register 0: the last yank that named no register (:h quote0)
    last_yank: Option<RegisterContent>,
    /// Numbered registers 1-9 (for delete history)
    numbered: [Option<RegisterContent>; 9],
    /// Last clipboard error (for display to user)
    clipboard_error: Option<String>,
    /// Test builds never touch the real clipboard; see `read_clipboard`.
    #[cfg(test)]
    test_clipboard: Option<String>,
    #[cfg(test)]
    test_clipboard_write_error: Option<String>,
}

impl Registers {
    pub fn new() -> Self {
        Self::default()
    }

    /// Get the content of a register
    /// Note: For clipboard registers (+ and *), use get_clipboard() instead
    pub fn get(&self, name: Option<char>) -> Option<&RegisterContent> {
        match name {
            None | Some('"') => self.unnamed.as_ref(),
            Some('-') => self.small_delete.as_ref(),
            Some(c @ 'a'..='z') | Some(c @ 'A'..='Z') => self.named.get(&c.to_ascii_lowercase()),
            Some(c @ '1'..='9') => {
                let idx = c.to_digit(10).unwrap() as usize - 1;
                self.numbered[idx].as_ref()
            }
            Some('0') => self.last_yank.as_ref(),
            Some('_') => {
                // Black hole register - always empty
                None
            }
            Some('+') | Some('*') => {
                // Clipboard registers - handled separately by get_clipboard()
                // Return None here as the caller should use get_clipboard()
                None
            }
            _ => None,
        }
    }

    /// Keep the text just yanked or deleted characterwise when pasting it
    /// back from the clipboard, which otherwise reads a final line break as
    /// linewise.
    pub fn keep_unnamed_charwise(&mut self, name: Option<char>) {
        if !is_black_hole_register(name) && !is_read_only_register(name) {
            self.keep_charwise = true;
        }
    }

    fn set_unnamed(&mut self, content: RegisterContent) {
        self.unnamed = Some(content);
        self.keep_charwise = false;
    }

    /// Get content from the system clipboard. While it still holds the text
    /// Nevi put there, a block or a characterwise text ending in a line break
    /// keeps its kind, as in Neovim.
    pub fn get_clipboard(&mut self) -> Option<RegisterContent> {
        match self.read_clipboard() {
            Ok(text) => {
                self.clipboard_error = None;
                text.and_then(|text| self.content_from_clipboard_text(text))
            }
            Err(e) => {
                self.clipboard_error = Some(e);
                None
            }
        }
    }

    fn content_from_clipboard_text(&self, text: String) -> Option<RegisterContent> {
        match &self.unnamed {
            Some(own)
                if (self.keep_charwise || matches!(own, RegisterContent::Block { .. }))
                    && clipboard_text_for_content(own) == text =>
            {
                Some(own.clone())
            }
            _ => register_content_from_clipboard_text(text),
        }
    }

    /// Set content to the system clipboard
    pub fn set_clipboard(&mut self, content: &RegisterContent) {
        let text = clipboard_text_for_content(content);
        self.clipboard_error = self.write_clipboard(text).err();
    }

    #[cfg(not(test))]
    fn read_clipboard(&mut self) -> Result<Option<String>, String> {
        let mut clipboard =
            arboard::Clipboard::new().map_err(|e| format!("Clipboard unavailable: {e}"))?;
        let text = clipboard
            .get_text()
            .map_err(|e| format!("Clipboard read failed: {e}"))?;
        Ok(Some(text))
    }

    #[cfg(not(test))]
    fn write_clipboard(&mut self, text: String) -> Result<(), String> {
        let mut clipboard =
            arboard::Clipboard::new().map_err(|e| format!("Clipboard unavailable: {e}"))?;
        clipboard
            .set_text(text)
            .map_err(|e| format!("Clipboard write failed: {e}"))
    }

    /// Tests run in parallel, and parallel access to the real macOS
    /// pasteboard crashes the test binary (SIGSEGV in arboard). It would
    /// also overwrite whatever the developer had copied.
    #[cfg(test)]
    fn read_clipboard(&mut self) -> Result<Option<String>, String> {
        Ok(self.test_clipboard.clone())
    }

    #[cfg(test)]
    fn write_clipboard(&mut self, text: String) -> Result<(), String> {
        if let Some(error) = &self.test_clipboard_write_error {
            return Err(error.clone());
        }
        self.test_clipboard = Some(text);
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn fail_clipboard_writes(&mut self, error: &str) {
        self.test_clipboard_write_error = Some(error.to_string());
    }

    /// Take any clipboard error (clears it after returning)
    pub fn take_clipboard_error(&mut self) -> Option<String> {
        self.clipboard_error.take()
    }

    /// Restore "0 or a delete-history register from persisted state. Only
    /// shada apply uses this: `set` deliberately excludes "1-"9 because the
    /// shift logic in the delete path owns those slots during normal editing.
    pub fn restore_numbered(&mut self, digit: char, content: RegisterContent) {
        match digit.to_digit(10) {
            Some(0) => self.last_yank = Some(content),
            Some(idx @ 1..=9) => self.numbered[idx as usize - 1] = Some(content),
            _ => {}
        }
    }

    pub fn set(&mut self, name: Option<char>, content: RegisterContent) {
        match name {
            None | Some('"') => {
                self.set_unnamed(content);
            }
            Some('-') => {
                self.small_delete = Some(content);
            }
            Some('_') => {
                // Black hole register - discard content
            }
            Some('+') | Some('*') => {
                // Clipboard registers
                self.set_clipboard(&content);
            }
            Some(c @ 'a'..='z') => {
                self.named.insert(c, content);
            }
            Some(c @ 'A'..='Z') => {
                let lower = c.to_ascii_lowercase();
                let appended = match self.named.remove(&lower) {
                    Some(old) => old.appended(content),
                    None => content,
                };
                self.named.insert(lower, appended);
            }
            Some(c @ '1'..='9') => {
                self.numbered[c as usize - '1' as usize] = Some(content);
            }
            Some('0') => {
                self.last_yank = Some(content);
            }
            _ => {
                // For other registers, just set unnamed
                self.set_unnamed(content);
            }
        }
    }

    /// Set content from a yank operation (also updates unnamed register)
    /// Note: Always syncs with system clipboard for modern UX (like clipboard=unnamedplus)
    pub fn yank(&mut self, name: Option<char>, content: RegisterContent) {
        // Black hole register discards content
        if is_black_hole_register(name) || is_read_only_register(name) {
            return;
        }

        // Clipboard registers
        if is_clipboard_register(name) {
            self.set_clipboard(&content);
            self.set_unnamed(content);
            return;
        }

        // Always update unnamed register
        self.set_unnamed(content.clone());

        // Always sync with system clipboard (modern behavior like clipboard=unnamedplus)
        self.set_clipboard(&content);

        // Also update named register if specified
        if let Some(c) = name {
            if c != '"' {
                self.set_named(c, content);
                return;
            }
        }
        self.last_yank = Some(content);
    }

    /// Set content from a delete operation (updates numbered registers)
    /// Note: Always syncs with system clipboard for modern UX (like clipboard=unnamedplus)
    pub fn delete(&mut self, name: Option<char>, content: RegisterContent, is_small: bool) {
        // Black hole register discards content and doesn't update any registers
        if is_black_hole_register(name) || is_read_only_register(name) {
            return;
        }

        // Clipboard registers
        if is_clipboard_register(name) {
            self.set_clipboard(&content);
            self.set_unnamed(content.clone());
            if !is_small {
                self.shift_into_numbered(content);
            }
            return;
        }

        // Always update unnamed register
        self.set_unnamed(content.clone());

        // Always sync with system clipboard (modern behavior like clipboard=unnamedplus)
        self.set_clipboard(&content);

        if name == Some('"') {
            // Vim quirk: naming the unnamed register (`""dd`, `""x`) also
            // writes "0, and a delete that is not small still shifts into "1.
            self.last_yank = Some(content.clone());
            if !is_small {
                self.shift_into_numbered(content);
            }
        } else if let Some(c) = name {
            // A delete of more than one line also goes to "1, whatever
            // register was named (:h quote_number).
            self.set_named(c, content.clone());
            if !is_small {
                self.shift_into_numbered(content);
            }
        } else if is_small {
            // Small deletes go to the small delete register
            self.small_delete = Some(content);
        } else {
            self.shift_into_numbered(content);
        }
    }

    /// `"1` also takes a delete within one line made with `%`, `(`, `)`, `{`
    /// or `}` (:h quote_number).
    pub fn number_small_delete(&mut self, name: Option<char>, content: RegisterContent) {
        if !is_black_hole_register(name) && !is_read_only_register(name) {
            self.shift_into_numbered(content);
        }
    }

    fn shift_into_numbered(&mut self, content: RegisterContent) {
        self.numbered.rotate_right(1);
        self.numbered[0] = Some(content);
    }

    /// Write a register a command named. After an append the unnamed register
    /// holds everything the register does.
    fn set_named(&mut self, name: char, content: RegisterContent) {
        self.set(Some(name), content);
        if name.is_ascii_uppercase()
            && let Some(all) = self.get(Some(name)).cloned()
        {
            self.set_clipboard(&all);
            self.set_unnamed(all);
        }
    }

    /// Get content for a register, including clipboard support
    /// This is the main method to use for getting register content
    /// Note: For unnamed register, checks system clipboard first for modern UX
    pub fn get_content(&mut self, name: Option<char>) -> Option<RegisterContent> {
        if is_clipboard_register(name) {
            self.get_clipboard()
        } else if name.is_none() || name == Some('"') {
            // For unnamed register, try system clipboard first (modern behavior)
            // This allows pasting content copied from external apps
            self.get_clipboard().or_else(|| self.get(name).cloned())
        } else {
            self.get(name).cloned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        RegisterContent, Registers, clipboard_text_for_content,
        register_content_from_clipboard_text,
    };

    #[test]
    fn register_zero_keeps_the_last_plain_yank() {
        let mut registers = Registers::new();
        registers.yank(None, RegisterContent::Chars("kept".to_string()));
        // Deletes and yanks into a named, clipboard or black hole register
        // leave "0 alone (:h quote0).
        registers.delete(None, RegisterContent::Lines("gone\n".to_string()), false);
        registers.yank(Some('a'), RegisterContent::Chars("named".to_string()));
        registers.yank(Some('+'), RegisterContent::Chars("clip".to_string()));
        registers.yank(Some('_'), RegisterContent::Chars("void".to_string()));

        assert_eq!(
            registers.get(Some('0')),
            Some(&RegisterContent::Chars("kept".to_string()))
        );
    }

    #[test]
    fn linewise_clipboard_round_trip_preserves_shape_without_final_newline() {
        let serialized = clipboard_text_for_content(&RegisterContent::Lines("abc".to_string()));

        assert_eq!(serialized, "abc\n");
        assert_eq!(
            register_content_from_clipboard_text(serialized),
            Some(RegisterContent::Lines("abc\n".to_string()))
        );
    }

    #[test]
    fn characterwise_clipboard_round_trip_does_not_add_a_newline() {
        let serialized = clipboard_text_for_content(&RegisterContent::Chars("abc".to_string()));

        assert_eq!(serialized, "abc");
        assert_eq!(
            register_content_from_clipboard_text(serialized),
            Some(RegisterContent::Chars("abc".to_string()))
        );
    }

    #[test]
    fn linewise_clipboard_text_does_not_duplicate_an_existing_newline() {
        let serialized = clipboard_text_for_content(&RegisterContent::Lines("abc\n".to_string()));

        assert_eq!(serialized, "abc\n");
    }

    #[test]
    fn a_block_stays_a_block_while_the_clipboard_holds_what_was_copied() {
        let block = RegisterContent::Block {
            text: "ab\ncd".to_string(),
            width: 2,
        };
        for name in [None, Some('+'), Some('*')] {
            let mut registers = Registers::new();
            registers.yank(name, block.clone());

            assert_eq!(registers.test_clipboard.as_deref(), Some("ab\ncd\n"));
            assert_eq!(registers.get_content(None), Some(block.clone()));
            assert_eq!(registers.get_content(Some('+')), Some(block.clone()));
        }
    }

    #[test]
    fn a_clipboard_changed_elsewhere_is_no_longer_a_block() {
        let mut registers = Registers::new();
        registers.yank(
            None,
            RegisterContent::Block {
                text: "ab\ncd".to_string(),
                width: 2,
            },
        );
        registers.test_clipboard = Some("other\ntext".to_string());

        assert_eq!(
            registers.get_content(None),
            Some(RegisterContent::Chars("other\ntext".to_string()))
        );
    }
}
