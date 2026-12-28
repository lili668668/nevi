//! What can follow a `g` typed in Normal or Visual mode, listed from the
//! `:Keymaps` cheatsheet.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::{Editor, Mode};
use crate::finder::{KeybindEntry, load_keybinds};

/// One key that can follow `g` and what it then does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GHint {
    pub key: String,
    pub description: String,
}

struct GHints {
    normal: Vec<GHint>,
    visual: Vec<GHint>,
}

fn g_hints() -> &'static GHints {
    static HINTS: OnceLock<GHints> = OnceLock::new();
    HINTS.get_or_init(|| {
        let entries = load_keybinds();
        GHints {
            normal: hints_of_mode(&entries, "normal"),
            visual: hints_of_mode(&entries, "visual"),
        }
    })
}

/// One hint for each key after `g`. `gu{motion}` and `guu` share the key `u`,
/// which the form without a doubled key describes.
fn hints_of_mode(entries: &[KeybindEntry], mode: &str) -> Vec<GHint> {
    let mut hints = BTreeMap::new();
    for entry in entries {
        if entry.mode != mode || entry.status == "planned" {
            continue;
        }
        let Some(rest) = entry.key.strip_prefix('g').filter(|rest| !rest.is_empty()) else {
            continue;
        };
        let (key, suffix) = split_next_key(rest);
        let is_primary = suffix.is_empty() || suffix.starts_with('{');
        let order = key_order(key);
        let hint = || {
            (
                is_primary,
                GHint {
                    key: key.to_string(),
                    description: entry.desc.clone(),
                },
            )
        };
        let listed = hints.entry(order).or_insert_with(hint);
        if is_primary && !listed.0 {
            *listed = hint();
        }
    }
    hints.into_values().map(|(_, hint)| hint).collect()
}

fn split_next_key(rest: &str) -> (&str, &str) {
    let named_end = rest
        .starts_with('<')
        .then(|| rest.find('>'))
        .flatten()
        .map(|end| end + 1);
    let end = named_end.unwrap_or_else(|| rest.chars().next().map_or(0, char::len_utf8));
    rest.split_at(end)
}

/// Letters first, each lowercase one before its capital, then punctuation,
/// then named keys.
fn key_order(key: &str) -> (u8, String, String) {
    let group = match key.chars().next() {
        _ if key.chars().count() > 1 => 2,
        Some(ch) if ch.is_ascii_alphabetic() => 0,
        _ => 1,
    };
    let is_capital = key.chars().all(|ch| ch.is_ascii_uppercase());
    (
        group,
        key.to_ascii_lowercase(),
        format!("{}{key}", u8::from(is_capital)),
    )
}

impl Editor {
    /// The keys to list while a `g` waits for its second key: none after an
    /// operator, in Select mode or while something else takes the keys.
    pub(crate) fn g_popup_items(&self) -> &'static [GHint] {
        if !self.settings.keymap.show_g_popup || !self.awaits_g_command() {
            return &[];
        }
        match self.mode {
            Mode::Normal => &g_hints().normal,
            Mode::Visual | Mode::VisualLine | Mode::VisualBlock => &g_hints().visual,
            _ => &[],
        }
    }

    fn awaits_g_command(&self) -> bool {
        self.input_state.partial_key == Some('g')
            && self.input_state.pending_operator.is_none()
            && !self.is_select_mode()
            && !self.floating_terminal.is_visible()
            && self.markdown_preview.is_none()
            && self.references_picker.is_none()
            && self.code_actions_picker.is_none()
            && self.theme_picker.is_none()
            && self.labeled_jump.is_none()
            && self.pending_expression_register.is_none()
            && !self.has_ex_question()
    }
}
