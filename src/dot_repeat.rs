//! Dot repeat (`.`): records the key sequence of the last buffer change and
//! replays it, mirroring Vim's redobuff approach.
//!
//! Capture is behavior-based rather than command-enumerated: every key that
//! reaches normal editing flow joins a candidate sequence, and the candidate
//! is committed as "the last change" once the editor returns to a settled
//! normal-mode state with the buffer version moved (or after an insert-mode
//! session). New editing features therefore become repeatable without
//! touching this module. Sequences that pass through command or search mode
//! are never committed.
//!
//! A Visual change is not repeated as the keys that made the selection. Each
//! fresh key in Visual mode starts the candidate over with the selection's
//! size, so only the operator's own keys are left when it changes the buffer,
//! and `.` runs them on a selection of that size at the cursor.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::editor::{Mode, Typed, VisualExtent, VisualInsert};
use crate::input::char_argument::is_control_of;

/// What a Visual change needs besides its keys.
#[derive(Debug, Clone, Copy)]
pub struct VisualRepeat {
    pub extent: VisualExtent,
    pub redo: VisualRedo,
}

#[derive(Debug, Clone, Copy)]
pub enum VisualRedo {
    Keys,
    /// A put is redone as a delete into this register (:h v_p).
    Delete(Option<char>),
    /// `I` and `A` are redone at the cursor, followed by what was typed.
    Insert(VisualInsert),
}

#[derive(Debug, Default)]
pub struct DotRepeat {
    /// The committed last change, replayed by `.`.
    redo: Change,
    /// The change committed before it, which `.` repeats right after
    /// `i_CTRL-O` ended the last one.
    earlier: Change,
    /// `i_CTRL-O` ended the last change.
    ended_by_one_command: bool,
    /// Keys of the sequence currently being built.
    candidate: Vec<KeyEvent>,
    /// Set when the candidate is a Visual change.
    candidate_visual: Option<VisualRepeat>,
    /// Buffer version when the candidate started.
    start_version: u64,
    /// Buffer index when the candidate started; a switch discards the
    /// candidate rather than committing keys that straddle buffers.
    start_buffer_idx: usize,
    /// The candidate ran an insert/replace session. Committed even when the
    /// buffer is unchanged (`i<Esc>`), because Vim records those too and a
    /// stale earlier change must not survive as "the last change".
    ran_insert_session: bool,
    /// The candidate ran an operator, which Vim records even when it covers
    /// nothing, as `d0` in column 0 does. A yank is not recorded.
    ran_operator: bool,
    /// The candidate is an insert or replace session resumed after Ctrl-O or
    /// a cursor move.
    /// Unlike `i<Esc>`, it only becomes the last change if the buffer
    /// changes; Vim starts its redo on the first edit, not on resuming.
    resumed_insert: bool,
    /// The candidate touched a flow `.` never repeats (command line, search,
    /// undo/redo).
    poisoned: bool,
    /// True while `.` is replaying; replayed keys are not observed.
    replaying: bool,
    /// What was put into the candidate without its keys, one entry per
    /// `PASTE_KEY` in it.
    candidate_pastes: Vec<Recorded>,
    /// Where the candidate holds keys the parser read as a count, which a
    /// register name, an `f` target or typed text are not.
    candidate_count_keys: Vec<usize>,
    /// Next entry of the change's pastes to hand out during a replay.
    replay_paste_idx: usize,
    /// Where the candidate's keys for a search prompt after an operator start.
    search_prompt_start: Option<usize>,
}

/// A committed change.
#[derive(Debug, Default)]
struct Change {
    keys: Vec<KeyEvent>,
    /// The pastes of the change, one per `PASTE_KEY` in it.
    pastes: Vec<Recorded>,
    count_keys: Vec<usize>,
    visual: Option<VisualRepeat>,
}

/// Part of a change kept as what it did rather than as keys, which would not
/// do the same again.
#[derive(Debug, Clone)]
pub(crate) enum Recorded {
    /// A terminal paste: replaying it as keys would run auto pairs and
    /// auto-indent over it.
    Paste(String),
    /// What `CTRL-R`, `CTRL-A`, `CTRL-Y` or `CTRL-E` typed, which may have
    /// changed by the time `.` runs.
    Typed(Vec<Typed>),
}

/// Stands in for one paste in a recorded change. Terminals never send a
/// null key code, so it cannot be typed.
pub const PASTE_KEY: KeyEvent = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);

impl DotRepeat {
    /// Observe one key before it is handled. `mode`, `pending`, `version`,
    /// and `buffer_idx` describe the editor state BEFORE the key runs; a
    /// fresh normal-mode key (no pending sequence) means whatever came
    /// before has fully settled, so the previous candidate is committed or
    /// discarded here rather than through a fragile post-key hook.
    pub fn observe(
        &mut self,
        mode: Mode,
        pending: bool,
        version: u64,
        buffer_idx: usize,
        key: KeyEvent,
    ) {
        if self.replaying {
            return;
        }

        if mode == Mode::Normal && !pending {
            self.settle(version, buffer_idx);
        }

        match mode {
            Mode::Normal | Mode::Insert | Mode::Replace => {}
            // Without the selection's size these keys cannot be replayed.
            _ if mode.is_visual() && self.candidate_visual.is_some() => {}
            _ => self.poisoned = true,
        }
        if matches!(mode, Mode::Insert | Mode::Replace) && !self.resumed_insert {
            self.ran_insert_session = true;
        }
        self.candidate.push(key);
    }

    /// A fresh key in Visual mode: what led to the selection is not part of
    /// Whether `.` is typing the keys of a change again.
    pub(crate) fn is_replaying(&self) -> bool {
        self.replaying
    }

    /// the change, only the selection's size is.
    pub fn start_selection(&mut self, extent: VisualExtent, version: u64, buffer_idx: usize) {
        if self.replaying {
            return;
        }
        self.settle(version, buffer_idx);
        self.candidate_visual = Some(VisualRepeat {
            extent,
            redo: VisualRedo::Keys,
        });
    }

    /// The Visual change in progress is a put over `extent`.
    pub fn redo_as_delete(&mut self, extent: VisualExtent, register: Option<char>) {
        if !self.replaying {
            self.candidate_visual = Some(VisualRepeat {
                extent,
                redo: VisualRedo::Delete(register),
            });
        }
    }

    /// The Visual change in progress types beside `extent`; only what is typed
    /// from here on is replayed.
    pub fn redo_as_insert(&mut self, extent: VisualExtent, insert: VisualInsert) {
        if !self.replaying {
            self.candidate.clear();
            self.candidate_pastes.clear();
            self.candidate_count_keys.clear();
            self.candidate_visual = Some(VisualRepeat {
                extent,
                redo: VisualRedo::Insert(insert),
            });
        }
    }

    /// What Select mode did to `extent` is redone as these keys, `c` and what
    /// was typed or `x` (:h Select-mode).
    pub(crate) fn redo_over_selection(&mut self, extent: VisualExtent, keys: &[KeyEvent]) {
        if !self.replaying {
            self.redo_as_typed(keys);
            self.candidate_visual = Some(VisualRepeat {
                extent,
                redo: VisualRedo::Keys,
            });
        }
    }

    /// The operator takes whole lines whatever was selected, and Vim redoes
    /// it on lines, which leaves the column alone.
    pub fn redo_linewise(&mut self) {
        if !self.replaying
            && let Some(visual) = &mut self.candidate_visual
        {
            visual.extent.make_linewise();
        }
    }

    /// The change in progress is redone as these keys and what follows.
    pub(crate) fn redo_as_typed(&mut self, keys: &[KeyEvent]) {
        if !self.replaying {
            self.candidate = keys.to_vec();
            self.candidate_pastes.clear();
            self.candidate_count_keys.clear();
            self.candidate_visual = None;
            self.ran_operator = true;
        }
    }

    /// The mouse ended an insert session that no key closed.
    pub fn end_session(&mut self, version: u64, buffer_idx: usize) {
        if self.replaying {
            return;
        }
        self.candidate
            .push(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        self.settle(version, buffer_idx);
    }

    /// An operator opened a search prompt; the keys from here on are typed
    /// in it.
    pub fn mark_search_prompt(&mut self) {
        if !self.replaying {
            self.search_prompt_start = Some(self.candidate.len());
        }
    }

    /// Vim's redo buffer holds the pattern that was searched for and `<CR>`,
    /// not the keys that edited the prompt.
    pub fn record_search(&mut self, typed: &str) {
        let Some(start) = self.search_prompt_start.take() else {
            return;
        };
        if self.replaying || start > self.candidate.len() {
            return;
        }
        self.candidate.truncate(start);
        self.candidate.extend(
            typed
                .chars()
                .map(|ch| KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)),
        );
        self.candidate
            .push(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    }

    /// The keys typed so far are a whole change or none, as at the end of a
    /// `:normal`.
    pub(crate) fn finish_candidate(&mut self, version: u64, buffer_idx: usize) {
        if !self.replaying {
            self.settle(version, buffer_idx);
        }
    }

    /// Commit or discard the finished candidate and start a fresh one.
    fn settle(&mut self, version: u64, buffer_idx: usize) {
        let changed = version != self.start_version || self.ran_insert_session || self.ran_operator;
        let same_buffer = buffer_idx == self.start_buffer_idx;
        if !self.candidate.is_empty() && changed && same_buffer && !self.poisoned {
            let change = Change {
                keys: std::mem::take(&mut self.candidate),
                pastes: std::mem::take(&mut self.candidate_pastes),
                count_keys: std::mem::take(&mut self.candidate_count_keys),
                visual: self.candidate_visual.take(),
            };
            self.earlier = std::mem::replace(&mut self.redo, change);
        } else {
            self.candidate.clear();
            self.candidate_pastes.clear();
            self.candidate_count_keys.clear();
            self.candidate_visual = None;
        }
        self.start_version = version;
        self.start_buffer_idx = buffer_idx;
        self.ran_insert_session = false;
        self.ran_operator = false;
        self.resumed_insert = false;
        self.poisoned = false;
    }

    /// The change in progress did nothing and can never do anything: it takes
    /// the last change's place all the same.
    pub(crate) fn forget_change(&mut self) {
        if !self.replaying {
            self.redo.keys.clear();
            self.redo.visual = None;
            self.poison_candidate();
        }
    }

    /// `gi` is redone as `i`: drop the `g` from before the key just observed.
    pub(crate) fn redo_without_prefix(&mut self) {
        if !self.replaying
            && let Some(prefix) = self.candidate.len().checked_sub(2)
        {
            self.candidate.remove(prefix);
        }
    }

    /// The keys ran an operator other than a yank.
    pub fn mark_operator(&mut self) {
        if !self.replaying {
            self.ran_operator = true;
        }
    }

    /// The key just observed was part of a count.
    pub fn mark_count_key(&mut self) {
        if !self.replaying && !self.candidate.is_empty() {
            self.candidate_count_keys.push(self.candidate.len() - 1);
        }
    }

    /// The keys `.` should replay. A count replaces every count of the change,
    /// before and after an operator (`2d3w`), as in Vim, and the rewritten
    /// sequence becomes the remembered change so a following plain `.` reuses
    /// the new count.
    pub fn take_replay_keys(&mut self, count: Option<usize>) -> Option<Vec<KeyEvent>> {
        let redo = &mut self.redo;
        if redo.keys.is_empty() {
            return None;
        }
        if let Some(count) = count {
            let mut keys: Vec<KeyEvent> = count
                .to_string()
                .chars()
                .map(|c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
                .collect();
            let digits = keys.len();
            keys.extend(
                redo.keys
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| !redo.count_keys.contains(index))
                    .map(|(_, key)| *key),
            );
            redo.keys = keys;
            redo.count_keys = (0..digits).collect();
        }
        Some(redo.keys.clone())
    }

    /// `i_CTRL-O` ends the insert in the candidate. If that makes it the last
    /// change, `.` as the one command repeats the change before it, as Vim's
    /// `.` does there.
    pub(crate) fn end_by_one_command(&mut self, version: u64, buffer_idx: usize) {
        if !self.replaying {
            self.ended_by_one_command = buffer_idx == self.start_buffer_idx
                && (version != self.start_version || self.ran_insert_session);
        }
    }

    /// Make the change before the one `i_CTRL-O` ended the last change again.
    pub(crate) fn repeat_change_before_one_command(&mut self) {
        if std::mem::take(&mut self.ended_by_one_command) {
            std::mem::swap(&mut self.redo, &mut self.earlier);
        }
    }

    /// Settle the preceding change after Ctrl-O or a cursor move and start
    /// the new session behind `start_key`. Vim's redo buffer holds `i` there,
    /// also in Replace mode, except after a page move or a click. Typed keys
    /// then replay as text: a typed `.` replayed as a command would repeat
    /// itself forever (#338).
    pub fn resume_session(&mut self, version: u64, buffer_idx: usize, start_key: char) {
        if self.replaying {
            return;
        }
        self.settle(version, buffer_idx);
        self.candidate
            .push(KeyEvent::new(KeyCode::Char(start_key), KeyModifiers::NONE));
        self.resumed_insert = true;
    }

    pub fn begin_replay(&mut self) {
        self.replaying = true;
        self.replay_paste_idx = 0;
    }

    pub fn end_replay(&mut self) {
        self.replaying = false;
    }

    /// Replace the key just observed with the keys `.` should replay for it.
    /// Vim's redo buffer stores what a key inserted rather than the key when
    /// the result depends on context: insert `<C-e>`/`<C-y>` copy a character
    /// from a neighbouring line, and `.` must re-insert that same character.
    /// An empty `keys` drops the key from the change entirely.
    pub fn replace_last_key(&mut self, keys: &[KeyEvent]) {
        if self.replaying || self.candidate.is_empty() {
            return;
        }
        self.candidate.pop();
        self.candidate.extend_from_slice(keys);
    }

    /// `.` types the character `r` read with `CTRL-V` by its code, whatever
    /// keys spelled it.
    pub(crate) fn redo_literal(&mut self, ch: char) {
        if self.replaying {
            return;
        }
        let Some(at) = self
            .candidate
            .iter()
            .rposition(|key| is_control_of(*key, "vq"))
        else {
            return;
        };
        self.candidate.truncate(at + 1);
        self.candidate.extend(
            format!("U{:08x}", u32::from(ch))
                .chars()
                .map(|ch| KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)),
        );
    }

    /// Record a paste typed into the current insert or replace session.
    pub fn record_paste(&mut self, text: &str) {
        if self.replaying {
            return;
        }
        self.candidate.push(PASTE_KEY);
        self.candidate_pastes
            .push(Recorded::Paste(text.to_string()));
    }

    /// The key just observed typed `typed`, which is what `.` types again.
    pub(crate) fn record_typed(&mut self, typed: Vec<Typed>) {
        if self.replaying || self.candidate.pop().is_none() {
            return;
        }
        self.candidate.push(PASTE_KEY);
        self.candidate_pastes.push(Recorded::Typed(typed));
    }

    /// Like `record_typed`, for a register named after `CTRL-R`, `CTRL-R
    /// CTRL-R` or the expression prompt.
    pub(crate) fn record_register(&mut self, typed: Vec<Typed>) {
        if self.replaying {
            return;
        }
        while self
            .candidate
            .last()
            .is_some_and(|key| !is_control_of(*key, "r"))
        {
            self.candidate.pop();
        }
        while self
            .candidate
            .last()
            .is_some_and(|key| is_control_of(*key, "r"))
        {
            self.candidate.pop();
        }
        self.candidate.push(PASTE_KEY);
        self.candidate_pastes.push(Recorded::Typed(typed));
    }

    /// The text for the next `PASTE_KEY` of the change being replayed.
    pub(crate) fn next_replay_paste(&mut self) -> Option<Recorded> {
        if !self.replaying {
            return None;
        }
        let text = self.redo.pastes.get(self.replay_paste_idx).cloned();
        self.replay_paste_idx += 1;
        text
    }

    /// A paste outside insert mode is a change `.` does not repeat. Settle
    /// whatever came before it now: a finished `x` stays the last change and
    /// a half-typed `d` is dropped, so the paste cannot turn it into one.
    pub fn settle_before_paste(&mut self, version: u64, buffer_idx: usize) {
        if !self.replaying {
            self.settle(version, buffer_idx);
        }
    }

    /// Drop the in-flight candidate. The `.` keystroke (and its count) must
    /// never become the recorded change.
    pub fn abandon_candidate(&mut self) {
        self.candidate.clear();
        self.candidate_pastes.clear();
        self.candidate_count_keys.clear();
        self.candidate_visual = None;
        self.ran_insert_session = false;
        self.ran_operator = false;
        self.resumed_insert = false;
        self.poisoned = false;
    }

    /// The change being made cannot be replayed from its keys, so it must not
    /// replace the one before it.
    pub fn poison_candidate(&mut self) {
        self.abandon_candidate();
        self.poisoned = true;
    }

    /// The committed change's Visual part, if it was made in Visual mode.
    pub fn visual_repeat(&self) -> Option<VisualRepeat> {
        self.redo.visual
    }

    pub fn has_recorded_change(&self) -> bool {
        !self.redo.keys.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
    }

    fn esc() -> KeyEvent {
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)
    }

    fn chars(keys: &[KeyEvent]) -> String {
        keys.iter()
            .map(|k| match k.code {
                KeyCode::Char(c) => c,
                KeyCode::Esc => '␛',
                _ => '?',
            })
            .collect()
    }

    #[test]
    fn change_commits_when_next_key_arrives() {
        let mut dot = DotRepeat::default();
        // `x` changed the buffer (v1 -> v2); the following `j` settles it.
        dot.observe(Mode::Normal, false, 1, 0, key('x'));
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "x");
    }

    #[test]
    fn motion_never_becomes_the_change() {
        let mut dot = DotRepeat::default();
        dot.observe(Mode::Normal, false, 1, 0, key('x'));
        dot.observe(Mode::Normal, false, 2, 0, key('w'));
        // `w` did not change the version; the next key discards it and the
        // committed change stays `x`.
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "x");
    }

    #[test]
    fn operator_motion_commits_as_one_sequence() {
        let mut dot = DotRepeat::default();
        dot.observe(Mode::Normal, false, 1, 0, key('d'));
        // Mid-sequence: pending operator, no settle.
        dot.observe(Mode::Normal, true, 1, 0, key('w'));
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "dw");
    }

    #[test]
    fn insert_session_commits_with_typed_text() {
        let mut dot = DotRepeat::default();
        dot.observe(Mode::Normal, false, 1, 0, key('i'));
        dot.observe(Mode::Insert, false, 1, 0, key('h'));
        dot.observe(Mode::Insert, false, 2, 0, key('i'));
        dot.observe(Mode::Insert, false, 3, 0, esc());
        dot.observe(Mode::Normal, false, 3, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "ihi␛");
    }

    #[test]
    fn replaced_key_is_what_gets_replayed() {
        let mut dot = DotRepeat::default();
        let ctrl_e = KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL);
        dot.observe(Mode::Normal, false, 1, 0, key('i'));
        // Insert <C-e> copied a `c`; Vim redoes the `c`, not the key.
        dot.observe(Mode::Insert, false, 1, 0, ctrl_e);
        dot.replace_last_key(&[key('c')]);
        // A second press copied nothing and must vanish from the change.
        dot.observe(Mode::Insert, false, 2, 0, ctrl_e);
        dot.replace_last_key(&[]);
        dot.observe(Mode::Insert, false, 2, 0, esc());
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "ic␛");
    }

    #[test]
    fn empty_insert_session_still_replaces_the_change() {
        let mut dot = DotRepeat::default();
        dot.observe(Mode::Normal, false, 1, 0, key('x'));
        // i<Esc> typed nothing, but Vim still records it as the last change.
        dot.observe(Mode::Normal, false, 2, 0, key('i'));
        dot.observe(Mode::Insert, false, 2, 0, esc());
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "i␛");
    }

    fn extent() -> VisualExtent {
        VisualExtent::default()
    }

    fn visual_key(dot: &mut DotRepeat, version: u64, c: char) {
        dot.start_selection(extent(), version, 0);
        dot.observe(Mode::Visual, false, version, 0, key(c));
    }

    #[test]
    fn visual_change_keeps_only_the_operator() {
        let mut dot = DotRepeat::default();
        dot.observe(Mode::Normal, false, 1, 0, key('v'));
        visual_key(&mut dot, 1, 'l');
        visual_key(&mut dot, 1, 'd');
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "d");
        assert!(dot.visual_repeat().is_some());
    }

    #[test]
    fn visual_yank_keeps_the_change_before_it() {
        let mut dot = DotRepeat::default();
        dot.observe(Mode::Normal, false, 1, 0, key('x'));
        dot.observe(Mode::Normal, false, 2, 0, key('v'));
        visual_key(&mut dot, 2, 'y');
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "x");
        assert!(dot.visual_repeat().is_none());
    }

    #[test]
    fn undo_is_never_the_change() {
        let mut dot = DotRepeat::default();
        dot.observe(Mode::Normal, false, 1, 0, key('x'));
        dot.observe(Mode::Normal, false, 2, 0, key('u'));
        dot.poison_candidate();
        dot.observe(Mode::Normal, false, 1, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "x");
    }

    #[test]
    fn buffer_switch_discards_the_candidate() {
        let mut dot = DotRepeat::default();
        dot.observe(Mode::Normal, false, 1, 0, key('x'));
        // Buffer 1 happens to share the bumped version number.
        dot.observe(Mode::Normal, false, 2, 1, key('j'));
        assert!(dot.take_replay_keys(None).is_none());
    }

    #[test]
    fn count_override_replaces_every_count_and_nothing_else() {
        let mut dot = DotRepeat::default();
        // `2d3f4`: the 4 is the character to find.
        for (index, c) in ['2', 'd', '3', 'f', '4'].into_iter().enumerate() {
            dot.observe(Mode::Normal, index > 0, 1, 0, key(c));
            if index == 0 || index == 2 {
                dot.mark_count_key();
            }
        }
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(Some(5)).unwrap()), "5df4");
        // The rewritten count is remembered, and can be replaced again.
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "5df4");
        assert_eq!(chars(&dot.take_replay_keys(Some(12)).unwrap()), "12df4");
    }

    /// `A`, type `a`, Ctrl-O (recorded as Esc), then the one-shot `keys`
    /// with `version` after them, then insert resumes.
    fn insert_then_one_shot(dot: &mut DotRepeat, keys: &[char], version: u64) {
        let ctrl_o = KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL);
        dot.observe(Mode::Normal, false, 1, 0, key('A'));
        dot.observe(Mode::Insert, false, 1, 0, key('a'));
        dot.observe(Mode::Insert, false, 2, 0, ctrl_o);
        dot.replace_last_key(&[esc()]);
        for (i, &c) in keys.iter().enumerate() {
            dot.observe(Mode::Normal, i > 0, 2, 0, key(c));
        }
        dot.resume_session(version, 0, 'i');
    }

    #[test]
    fn text_typed_after_ctrl_o_is_redone_as_an_i_command() {
        let mut dot = DotRepeat::default();
        insert_then_one_shot(&mut dot, &['0'], 2);
        dot.observe(Mode::Insert, false, 2, 0, key('.'));
        dot.observe(Mode::Insert, false, 3, 0, esc());
        dot.observe(Mode::Normal, false, 3, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "i.␛");
    }

    #[test]
    fn nothing_typed_after_ctrl_o_keeps_the_insert_before_it() {
        let mut dot = DotRepeat::default();
        insert_then_one_shot(&mut dot, &['0'], 2);
        dot.observe(Mode::Insert, false, 2, 0, esc());
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "Aa␛");
    }

    #[test]
    fn one_shot_change_is_its_own_change() {
        let mut dot = DotRepeat::default();
        // `>>` moved the version from 2 to 3 before insert resumed.
        insert_then_one_shot(&mut dot, &['>', '>'], 3);
        dot.observe(Mode::Insert, false, 3, 0, esc());
        dot.observe(Mode::Normal, false, 3, 0, key('j'));
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), ">>");
    }

    #[test]
    fn replaying_keys_are_not_observed() {
        let mut dot = DotRepeat::default();
        dot.observe(Mode::Normal, false, 1, 0, key('x'));
        dot.observe(Mode::Normal, false, 2, 0, key('j'));
        dot.begin_replay();
        dot.observe(Mode::Normal, false, 2, 0, key('d'));
        dot.observe(Mode::Normal, true, 2, 0, key('d'));
        dot.end_replay();
        assert_eq!(chars(&dot.take_replay_keys(None).unwrap()), "x");
    }
}
