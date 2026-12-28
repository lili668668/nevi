//! What is typed in Insert and Replace mode. As in Vim's redo buffer the keys
//! are kept rather than the text they made, so a count, `".p` and `CTRL-A`
//! type them again (`:h quote.`).

use super::newline::LineBreak;
use super::text_object::{Pos, Walker, char_class};
use super::{Change, Cursor, Editor, Mode, RegisterContent};
use crate::indent::indent_of_width;
use crate::screen_column::column_after;

/// One thing typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typed {
    /// A character from the keyboard, which auto pairs and the indent of a
    /// closing bracket apply to.
    Char(char),
    /// A character put as it is, as `CTRL-V`, `CTRL-Y` and `CTRL-E` give it.
    Literal(char),
    /// The text `CTRL-R` read from a register.
    Register(String),
    /// The text `CTRL-R CTRL-R` read, where a CR stays a character.
    LiteralRegister(String),
    /// Text pasted into the terminal.
    Paste(String),
    /// `CTRL-R CTRL-O` and `CTRL-R CTRL-P`, which read their register again
    /// each time.
    Put {
        register: char,
        fix_indent: bool,
    },
    Newline,
    Tab,
    Backspace,
    Delete,
    DeleteWord,
    DeleteLine,
    Indent,
    Dedent,
    /// `0 CTRL-D` and `^ CTRL-D`: the typed character goes with all the indent,
    /// which `^` gives back to the next line.
    DropIndent {
        restore: bool,
    },
    /// `<Insert>`.
    ToggleReplace,
}

/// A key that moves the cursor while typing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypingMove {
    Left,
    Right,
    Up,
    Down,
    LineStart,
    LineEnd,
    BufferStart,
    BufferEnd,
    WordBack,
    WordForward,
    /// `CTRL-G k` and `CTRL-G j`: a line up or down, to the column where the
    /// insert started.
    UpToInsertStart,
    DownToInsertStart,
}

/// The insert or replace session in progress.
#[derive(Debug, Default)]
pub(super) struct InsertSession {
    typed: Vec<Typed>,
    /// Where Insert mode was entered, which `CTRL-W` and `CTRL-U` stop at
    /// once. Unlike `'[` it stays when the cursor is moved.
    stop_at: (usize, usize),
    pub(super) count: usize,
    /// `o` or `O` opened a line, which a count does again.
    pub(super) opened_line: bool,
    /// The cursor was moved, or `CTRL-O` came back: until something is typed
    /// this is no change.
    pub(super) resumed: bool,
    /// The line was saved for `U`, which happens once until the cursor moves
    /// or `CTRL-U` or `CTRL-W` is typed, which Neovim maps to start with
    /// `CTRL-G u`, neither of which `.` types again.
    pub(super) line_saved: bool,
    /// The indent `^ CTRL-D` took away.
    restore_indent: Option<String>,
}

impl InsertSession {
    pub(super) fn new(stop_at: (usize, usize)) -> Self {
        Self {
            stop_at,
            count: 1,
            ..Self::default()
        }
    }
}

impl Editor {
    /// Do what was typed and remember it.
    pub(crate) fn type_in_insert(&mut self, typed: Typed) {
        let nothing_before = self.cursor == Cursor { line: 0, col: 0 }
            && matches!(
                typed,
                Typed::Backspace | Typed::DeleteWord | Typed::DeleteLine
            );
        if nothing_before || self.reject_read_only_edit() {
            return;
        }
        if typed != Typed::ToggleReplace {
            self.save_typing_line();
        }
        self.perform_typed(&typed);
        self.insert_session.typed.push(typed);
        self.scroll_to_cursor();
    }

    /// `CTRL-W` and `CTRL-U` as a key. Neovim maps both to start with `CTRL-G
    /// u` (:h i_CTRL-W-default), so each begins a change of its own to undo.
    /// The keys of a mapping and of `.` are not mapped, nor is what the user's
    /// own insert mapping gives, which `remapped` says.
    pub(crate) fn type_erasing_key(&mut self, typed: Typed, remapped: bool) {
        if self.applies_mappings() && !remapped {
            self.sync_undo_while_typing();
        }
        self.type_in_insert(typed);
    }

    /// `CTRL-G u`, which splits even the one change that a macro, a mapping
    /// or an Ex command line makes. `.` does not type it again.
    pub(crate) fn sync_undo_while_typing(&mut self) {
        if !self.dot_repeat.is_replaying() {
            self.undo_stack.sync_step();
        }
        self.break_undo_while_typing();
    }

    /// Remember something another path already did.
    pub(crate) fn note_typed(&mut self, typed: Typed) {
        self.insert_session.typed.push(typed);
    }

    /// The last thing typed was `ch`, and it is still in front of the cursor.
    pub(crate) fn just_typed(&self, ch: char) -> bool {
        self.insert_session.typed.last() == Some(&Typed::Char(ch))
            && self.cursor.col > 0
            && self.buffer().char_at(self.cursor.line, self.cursor.col - 1) == Some(ch)
    }

    fn perform_typed(&mut self, typed: &Typed) {
        let replacing = self.mode == Mode::Replace;
        match typed {
            Typed::Char(ch) | Typed::Literal(ch) if replacing => self.replace_mode_char(*ch),
            Typed::Char(ch) => self.type_char(*ch),
            Typed::Literal(ch) => self.insert_text_at_cursor(ch.encode_utf8(&mut [0; 4])),
            Typed::Register(text) => self.type_register(text, &['\n', '\r', '\t']),
            Typed::LiteralRegister(text) => self.type_register(text, &['\n', '\t']),
            Typed::Paste(text) if replacing => {
                for ch in text.chars() {
                    self.replace_mode_char(ch);
                }
            }
            Typed::Paste(text) => self.insert_text_at_cursor(text),
            Typed::Put {
                register,
                fix_indent,
            } => self.put_register_while_typing(*register, *fix_indent),
            Typed::Newline => self.type_newline(LineBreak::Typed),
            Typed::Tab => self.type_tab(),
            Typed::Backspace if replacing => self.replace_mode_backspace(),
            Typed::Backspace => self.type_backspace(),
            Typed::Delete => self.type_delete(),
            Typed::DeleteWord => self.delete_back_while_typing(true),
            Typed::DeleteLine => self.delete_back_while_typing(false),
            Typed::Indent | Typed::Dedent => self.shift_while_typing(typed),
            Typed::DropIndent { restore } => self.drop_indent(*restore),
            Typed::ToggleReplace => {
                self.mode = if replacing {
                    Mode::Insert
                } else {
                    Mode::Replace
                };
            }
        }
    }

    /// A typed character, with Nevi's auto pairs.
    fn type_char(&mut self, ch: char) {
        if self.settings.editor.auto_pairs {
            let next = self.buffer().char_at(self.cursor.line, self.cursor.col);
            if matches!(ch, ')' | ']' | '}' | '"' | '\'' | '`') && next == Some(ch) {
                self.cursor.col = self.buffer().char_end(self.cursor.line, self.cursor.col);
                return;
            }
            if let Some(close) = closing_pair(ch) {
                self.insert_char(ch);
                self.insert_char(close);
                self.cursor.col = self.cursor.col.saturating_sub(1);
                return;
            }
        }
        self.insert_char(ch);
    }

    /// Put the text in as it stands, but type the `keys` found in it: a line
    /// break, which indents, for `\n` and, unless it is literal, `\r`
    /// (:h i_CTRL-R), and `<Tab>`, which goes to the next tab stop.
    fn type_register(&mut self, text: &str, keys: &[char]) {
        for part in text.split_inclusive(keys) {
            let plain = part.trim_end_matches(keys);
            if self.mode == Mode::Replace {
                for ch in plain.chars() {
                    self.replace_mode_char(ch);
                }
            } else if !plain.is_empty() {
                self.insert_text_at_cursor(plain);
            }
            match part[plain.len()..].chars().next() {
                Some('\t') => self.type_tab(),
                Some(_) => self.type_newline(LineBreak::Register),
                None => {}
            }
        }
    }

    fn type_newline(&mut self, kind: LineBreak) {
        if self.mode == Mode::Replace {
            let kind = match kind {
                LineBreak::Typed => LineBreak::Replacing,
                other => other,
            };
            self.replace_mode_newline(kind);
        } else {
            self.break_line(kind);
        }
        if let Some(indent) = self.insert_session.restore_indent.take() {
            self.set_indent_while_typing(&indent);
        }
    }

    /// `<Tab>` goes to the next tab stop, counted in screen columns.
    fn type_tab(&mut self) {
        let tab_width = self.get_effective_tab_width().max(1);
        let spaces = tab_width - self.cursor_screen_column() % tab_width;
        if self.mode == Mode::Replace {
            self.replace_mode_char(' ');
            for _ in 1..spaces {
                self.replace_mode_insert(' ');
            }
        } else {
            self.insert_text_at_cursor(&" ".repeat(spaces));
        }
    }

    /// `<BS>`: joins lines at the start of one, takes a 'shiftwidth' away in
    /// the indent ('smarttab'), and both characters of an empty auto pair.
    fn type_backspace(&mut self) {
        let Cursor { line, col } = self.cursor;
        if col == 0 {
            if line > 0 {
                self.move_insert_start_up();
                self.delete_char_before();
            }
        } else if self.settings.editor.auto_pairs && self.cursor_is_inside_empty_pair() {
            let past = self.buffer().char_end(line, col);
            self.delete_typed_chars(line, col - 1, past - (col - 1));
            self.cursor.col -= 1;
        } else if self.cursor_is_in_indent() {
            let target = self.previous_indent_stop();
            while self.cursor.col > 0
                && self.cursor_screen_column() > target
                && self.char_before_cursor().is_some_and(is_blank)
            {
                self.delete_char_before();
            }
            let short = target.saturating_sub(self.cursor_screen_column());
            if short > 0 {
                self.insert_text_at_cursor(&" ".repeat(short));
            }
        } else {
            self.delete_char_before();
        }
    }

    /// Where `<BS>` in the indent goes back to.
    pub(super) fn previous_indent_stop(&self) -> usize {
        let tab_width = self.get_effective_tab_width().max(1);
        self.cursor_screen_column().saturating_sub(1) / tab_width * tab_width
    }

    pub(super) fn cursor_is_in_indent(&self) -> bool {
        self.text_chars(self.cursor.line)
            .take(self.cursor.col)
            .all(is_blank)
    }

    fn cursor_is_inside_empty_pair(&self) -> bool {
        let Cursor { line, col } = self.cursor;
        let buffer = self.buffer();
        col > 0
            && buffer
                .char_at(line, col - 1)
                .and_then(closing_pair)
                .is_some_and(|close| buffer.char_at(line, col) == Some(close))
    }

    /// The first code point of the character before the cursor.
    fn char_before_cursor(&self) -> Option<char> {
        let Cursor { line, col } = self.cursor;
        let buffer = self.buffer();
        (col > 0).then(|| buffer.char_at(line, buffer.col_backward(line, col, 1)))?
    }

    /// Joining the line the insert started on with the one above moves the
    /// start there.
    pub(super) fn move_insert_start_up(&mut self) {
        let line = self.cursor.line;
        if line == 0 {
            return;
        }
        let end_above = (line - 1, self.buffer().line_len(line - 1));
        if self.insert_session_start.0 == line {
            self.insert_session_start = end_above;
        }
        if self.insert_session.stop_at.0 == line {
            self.insert_session.stop_at = end_above;
        }
    }

    /// `<Del>`: the character under the cursor, or the line break after it.
    fn type_delete(&mut self) {
        let Cursor { line, col } = self.cursor;
        if col < self.buffer().line_len(line) {
            let past = self.buffer().char_end(line, col);
            self.delete_typed_chars(line, col, past - col);
        } else if line + 1 < self.buffer().addressable_line_count() {
            self.record_change(Change::delete(line, col, "\n".to_string()));
            self.buffers[self.current_buffer_idx].delete_char(line, col);
        }
    }

    fn delete_typed_chars(&mut self, line: usize, col: usize, count: usize) {
        let text: String = self.text_chars(line).skip(col).take(count).collect();
        self.record_change(Change::delete(line, col, text.clone()));
        self.buffers[self.current_buffer_idx].apply_change(line, col, &text, "");
    }

    /// `CTRL-W` takes the word before the cursor and `CTRL-U` the line. Both
    /// stop where the insert started, and `CTRL-U` at the indent first (:h
    /// i_CTRL-W, :h i_CTRL-U).
    fn delete_back_while_typing(&mut self, word: bool) {
        if self.mode == Mode::Replace && self.cursor.line > self.insert_session.stop_at.0 {
            self.forget_last_line_break();
        }
        if self.cursor.col == 0 {
            if self.mode == Mode::Replace {
                self.replace_mode_backspace();
            } else {
                self.type_backspace();
            }
            return;
        }
        let indent = if !word && self.settings.editor.auto_indent {
            let blanks = self.buffer().get_line_indent(self.cursor.line).len();
            Some(blanks).filter(|&blanks| blanks < self.cursor.col)
        } else {
            None
        };
        let stop = indent.unwrap_or(0);
        let mut word_class = None;
        while let Some(ch) = self.char_before_cursor() {
            if word {
                let class = match ch.is_ascii_whitespace() {
                    true => 0,
                    false => char_class(ch),
                };
                match word_class {
                    None if class != 0 => word_class = Some(class),
                    Some(first) if first != class => break,
                    _ => {}
                }
            }
            if self.mode == Mode::Replace {
                self.replace_mode_restore();
            } else {
                self.delete_char_before();
            }
            let start = (self.cursor.line, self.cursor.col);
            if self.cursor.col <= stop || start == self.insert_session.stop_at {
                break;
            }
        }
    }

    pub(super) fn set_indent_while_typing(&mut self, indent: &str) {
        let line = self.cursor.line;
        let old = self.buffer().get_line_indent(line);
        self.record_change(Change::new(line, 0, old.clone(), indent.to_string()));
        self.buffers[self.current_buffer_idx].apply_change(line, 0, &old, indent);
        self.cursor.col = (self.cursor.col + indent.len()).saturating_sub(old.len());
    }

    fn drop_indent(&mut self, restore: bool) {
        if self.mode == Mode::Replace {
            self.replace_mode_restore();
        } else {
            self.delete_char_before();
        }
        if restore {
            self.insert_session.restore_indent =
                Some(self.buffer().get_line_indent(self.cursor.line));
        }
        self.set_indent_while_typing("");
    }

    /// `CTRL-R CTRL-O` puts the register in front of the cursor as `P` would,
    /// and `CTRL-R CTRL-P` gives it the indent of the line as `[P` does.
    fn put_register_while_typing(&mut self, register: char, fix_indent: bool) {
        let Some(content) = self.content_to_paste(Some(register)) else {
            return;
        };
        let linewise = matches!(content, RegisterContent::Lines(_));
        let mut text = match content {
            RegisterContent::Chars(text)
            | RegisterContent::Lines(text)
            | RegisterContent::Block { text, .. } => text,
        };
        let line = self.cursor.line;
        if fix_indent {
            text = self.with_indent_of_line(&text, linewise, line);
        }
        if linewise {
            self.record_change(Change::insert(line, 0, text.clone()));
            self.buffers[self.current_buffer_idx].insert_str(line, 0, &text);
            self.cursor.line = line + text.matches('\n').count();
            self.cursor.col = 0;
        } else {
            self.insert_text_at_cursor(&text);
        }
    }

    /// `text` moved so that its first line has the indent of `line`. Text put
    /// inside a line keeps its first line where the cursor is.
    fn with_indent_of_line(&self, text: &str, linewise: bool, line: usize) -> String {
        let tab_width = self.get_effective_tab_width().max(1);
        let width = |text: &str| {
            let blanks = text.chars().take_while(|&ch| is_blank(ch));
            column_after(0, blanks, tab_width)
        };
        let target = width(&self.buffer().get_line_indent(line));
        let kept = usize::from(!linewise);
        let source = text.split_inclusive('\n').nth(kept).map_or(0, width);
        text.split_inclusive('\n')
            .enumerate()
            .map(|(index, part)| {
                let body = part.trim_start_matches([' ', '\t']);
                if index < kept || body.is_empty() || body == "\n" {
                    return part.to_string();
                }
                let blanks = &part[..part.len() - body.len()];
                let shifted = (width(blanks) + target).saturating_sub(source);
                format!("{}{body}", indent_of_width(blanks, shifted, tab_width))
            })
            .collect()
    }

    /// A key moved the cursor, which ends the change made so far.
    pub(crate) fn restart_insert_after_move(&mut self, previous: Cursor) {
        self.note_block_insert_cursor_move();
        if !self.insert_session.typed.is_empty() || !self.insert_session.resumed {
            self.undo_stack
                .set_op_marks(self.insert_session_start, (previous.line, previous.col));
            self.keep_last_insert();
        }
        self.insert_session = InsertSession::new(self.insert_session.stop_at);
        self.insert_session.resumed = true;
        self.insert_session_start = (self.cursor.line, self.cursor.col);
        self.clear_replace_history();
    }

    /// What follows is a change of its own to undo, unless it is part of a
    /// larger one that holds together.
    pub(crate) fn break_undo_while_typing(&mut self) {
        self.undo_stack.end_undo_group();
        if self
            .undo_stack
            .begin_undo_group(self.cursor.line, self.cursor.col)
        {
            self.undo_stack
                .anchor_first_change_at(self.cursor.line, self.cursor.col);
        }
        self.insert_session_start = (self.cursor.line, self.cursor.col);
        if !self.dot_repeat.is_replaying() {
            self.insert_session.line_saved = false;
        }
    }

    /// `CTRL-T` and `CTRL-D`. In Replace mode `<BS>` takes away the blanks
    /// they added.
    fn shift_while_typing(&mut self, typed: &Typed) {
        let Cursor { line, col } = self.cursor;
        if *typed == Typed::Indent {
            self.indent_current_line_in_insert_mode();
        } else {
            self.dedent_current_line_in_insert_mode();
        }
        let after = self.cursor.col;
        for start in [
            &mut self.insert_session_start,
            &mut self.insert_session.stop_at,
        ] {
            if start.0 == line && start.1 != 0 {
                start.1 = (start.1 + after).saturating_sub(col);
            }
        }
        if self.mode == Mode::Replace {
            self.resize_replaced(col, after);
        }
    }

    /// Where `R` was typed, or where `CTRL-O` came back.
    pub(super) fn replace_start(&self) -> (usize, usize) {
        self.insert_session.stop_at
    }

    /// Move the cursor while typing. True when the key ends the change made
    /// so far: an arrow only does when the cursor moved, `<Home>` and `<End>`
    /// always (:h ins-special-special). One that goes along the line opens a
    /// closed fold first, even when it cannot move ('foldopen' "hor").
    pub(crate) fn move_while_typing(&mut self, movement: TypingMove) -> bool {
        if !matches!(
            movement,
            TypingMove::Up
                | TypingMove::Down
                | TypingMove::UpToInsertStart
                | TypingMove::DownToInsertStart
        ) {
            self.open_fold_at_cursor();
        }
        let previous = self.cursor;
        let line_len = self.buffer().line_len(previous.line);
        let last_line = self.buffer().addressable_line_count().saturating_sub(1);
        match movement {
            TypingMove::Left => {
                self.cursor.col = self.buffer().col_backward(previous.line, previous.col, 1);
            }
            TypingMove::Right => {
                self.cursor.col = self.buffer().char_end(previous.line, previous.col);
            }
            TypingMove::Up | TypingMove::Down => {
                self.move_line_while_typing(movement == TypingMove::Down);
            }
            TypingMove::UpToInsertStart | TypingMove::DownToInsertStart => {
                let (line, col) = self.insert_session_start;
                let column = self.screen_cells(line, col).0;
                self.set_curswant(column);
                self.move_line_while_typing(movement == TypingMove::DownToInsertStart);
            }
            TypingMove::LineStart => self.cursor.col = 0,
            TypingMove::LineEnd => self.cursor.col = line_len,
            TypingMove::BufferStart => self.cursor = Cursor { line: 0, col: 0 },
            TypingMove::BufferEnd => {
                self.cursor = Cursor {
                    line: last_line,
                    col: self.buffer().line_len(last_line),
                };
            }
            TypingMove::WordBack | TypingMove::WordForward => {
                let start = Pos {
                    line: previous.line,
                    col: previous.col,
                };
                let mut walker = Walker::new(self.buffer(), start, None, Mode::Insert);
                if movement == TypingMove::WordBack {
                    walker.bck_word(false, 1, false);
                } else {
                    walker.fwd_word(false, 1, false);
                }
                self.cursor = Cursor {
                    line: walker.cursor.line,
                    col: walker.cursor.col,
                };
            }
        }
        self.scroll_to_cursor();
        match movement {
            TypingMove::LineEnd => {
                self.set_curswant(usize::MAX);
                true
            }
            TypingMove::LineStart | TypingMove::BufferStart | TypingMove::BufferEnd => {
                let column = self.cursor_screen_column();
                self.set_curswant(column);
                true
            }
            _ => self.cursor != previous,
        }
    }

    /// Type the session's text again for the count the insert began with.
    pub(super) fn repeat_counted_insert(&mut self) {
        let count = std::mem::replace(&mut self.insert_session.count, 1);
        let opened = self.insert_session.opened_line;
        if count <= 1 || (self.insert_session.typed.is_empty() && !opened) {
            return;
        }
        let typed = self.insert_session.typed.clone();
        if let Some(text) = self.as_plain_text(&typed).filter(|_| !opened) {
            self.insert_text_at_cursor(&text.repeat(count - 1));
            return;
        }
        for _ in 1..count {
            if opened {
                self.type_newline(LineBreak::Typed);
            }
            for typed in &typed {
                self.perform_typed(typed);
            }
        }
    }

    fn as_plain_text(&self, typed: &[Typed]) -> Option<String> {
        if self.mode != Mode::Insert {
            return None;
        }
        let editor = &self.settings.editor;
        typed
            .iter()
            .map(|typed| match *typed {
                Typed::Literal(ch) => Some(ch),
                Typed::Char(ch)
                    if !(editor.auto_pairs
                        && (closing_pair(ch).is_some() || ")]}".contains(ch))
                        || editor.auto_indent && ")]}".contains(ch)) =>
                {
                    Some(ch)
                }
                _ => None,
            })
            .collect()
    }

    /// Remember what was typed for `".`, `CTRL-A` and `".p`.
    pub(super) fn keep_last_insert(&mut self) {
        let typed = std::mem::take(&mut self.insert_session.typed);
        let text = text_of_typed(&typed);
        self.last_inserted_text = Some(text).filter(|text| !text.is_empty());
        self.last_inserted = typed;
    }

    /// A cursor key or `CTRL-O` came back to typing and nothing has been typed
    /// since, so what comes next is a change of its own (:h ins-special-keys).
    pub(crate) fn typing_resumed_without_input(&self) -> bool {
        self.insert_session.resumed && self.insert_session.typed.is_empty()
    }

    pub(super) fn finish_insert_session(&mut self) {
        if self.typing_resumed_without_input() {
            return;
        }
        self.undo_stack.set_op_marks(
            self.insert_session_start,
            (self.cursor.line, self.cursor.col),
        );
        self.keep_last_insert();
    }

    /// The text `CTRL-R` types for `register`.
    pub(crate) fn register_as_typed(&mut self, register: char) -> Option<Typed> {
        let text = match self.content_to_paste(Some(register))? {
            RegisterContent::Chars(text)
            | RegisterContent::Lines(text)
            | RegisterContent::Block { text, .. } => text,
        };
        Some(text)
            .filter(|text| !text.is_empty())
            .map(|text| self.register_typed(text))
    }

    /// `text` as the last `CTRL-R` or `CTRL-R CTRL-R` types it.
    pub(super) fn register_typed(&self, text: String) -> Typed {
        match self.insert_register_literal {
            true => Typed::LiteralRegister(text),
            false => Typed::Register(text),
        }
    }

    /// What `CTRL-A` types, or None with E29 when nothing was inserted yet.
    pub(crate) fn last_insert_keys(&mut self) -> Option<Vec<Typed>> {
        if self.last_inserted.is_empty() {
            self.set_error("E29: No inserted text yet");
            return None;
        }
        Some(self.last_inserted.clone())
    }

    /// `".p` and `".P` type the last insert again, after or before the cursor,
    /// as `a` and `i` would (:h quote.).
    pub(crate) fn put_last_insert(&mut self, before: bool, count: usize, cursor_after: bool) {
        self.dot_repeat.mark_operator();
        let Some(keys) = self.last_insert_keys() else {
            return;
        };
        if before {
            self.enter_insert_mode();
        } else {
            self.enter_insert_mode_append();
        }
        if self.mode != Mode::Insert {
            return;
        }
        self.set_insert_repeat_count(count);
        for typed in keys {
            self.type_in_insert(typed);
        }
        self.enter_normal_mode();
        if cursor_after {
            self.cursor.col = self.buffer().char_end(self.cursor.line, self.cursor.col);
            self.clamp_cursor();
        }
    }
}

fn closing_pair(open: char) -> Option<char> {
    match open {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '\'' => Some('\''),
        '`' => Some('`'),
        _ => None,
    }
}

fn is_blank(ch: char) -> bool {
    matches!(ch, ' ' | '\t')
}

/// The text `".` shows for what was typed.
fn text_of_typed(typed: &[Typed]) -> String {
    let mut text = String::new();
    for typed in typed {
        match typed {
            Typed::Char(ch) | Typed::Literal(ch) => text.push(*ch),
            Typed::Register(inserted) => text.push_str(&inserted.replace('\r', "\n")),
            Typed::LiteralRegister(inserted) | Typed::Paste(inserted) => text.push_str(inserted),
            Typed::Newline => text.push('\n'),
            Typed::Tab => text.push('\t'),
            Typed::Backspace | Typed::DropIndent { .. } => {
                text.pop();
            }
            Typed::DeleteWord => {
                let kept = text.trim_end_matches(is_blank);
                let class = kept.chars().next_back().map(char_class);
                let kept = kept.trim_end_matches(|ch| Some(char_class(ch)) == class);
                text.truncate(kept.len());
            }
            Typed::DeleteLine => {
                let start = text.rfind('\n').map_or(0, |at| at + 1);
                text.truncate(start);
            }
            Typed::Put { .. }
            | Typed::Delete
            | Typed::Indent
            | Typed::Dedent
            | Typed::ToggleReplace => {}
        }
    }
    text
}
