//! Key playback for macros (`@`) and dot repeat (`.`), and what ends it.
//!
//! Like Vim's typeahead, the keys of a macro wait in a queue. A macro played
//! by a macro puts its keys ahead of those still waiting, so recursion
//! (`qaj@aq`) costs no Rust stack and needs no limit. The first command that
//! fails drops everything that was still to be played, as Vim's
//! `beep_flush()` does, and Ctrl+C stops a playback that never fails.

use std::fmt;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::dot_repeat::{VisualRedo, VisualRepeat};
use crate::editor::{Editor, Mode};
use crate::terminal::handle_key;

/// How often a running playback looks for Ctrl+C.
const INTERRUPT_CHECK_INTERVAL: Duration = Duration::from_millis(50);

/// Playbacks that can run inside one another. Only `@` in a mapping or over
/// Visual lines has to finish before its caller goes on, which takes Rust
/// stack; a macro calling a macro does not.
const MAX_NESTED_PLAYBACKS: usize = 32;

/// Macros that can wait at once, far past any useful recursion, so that one
/// which calls itself twice cannot take all the memory.
const MAX_QUEUED_MACROS: usize = 1_000_000;

/// Keys a test playback may type before it counts as interrupted, so that an
/// endless macro cannot hang a test.
#[cfg(test)]
const TEST_KEY_BUDGET: usize = 20_000;

/// A macro waiting to be typed, `runs` times over.
#[derive(Debug)]
struct QueuedMacro {
    keys: Rc<[KeyEvent]>,
    next: usize,
    runs: usize,
}

/// Asks whether Ctrl+C has been typed since the last call.
struct InterruptCheck(Box<dyn FnMut() -> bool>);

impl fmt::Debug for InterruptCheck {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("InterruptCheck")
    }
}

#[derive(Debug, Default)]
pub(crate) struct ReplayState {
    /// The last entry is typed first.
    queue: Vec<QueuedMacro>,
    /// Playbacks running on the Rust stack.
    nesting: usize,
    /// The mapping depth of the loop typing from the queue. A macro started
    /// anywhere else (typed, from a mapping or from `.`) has to be played
    /// before its caller goes on.
    typing_queue_at: Option<usize>,
    failed: bool,
    interrupted: bool,
    interrupt_check: Option<InterruptCheck>,
    next_interrupt_check: Option<Instant>,
    #[cfg(test)]
    keys_played: usize,
    #[cfg(test)]
    key_budget: Option<usize>,
    #[cfg(test)]
    most_queued: usize,
}

impl ReplayState {
    /// A macro or `.` is feeding keys back.
    pub(crate) fn playing(&self) -> bool {
        self.nesting > 0
    }

    /// The last command failed, so keys typed on the user's behalf must not
    /// go on.
    pub(crate) fn failed(&self) -> bool {
        self.failed
    }

    pub(crate) fn forget_failure(&mut self) {
        self.failed = false;
    }

    #[cfg(test)]
    pub(crate) fn limit_replayed_keys(&mut self, keys: usize) {
        self.key_budget = Some(keys);
    }

    #[cfg(test)]
    pub(crate) fn most_queued(&self) -> usize {
        self.most_queued
    }

    fn next_key(&mut self, floor: usize) -> Option<KeyEvent> {
        if self.queue.len() <= floor {
            return None;
        }
        let queued = self.queue.last_mut()?;
        let key = queued.keys[queued.next];
        queued.next += 1;
        if queued.next == queued.keys.len() {
            queued.next = 0;
            queued.runs -= 1;
            if queued.runs == 0 {
                self.queue.pop();
            }
        }
        Some(key)
    }

    fn start_watching(&mut self) {
        self.interrupted = false;
        self.next_interrupt_check = Some(Instant::now() + INTERRUPT_CHECK_INTERVAL);
        #[cfg(test)]
        {
            self.keys_played = 0;
        }
    }

    fn interrupt_requested(&mut self) -> bool {
        #[cfg(test)]
        {
            self.keys_played += 1;
            self.interrupted |= self.keys_played > self.key_budget.unwrap_or(TEST_KEY_BUDGET);
        }
        if !self.interrupted
            && let Some(check) = self.interrupt_check.as_mut()
        {
            let now = Instant::now();
            if self.next_interrupt_check.is_none_or(|next| now >= next) {
                self.next_interrupt_check = Some(now + INTERRUPT_CHECK_INTERVAL);
                self.interrupted = (check.0)();
            }
        }
        self.failed |= self.interrupted;
        self.interrupted
    }
}

impl Editor {
    /// Vim's `beep_flush()`: the command being run failed, so a macro, `.` or
    /// mapping that is playing drops the keys it has left. Outside a playback
    /// nothing happens.
    pub(crate) fn fail_command(&mut self) {
        self.replay.failed = true;
    }

    /// `check` is asked during a playback whether Ctrl+C has been typed.
    pub fn set_interrupt_check(&mut self, check: impl FnMut() -> bool + 'static) {
        self.replay.interrupt_check = Some(InterruptCheck(Box::new(check)));
    }
}

/// A `q` that takes no register name (`:h q`): after an operator it fails,
/// and a register being executed cannot start a recording, so there it does
/// nothing. True when the key is dealt with.
pub(crate) fn refuse_record_key(editor: &mut Editor, key: KeyEvent) -> bool {
    if key.code != KeyCode::Char('q')
        || key.modifiers != KeyModifiers::NONE
        || editor.input_state.is_awaiting_key()
    {
        return false;
    }
    let after_operator = editor.input_state.pending_operator.is_some();
    let playing = editor.replay.playing();
    if !(playing || after_operator && editor.macros.is_recording()) {
        return false;
    }
    if after_operator {
        editor.fail_command();
    }
    editor.input_state.reset();
    true
}

/// Repeat the last change (`.`) by replaying its keys, like Vim's redobuff.
pub(crate) fn repeat_last_change(editor: &mut Editor, count: Option<usize>) {
    // The `.` keystroke (and its count) is sitting in the capture candidate;
    // it must never become the recorded change itself.
    editor.dot_repeat.abandon_candidate();

    let visual = editor.dot_repeat.visual_repeat();
    // Vim ignores a count when it redoes a Visual change.
    let count = count.filter(|_| visual.is_none());
    let Some(keys) = editor.dot_repeat.take_replay_keys(count) else {
        editor.set_status("No change to repeat");
        editor.fail_command();
        return;
    };

    match visual {
        Some(visual) => repeat_visual_change(editor, visual, &keys),
        None => {
            editor.dot_repeat.begin_replay();
            playback(editor, |editor| type_redo_keys(editor, &keys));
            editor.dot_repeat.end_replay();
        }
    }
}

fn repeat_visual_change(editor: &mut Editor, visual: VisualRepeat, keys: &[KeyEvent]) {
    // With the operator refused, the keys after it would run as commands.
    if editor.buffer().is_read_only() {
        editor.set_status("Buffer is read-only");
        editor.fail_command();
        return;
    }
    // `.` leaves `gv` and `'<` `'>` on what the user last selected.
    let outer = std::mem::replace(
        &mut editor.kept_visual_selection,
        editor.last_visual_selection.clone(),
    );
    let keys = match visual.redo {
        VisualRedo::Keys | VisualRedo::Insert(_) => keys,
        VisualRedo::Delete(_) => &[],
    };

    editor.dot_repeat.begin_replay();
    // Selected inside the undo group, so `u` returns to where `.` was typed.
    playback(editor, |editor| {
        match visual.redo {
            VisualRedo::Keys => editor.select_visual_extent(visual.extent),
            VisualRedo::Delete(register) => {
                editor.select_visual_extent(visual.extent);
                editor.visual_delete(register);
            }
            VisualRedo::Insert(insert) => editor.repeat_visual_insert(visual.extent, insert),
        }
        type_redo_keys(editor, keys);
    });
    editor.dot_repeat.end_replay();

    if editor.mode.is_visual() {
        editor.exit_visual_mode();
    }
    editor.last_visual_selection = std::mem::replace(&mut editor.kept_visual_selection, outer);
}

/// Play a macro from a register. After `i_CTRL-O` the whole register runs in
/// Normal mode, and Vim types an `i` behind it to get back to Insert mode.
pub(crate) fn play_macro(editor: &mut Editor, register: char, count: usize) {
    let Some(keys) = take_macro(editor, register) else {
        return;
    };
    let floor = editor.replay.queue.len();
    if std::mem::take(&mut editor.pending_insert_normal_once) {
        let insert = KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE);
        enqueue(editor, Rc::new([insert]), 1);
    }
    if !enqueue(editor, keys, count.max(1)) {
        return;
    }
    if editor.replay.typing_queue_at != Some(editor.remap.depth()) {
        playback(editor, |editor| play_queued(editor, floor));
        editor.replay.queue.truncate(floor);
    }
}

/// Play a macro once on each of the lines, from column 0, as Vim's
/// `:{range}normal! @{register}` does. A failure ends that line's run only.
pub(crate) fn play_macro_on_lines(editor: &mut Editor, register: char, first: usize, last: usize) {
    let Some(keys) = take_macro(editor, register) else {
        return;
    };
    editor.cursor.line = first;
    editor.cursor.col = 0;
    let floor = editor.replay.queue.len();
    playback(editor, |editor| {
        for line in first..=last {
            if line >= editor.buffer().addressable_line_count()
                || editor.replay.interrupted
                || editor.should_quit
            {
                break;
            }
            editor.cursor.line = line;
            editor.cursor.col = 0;
            if !enqueue(editor, Rc::clone(&keys), 1) {
                break;
            }
            play_queued(editor, floor);
            abandon_unfinished_command(editor);
            editor.replay.failed = editor.replay.interrupted;
        }
    });
}

/// The keys of a macro about to be played, which `@@` then repeats.
fn take_macro(editor: &mut Editor, register: char) -> Option<Rc<[KeyEvent]>> {
    let keys: Rc<[KeyEvent]> = match editor.macros.get_macro(register) {
        Some(keys) if !keys.is_empty() => keys.as_slice().into(),
        found => {
            let problem = if found.is_some() {
                "is empty"
            } else {
                "not recorded"
            };
            editor.set_status(format!("Macro @{register} {problem}"));
            editor.fail_command();
            return None;
        }
    };

    editor.macros.set_last_executed(register);
    Some(keys)
}

/// Put `keys` ahead of everything waiting. False when too much is waiting.
fn enqueue(editor: &mut Editor, keys: Rc<[KeyEvent]>, runs: usize) -> bool {
    if editor.replay.queue.len() >= MAX_QUEUED_MACROS {
        editor.set_error("Macro stopped: too many calls are waiting");
        return false;
    }
    editor.replay.queue.push(QueuedMacro {
        keys,
        next: 0,
        runs,
    });
    #[cfg(test)]
    {
        editor.replay.most_queued = editor.replay.most_queued.max(editor.replay.queue.len());
    }
    true
}

/// Type the queued keys above `floor` until none are left or one of them
/// fails.
fn play_queued(editor: &mut Editor, floor: usize) {
    let outer = editor.replay.typing_queue_at.replace(editor.remap.depth());
    while let Some(key) = editor.replay.next_key(floor) {
        if !type_key(editor, key) {
            break;
        }
    }
    editor.replay.queue.truncate(floor);
    editor.replay.typing_queue_at = outer;
}

/// `.` runs its keys ahead of anything a macro has left.
fn type_redo_keys(editor: &mut Editor, keys: &[KeyEvent]) {
    let outer = editor.replay.typing_queue_at.take();
    for &key in keys {
        if !type_key(editor, key) {
            break;
        }
    }
    editor.replay.typing_queue_at = outer;
}

/// Type one key of a playback. False when the playback has to stop.
fn type_key(editor: &mut Editor, key: KeyEvent) -> bool {
    if editor.replay.interrupt_requested() {
        return false;
    }
    editor.replay.forget_failure();
    handle_key(editor, key);
    !editor.replay.failed && !editor.should_quit
}

/// Run `play` as one playback: a single undo step, which Ctrl+C can stop.
fn playback(editor: &mut Editor, play: impl FnOnce(&mut Editor)) {
    if editor.replay.nesting == MAX_NESTED_PLAYBACKS {
        editor.set_error("Macro stopped: nested too deeply");
        return;
    }
    if editor.replay.nesting == 0 {
        editor.replay.start_watching();
    }
    editor.replay.nesting += 1;
    editor
        .undo_stack
        .begin_compound_group(editor.cursor.line, editor.cursor.col);
    play(editor);
    editor.replay.nesting -= 1;

    let outermost = editor.replay.nesting == 0;
    let interrupted = outermost && std::mem::take(&mut editor.replay.interrupted);
    if interrupted {
        abandon_unfinished_command(editor);
        editor.dot_repeat.abandon_candidate();
    }
    if outermost && matches!(editor.mode, Mode::Insert | Mode::Replace) {
        editor.undo_stack.release_compound_group();
    } else {
        editor
            .undo_stack
            .end_compound_group(editor.cursor.line, editor.cursor.col);
    }
    if interrupted {
        editor.clamp_cursor();
        editor.scroll_to_cursor();
        editor.set_status("Interrupted");
    }
}

/// Back to Normal mode with no command half typed, as after `:normal`.
fn abandon_unfinished_command(editor: &mut Editor) {
    editor.input_state.reset();
    editor.pending_insert_normal_once = false;
    editor.leader_sequence = None;
    editor.leader_sequence_start = None;
    editor.leader_pending_action = None;
    editor.labeled_jump = None;
    match editor.mode {
        Mode::Insert | Mode::Replace => editor.enter_normal_mode(),
        Mode::Visual | Mode::VisualLine | Mode::VisualBlock => editor.exit_visual_mode(),
        Mode::Search => editor.exit_search_mode(),
        Mode::Command => editor.exit_command_mode(),
        _ => {}
    }
}
