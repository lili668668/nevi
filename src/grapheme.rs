//! A character as Neovim counts one (`:h mbyte-combining`): a base with its
//! combining characters, an emoji sequence, a flag. Columns stay char
//! indices; this says which of them a character starts at.

use ropey::RopeSlice;
use unicode_segmentation::GraphemeCursor;

/// Chars that can be read by index.
pub(crate) trait CharText {
    fn char_count(&self) -> usize;
    fn char_at(&self, index: usize) -> char;

    /// How many regional indicators stand right before `index`.
    fn indicators_before(&self, index: usize) -> usize {
        (0..index)
            .rev()
            .take_while(|&at| is_indicator(self.char_at(at)))
            .count()
    }
}

impl CharText for RopeSlice<'_> {
    fn char_count(&self) -> usize {
        self.len_chars()
    }

    fn char_at(&self, index: usize) -> char {
        self.char(index)
    }

    fn indicators_before(&self, index: usize) -> usize {
        let mut chars = self.chars_at(index);
        std::iter::from_fn(|| chars.prev())
            .take_while(|&ch| is_indicator(ch))
            .count()
    }
}

impl CharText for [char] {
    fn char_count(&self) -> usize {
        self.len()
    }

    fn char_at(&self, index: usize) -> char {
        self[index]
    }
}

/// Half of a flag. They pair up from the first of a run.
pub(crate) fn is_indicator(ch: char) -> bool {
    matches!(ch, '\u{1f1e6}'..='\u{1f1ff}')
}

/// Kana and ideographs, which never combine with each other.
fn stands_alone(ch: char) -> bool {
    matches!(ch, '\u{3041}'..='\u{3096}' | '\u{30a0}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}')
}

/// Whether `next`, the last of `text`, belongs to the character before it,
/// which ends in `previous`. Neovim follows the Unicode grapheme rules,
/// except that ASCII always starts a character and that an Arabic lam takes
/// an alef after it.
fn continues(previous: char, next: char, text: &str) -> bool {
    if next.is_ascii() {
        return false;
    }
    if previous == '\u{644}' && matches!(next, '\u{622}' | '\u{623}' | '\u{625}' | '\u{627}') {
        return true;
    }
    if stands_alone(next) && (previous.is_ascii() || stands_alone(previous)) {
        return false;
    }
    GraphemeCursor::new(text.len() - next.len_utf8(), text.len(), true)
        .is_boundary(text, 0)
        .is_ok_and(|is_boundary| !is_boundary)
}

/// Add `next` to `character` if it belongs to it. Its cost does not grow with
/// the character, so a whole line can be read this way.
pub(crate) fn join(character: &mut String, next: char) -> bool {
    let Some(previous) = character.chars().next_back() else {
        return false;
    };
    character.push(next);
    let joined = continues(previous, next, character);
    if !joined {
        character.pop();
    }
    joined
}

/// Whether the two chars alone make one character.
fn joins(previous: char, next: char) -> bool {
    let mut bytes = [0; 8];
    let middle = previous.encode_utf8(&mut bytes).len();
    let end = middle + next.encode_utf8(&mut bytes[middle..]).len();
    std::str::from_utf8(&bytes[..end]).is_ok_and(|pair| continues(previous, next, pair))
}

/// Whether the char at `index` belongs to the one before for the sake of what
/// precedes that: an emoji before a joiner, or an Indic consonant before a
/// virama. Only the text back to the last char that stands on its own is read.
fn joins_by_context<T: CharText + ?Sized>(text: &T, index: usize) -> bool {
    let mut from = index - 1;
    while from > 0 && joins('x', text.char_at(from)) {
        from -= 1;
    }
    let mut character: String = (from..index).map(|at| text.char_at(at)).collect();
    join(&mut character, text.char_at(index))
}

/// Whether a character starts at `index`. The end of the text counts, and so
/// does everything past it.
pub(crate) fn is_start<T: CharText + ?Sized>(text: &T, index: usize) -> bool {
    if index == 0 || index >= text.char_count() {
        return true;
    }
    let ch = text.char_at(index);
    if ch.is_ascii() {
        return true;
    }
    let previous = text.char_at(index - 1);
    if is_indicator(previous) && is_indicator(ch) {
        return text.indicators_before(index) % 2 == 0;
    }
    if joins(previous, ch) {
        return false;
    }
    let context_may_join =
        previous == '\u{200d}' || (matches!(ch, '\u{900}'..='\u{d7f}') && joins('x', previous));
    !context_may_join || !joins_by_context(text, index)
}

/// Where the character holding `index` starts.
pub(crate) fn start<T: CharText + ?Sized>(text: &T, mut index: usize) -> usize {
    while index > 0 && index < text.char_count() {
        if is_indicator(text.char_at(index)) && is_indicator(text.char_at(index - 1)) {
            let before = text.indicators_before(index);
            if before % 2 == 0 {
                break;
            }
            index -= 1;
            if before > 1 {
                break;
            }
        } else if is_start(text, index) {
            break;
        } else {
            index -= 1;
        }
    }
    index
}

/// Where the character after the one holding `index` starts.
pub(crate) fn end<T: CharText + ?Sized>(text: &T, index: usize) -> usize {
    let mut end = index + 1;
    while !is_start(text, end) {
        end += 1;
    }
    end
}

/// [`end`] for an `index` that starts a character, which spares a run of
/// flags from being counted.
pub(crate) fn next<T: CharText + ?Sized>(text: &T, index: usize) -> usize {
    let len = text.char_count();
    let mut end = index + 1;
    if end < len && is_indicator(text.char_at(index)) && is_indicator(text.char_at(end)) {
        end += 1;
        if end < len && is_indicator(text.char_at(end)) {
            return end;
        }
    }
    while !is_start(text, end) {
        end += 1;
    }
    end
}

/// Where the `count`th character from the one holding `index` ends, going no
/// further than the end of the text.
pub(crate) fn forward<T: CharText + ?Sized>(text: &T, index: usize, count: usize) -> usize {
    let len = text.char_count();
    if count == 0 || index >= len {
        return index.min(len);
    }
    let mut at = start(text, index);
    for _ in 0..count {
        if at >= len {
            break;
        }
        at = next(text, at);
    }
    at.min(len)
}

/// Where the `count`th character before `index` starts, going no further than
/// the start of the text.
pub(crate) fn backward<T: CharText + ?Sized>(text: &T, index: usize, count: usize) -> usize {
    let flag = |at: usize| is_indicator(text.char_at(at));
    let mut at = index;
    for step in 0..count {
        if at == 0 {
            break;
        }
        let among_flags = step > 0 && at >= 3 && at < text.char_count() && (at - 3..=at).all(flag);
        at = if among_flags {
            at - 2
        } else {
            start(text, at - 1)
        };
    }
    at
}

/// The char indices where the characters before and after `cursor` in `text`
/// start and end, for a prompt whose cursor counts chars.
pub(crate) fn around(text: &str, cursor: usize) -> (usize, usize) {
    let chars: Vec<char> = text.chars().collect();
    let chars = chars.as_slice();
    let cursor = cursor.min(chars.len());
    (backward(chars, cursor, 1), forward(chars, cursor, 1))
}

/// Each char of `chars` replaced by the first of the character it is in,
/// which decides what kind of word it belongs to.
pub(crate) fn bases(chars: &[char]) -> Vec<char> {
    let mut character = String::new();
    let mut base = '\0';
    chars
        .iter()
        .map(|&ch| {
            if !join(&mut character, ch) {
                character.clear();
                character.push(ch);
                base = ch;
            }
            base
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn starts(text: &str) -> Vec<usize> {
        let chars: Vec<char> = text.chars().collect();
        let rope = ropey::Rope::from_str(text);
        (0..chars.len())
            .filter(|&index| {
                let start = is_start(chars.as_slice(), index);
                assert_eq!(start, is_start(&rope.slice(..), index), "{text:?} {index}");
                start
            })
            .collect()
    }

    #[test]
    fn characters_start_where_neovim_counts_them() {
        assert_eq!(starts("ae\u{301}\u{302}b"), [0, 1, 4]);
        assert_eq!(starts("\u{301}\u{302}a"), [0, 2]);
        assert_eq!(starts("a\t\u{301}b"), [0, 1, 2, 3]);
        assert_eq!(starts("a \u{301}b"), [0, 1, 3]);
        assert_eq!(starts("\u{200b}\u{301}"), [0, 1]);
        assert_eq!(starts("x\u{200d}\u{1f600}"), [0, 2]);
        assert_eq!(
            starts("\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}a"),
            [0, 5]
        );
        assert_eq!(starts("\u{1f44d}\u{1f3fd}\u{2764}\u{fe0f}"), [0, 2]);
        assert_eq!(starts("\u{1100}\u{1161}\u{11a8}\u{ac00}\u{11a8}"), [0, 3]);
        assert_eq!(starts("\u{915}\u{94d}\u{937}\u{915}\u{93e}"), [0, 3]);
        assert_eq!(starts("\u{644}\u{627}\u{644}\u{64e}\u{627}"), [0, 2, 4]);
        assert_eq!(starts("\u{600}x\u{600}\u{e9}"), [0, 1, 2]);
        assert_eq!(starts("中中e\u{301}中"), [0, 1, 2, 4]);
    }

    #[test]
    fn flags_pair_regional_indicators_from_the_first() {
        let indicator = "\u{1f1fa}";
        for count in 1..=5 {
            let expected: Vec<usize> = (0..count).step_by(2).collect();
            assert_eq!(starts(&indicator.repeat(count)), expected, "{count}");
        }
    }

    /// Where characters start when `text` is read once from its start.
    fn read_through(text: &[char]) -> Vec<usize> {
        let mut character = String::new();
        let mut starts = Vec::new();
        for (index, &ch) in text.iter().enumerate() {
            if !join(&mut character, ch) {
                character.clear();
                character.push(ch);
                starts.push(index);
            }
        }
        starts.push(text.len());
        starts
    }

    /// Every step looks only near where it is, so each is held against a
    /// reading of the whole text, over mixtures of what depends on context.
    #[test]
    fn stepping_agrees_with_reading_the_line_once() {
        const PIECES: [char; 16] = [
            'a',
            ' ',
            '\u{1f1fa}',
            '\u{1f1fa}',
            '\u{600}',
            '\u{301}',
            '\u{200d}',
            '\u{1f468}',
            '\u{915}',
            '\u{94d}',
            '\u{93e}',
            '\u{1100}',
            '\u{1161}',
            '\u{644}',
            '\u{627}',
            '\u{fe0f}',
        ];
        let mut seed = 1u64;
        let mut random = |below: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) as usize % below
        };
        for _ in 0..30_000 {
            let text: Vec<char> = (0..1 + random(12))
                .map(|_| PIECES[random(PIECES.len())])
                .collect();
            let text = text.as_slice();
            let starts = read_through(text);
            for index in 0..text.len() {
                let at = starts.partition_point(|&start| start <= index) - 1;
                assert_eq!(
                    is_start(text, index),
                    starts[at] == index,
                    "{text:?} {index}"
                );
                assert_eq!(start(text, index), starts[at], "{text:?} {index}");
                assert_eq!(end(text, index), starts[at + 1], "{text:?} {index}");
                if starts[at] == index {
                    assert_eq!(next(text, index), starts[at + 1], "{text:?} {index}");
                }
                for count in 1..4 {
                    let past = starts[(at + count).min(starts.len() - 1)];
                    assert_eq!(forward(text, index, count), past, "{text:?} {index}");
                }
            }
            for index in 0..=text.len() {
                let before = starts.partition_point(|&start| start < index);
                for count in 1..6 {
                    let back = starts[before.saturating_sub(count)];
                    assert_eq!(
                        backward(text, index, count),
                        back,
                        "{text:?} {index} {count}"
                    );
                }
            }
        }
    }

    #[test]
    fn steps_cross_whole_characters() {
        let text: Vec<char> = "ae\u{301}be\u{301}".chars().collect();
        let text = text.as_slice();
        assert_eq!(start(text, 2), 1);
        assert_eq!(end(text, 1), 3);
        assert_eq!(forward(text, 0, 2), 3);
        assert_eq!(forward(text, 3, 9), 6);
        assert_eq!(backward(text, 6, 1), 4);
        assert_eq!(backward(text, 4, 9), 0);
    }
}
