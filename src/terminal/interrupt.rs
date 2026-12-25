//! Watching for Ctrl+C while a macro or `.` plays, without losing the other
//! keys typed meanwhile.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use super::session::{self, HangupProbe};
use super::{SHORTEST_POLL, Terminal};

/// Events read ahead of the event loop, which takes them first.
pub(super) type TypedAhead = Rc<RefCell<VecDeque<Event>>>;

/// Read what is waiting up to a Ctrl+C. True if there was one; every other
/// event is kept in order.
pub(super) fn read_ahead_to_interrupt(
    typed_ahead: &mut VecDeque<Event>,
    mut next_waiting: impl FnMut() -> io::Result<Option<Event>>,
) -> bool {
    while let Ok(Some(event)) = next_waiting() {
        if is_interrupt(&event) {
            return true;
        }
        typed_ahead.push_back(event);
    }
    false
}

fn is_interrupt(event: &Event) -> bool {
    matches!(
        event,
        Event::Key(KeyEvent {
            code: KeyCode::Char('c'),
            modifiers,
            kind: KeyEventKind::Press | KeyEventKind::Repeat,
            ..
        }) if *modifiers == KeyModifiers::CONTROL
    )
}

fn next_tty_event(probe: Option<&HangupProbe>) -> io::Result<Option<Event>> {
    if let Some(probe) = probe {
        probe.check(std::time::Duration::ZERO)?;
    }
    if event::poll(SHORTEST_POLL)? {
        Ok(Some(event::read()?))
    } else {
        Ok(None)
    }
}

impl Terminal {
    /// Tells a running playback to stop: Ctrl+C was typed, or the editor was
    /// asked to shut down. Give it to `Editor::set_interrupt_check`.
    pub fn interrupt_check(&self) -> impl FnMut() -> bool + 'static {
        let typed_ahead = Rc::clone(&self.typed_ahead);
        let probe = HangupProbe::for_controlling_tty();
        move || {
            let mut hung_up = false;
            let interrupted = read_ahead_to_interrupt(&mut typed_ahead.borrow_mut(), || {
                next_tty_event(probe.as_ref()).inspect_err(|_| hung_up = true)
            });
            interrupted || hung_up || session::shutdown_signal_pending()
        }
    }
}
