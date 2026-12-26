//! The character `CTRL-V` reads, typed as one key or as its code (:h i_CTRL-V).

use super::char_argument::is_control_of;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// What the keys after `CTRL-V` stand for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Literal {
    /// `retype` is set when the key just read only ended the code, so it is
    /// still to be typed.
    Char { ch: char, retype: bool },
    /// A key with no character, or a code that is none.
    Invalid,
}

#[derive(Debug, Clone, Copy, Default)]
enum Base {
    #[default]
    Decimal,
    Octal,
    Hex,
    Unicode(usize),
}

impl Base {
    fn radix(self) -> u32 {
        match self {
            Self::Decimal => 10,
            Self::Octal => 8,
            Self::Hex | Self::Unicode(_) => 16,
        }
    }

    fn max_digits(self) -> usize {
        match self {
            Self::Decimal | Self::Octal => 3,
            Self::Hex => 2,
            Self::Unicode(digits) => digits,
        }
    }
}

/// The keys read since `CTRL-V`.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LiteralKey {
    base: Base,
    digits: usize,
    value: u32,
}

impl LiteralKey {
    /// Takes the next key, and returns None while the code can still go on.
    pub(crate) fn feed(&mut self, key: KeyEvent) -> Option<Literal> {
        let chorded = key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
        let plain = match key.code {
            KeyCode::Char(ch) if !chorded => Some(ch),
            _ => None,
        };
        match plain {
            Some('x' | 'X') => self.base = Base::Hex,
            Some('o' | 'O') => self.base = Base::Octal,
            Some('u') => self.base = Base::Unicode(4),
            Some('U') => self.base = Base::Unicode(8),
            _ => {
                let Some(digit) = plain.and_then(|ch| ch.to_digit(self.base.radix())) else {
                    return Some(if self.digits == 0 {
                        literal(typed_char(key), false)
                    } else {
                        literal(self.coded_char(), true)
                    });
                };
                self.value = self.value * self.base.radix() + digit;
                if !matches!(self.base, Base::Unicode(_)) {
                    self.value = self.value.min(255);
                }
                self.digits += 1;
                if self.digits >= self.base.max_digits() {
                    return Some(literal(self.coded_char(), false));
                }
            }
        }
        None
    }

    fn coded_char(&self) -> Option<char> {
        char::from_u32(self.value)
    }
}

/// Vim keeps a NUL byte of a line as NL, so both come out as NUL.
fn literal(ch: Option<char>, retype: bool) -> Literal {
    match ch {
        Some(ch) => Literal::Char {
            ch: if ch == '\n' { '\0' } else { ch },
            retype,
        },
        None => Literal::Invalid,
    }
}

fn typed_char(key: KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Tab => Some('\t'),
        KeyCode::Enter => Some('\r'),
        KeyCode::Esc => Some('\u{1b}'),
        KeyCode::Char(ch) if is_control_of(key, "abcdefghijklmnopqrstuvwxyz[\\]^_") => {
            Some(char::from(ch.to_ascii_uppercase() as u8 & 0x1f))
        }
        KeyCode::Char(_) if key.modifiers.contains(KeyModifiers::CONTROL) => None,
        KeyCode::Char(ch) => Some(ch),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(keys: &str) -> Option<Literal> {
        let mut reader = LiteralKey::default();
        keys.chars()
            .map(|ch| reader.feed(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)))
            .last()
            .flatten()
    }

    fn whole(ch: char) -> Option<Literal> {
        Some(Literal::Char { ch, retype: false })
    }

    #[test]
    fn a_code_ends_at_its_last_digit_or_at_another_key() {
        assert_eq!(read("065"), whole('A'));
        assert_eq!(read("x41"), whole('A'));
        assert_eq!(read("o101"), whole('A'));
        assert_eq!(read("u20ac"), whole('\u{20ac}'));
        assert_eq!(read("U0001f600"), whole('\u{1f600}'));
        assert_eq!(read("999"), whole('\u{ff}'));
        assert_eq!(read("000"), whole('\0'));
        assert_eq!(
            read("65q"),
            Some(Literal::Char {
                ch: 'A',
                retype: true
            })
        );
        assert_eq!(read("xq"), whole('q'));
        assert_eq!(read("ud800"), Some(Literal::Invalid));
    }
}
