//! What follows `r`: a character, or `CTRL-V`, `CTRL-K`, `CTRL-E` or `CTRL-Y`
//! (:h r).

use super::char_argument::{char_argument, is_control_of};
use super::literal_key::{Literal, LiteralKey};
use crossterm::event::{KeyCode, KeyEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReplaceArgument {
    /// The command needs another key.
    More,
    /// An ordinary key, where `\r` and `\n` stand for a line break.
    With(char),
    /// A character read with `CTRL-V`, which never breaks a line.
    Literal {
        ch: char,
        retype: bool,
    },
    /// `CTRL-E` and `CTRL-Y`: the character below or above.
    FromLine {
        above: bool,
    },
    Cancel,
    Fail,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) enum ReplaceReader {
    #[default]
    First,
    Literal(LiteralKey),
    /// Digraphs are not supported: `CTRL-K` takes its two keys and fails.
    Digraph {
        keys_left: u8,
    },
}

impl ReplaceReader {
    pub(crate) fn feed(&mut self, key: KeyEvent) -> ReplaceArgument {
        let escape = key.code == KeyCode::Esc || is_control_of(key, "[");
        match self {
            Self::First if escape => ReplaceArgument::Cancel,
            Self::First if is_control_of(key, "vq") => {
                *self = Self::Literal(LiteralKey::default());
                ReplaceArgument::More
            }
            Self::First if is_control_of(key, "k") => {
                *self = Self::Digraph { keys_left: 2 };
                ReplaceArgument::More
            }
            Self::First if is_control_of(key, "e") => ReplaceArgument::FromLine { above: false },
            Self::First if is_control_of(key, "y") => ReplaceArgument::FromLine { above: true },
            Self::First => char_argument(key).map_or(ReplaceArgument::Fail, ReplaceArgument::With),
            Self::Literal(literal) => match literal.feed(key) {
                None => ReplaceArgument::More,
                Some(Literal::Char { ch, retype }) => ReplaceArgument::Literal { ch, retype },
                Some(Literal::Invalid) => ReplaceArgument::Fail,
            },
            Self::Digraph { keys_left } => {
                *keys_left -= 1;
                if escape || *keys_left == 0 {
                    ReplaceArgument::Fail
                } else {
                    ReplaceArgument::More
                }
            }
        }
    }
}
