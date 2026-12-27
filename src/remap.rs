//! Typing the keys of a user mapping: `[[keymap.normal]]`, `[[keymap.visual]]`,
//! and leader actions written as keys.
//!
//! Mapped keys are typed like any others, so each goes to the mode the ones
//! before it left the editor in, as after Vim's `:nnoremap` and `:xnoremap`.
//! Two rules keep that from recursing on the Rust stack until it overflows:
//!
//! - Mappings are not applied to keys that come from a mapping, like Vim's
//!   `noremap`. `n` -> `nzz` runs the built-in `n`.
//! - The leader key still works inside a mapping, so one mapping can reach a
//!   leader action and that one can reach another. Nesting is capped, and
//!   hitting the cap stops every level at once.
//!
//! A macro played from a mapping (`@a`) is covered by the first rule too, so
//! its keys are not remapped. Vim would remap them.
//!
//! Mapped keys are not recorded, one mapping is one undo step, and a command
//! that fails drops the keys a mapping has left, all as in Vim.

use crossterm::event::KeyEvent;

use crate::editor::{Editor, Mode};
use crate::terminal::handle_key;

/// Mappings allowed inside one another through the leader key. Real configs
/// nest once or twice, and each level re-enters the key handler, so this
/// stays small.
const MAX_REMAP_DEPTH: usize = 8;

/// The typed keys that set off a mapping.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Trigger {
    Key,
    LeaderSequence,
}

#[derive(Debug, Default)]
pub(crate) struct RemapState {
    depth: usize,
    /// The nesting limit was hit. Every level drops the keys it has left.
    aborted: bool,
    /// What a recording holds of the trigger while the first mapped key runs.
    recorded_trigger: Option<Trigger>,
}

impl RemapState {
    /// The key being handled came from a mapping, not from the user.
    pub(crate) fn replaying(&self) -> bool {
        self.depth > 0
    }

    /// Mappings running inside one another.
    pub(crate) fn depth(&self) -> usize {
        self.depth
    }
}

impl Editor {
    /// Whether a key can set off a mapping. Vim maps neither the keys of a
    /// mapping nor those `.` types again.
    pub(crate) fn applies_mappings(&self) -> bool {
        !self.remap.replaying() && !self.dot_repeat.is_replaying()
    }

    /// Whether the key being handled goes into the macro being recorded: only
    /// what the user types does.
    pub(crate) fn records_typed_keys(&self) -> bool {
        self.macros.is_recording() && !self.replay.playing() && !self.remap.replaying()
    }
}

/// Type the keys of a mapping, until one of them fails.
pub(crate) fn type_keys(editor: &mut Editor, keys: &[KeyEvent], trigger: Trigger) {
    if !begin(editor, trigger) {
        return;
    }
    for &key in keys {
        if editor.remap.aborted || editor.replay.failed() || editor.should_quit {
            break;
        }
        handle_key(editor, key);
        editor.remap.recorded_trigger = None;
    }
    finish(editor);
}

/// A mapped `q` is about to end a recording. As in Vim, the trigger is left out
/// of the register only when `q` is the first key it stands for.
pub(crate) fn forget_recorded_trigger(editor: &mut Editor) {
    match editor.remap.recorded_trigger.take() {
        Some(Trigger::Key) => editor.macros.drop_last_key(),
        Some(Trigger::LeaderSequence) => editor.macros.discard_current_command(),
        None => {}
    }
}

/// Start a mapping. Returns false, and stops the mappings already running,
/// when they are nested too deep. Pair with [`finish`].
fn begin(editor: &mut Editor, trigger: Trigger) -> bool {
    if editor.remap.depth == MAX_REMAP_DEPTH {
        editor.remap.aborted = true;
        return false;
    }
    if editor.remap.depth == 0 {
        editor.replay.forget_failure();
        editor.remap.recorded_trigger = (!editor.replay.playing()).then_some(trigger);
        editor
            .undo_stack
            .begin_compound_group(editor.cursor.line, editor.cursor.col);
        editor.undo_stack.anchor_next_change();
    }
    editor.remap.depth += 1;
    true
}

/// End the mapping started by [`begin`]. Left typing, what the user types next
/// is part of its undo step, unless `CTRL-O` had just come back.
fn finish(editor: &mut Editor) {
    editor.remap.depth -= 1;
    if editor.remap.depth > 0 {
        return;
    }
    editor.remap.recorded_trigger = None;
    let typing = matches!(editor.mode, Mode::Insert | Mode::Replace);
    if typing && !editor.typing_resumed_without_input() {
        editor.undo_stack.release_compound_group();
    } else {
        editor.undo_stack.end_compound_group();
        if typing {
            editor
                .undo_stack
                .begin_undo_group(editor.cursor.line, editor.cursor.col);
        }
    }
    if std::mem::take(&mut editor.remap.aborted) {
        // The dropped keys may have left half a command or a leader
        // sequence pending.
        editor.input_state.reset();
        editor.leader_sequence = None;
        editor.leader_sequence_start = None;
        editor.leader_pending_action = None;
        editor.set_error("Recursive mapping stopped: a leader mapping runs itself");
    }
}
