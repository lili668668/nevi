//! Matching text with combining characters as Neovim does (:h patterns-composing):
//! `.`, classes and collections take a whole character, a literal takes one
//! code point, and a match cannot end in front of a combining mark.

use std::sync::LazyLock;

use regex::Regex;

/// The marks Neovim calls composing, as a bracket body.
pub(super) const MARKS: &str = "\\p{Mn}\\p{Me}";

/// The rest of a character, after its first code point.
pub(super) const REST: &str = "(?:[\\p{gcb=Extend}\\p{gcb=SpacingMark}\\x{200D}]\
|(?<=\\x{200D})\\p{Extended_Pictographic}\
|(?<=\\p{gcb=L})[\\p{gcb=L}\\p{gcb=V}\\p{gcb=LV}\\p{gcb=LVT}]\
|(?<=[\\p{gcb=LV}\\p{gcb=V}])[\\p{gcb=V}\\p{gcb=T}]\
|(?<=[\\p{gcb=LVT}\\p{gcb=T}])\\p{gcb=T}\
|(?<=\\x{644})[\\x{622}\\x{623}\\x{625}\\x{627}]\
|(?<=[\\x{94D}\\x{9CD}\\x{ACD}\\x{B4D}\\x{C4D}\\x{D4D}])\
[\\x{915}-\\x{939}\\x{958}-\\x{95F}\\x{995}-\\x{9B9}\\x{A95}-\\x{AB9}\
\\x{B15}-\\x{B39}\\x{C15}-\\x{C39}\\x{D15}-\\x{D3A}])*";

/// Where a match may begin: not on a mark that belongs to what precedes it.
pub(super) const MATCH_START: &str = "(?:(?<![^\\n])|(?![\\p{Mn}\\p{Me}]))";

static MARK: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new("^[\\p{Mn}\\p{Me}]").ok());

/// Whether `ch` is a combining mark.
pub(super) fn is_mark(ch: char) -> bool {
    !ch.is_ascii()
        && MARK
            .as_ref()
            .is_some_and(|mark| mark.is_match(ch.encode_utf8(&mut [0; 4])))
}

/// `atom`, which matches one code point, taking a whole character.
pub(super) fn whole_character(atom: &str) -> String {
    format!("(?<!\\x{{200D}})(?:(?={atom})\\p{{gcb=RI}}{{2}}|{atom}){REST}")
}

/// `\<`, where marks are part of the word before.
pub(super) fn word_start(keyword: &str) -> String {
    format!(
        "(?<![{keyword}])(?<![{keyword}][{MARKS}])(?<![{keyword}][{MARKS}][{MARKS}])(?=[{keyword}])"
    )
}

/// `\>`, after the marks of the last character of the word.
pub(super) fn word_end(keyword: &str) -> String {
    format!(
        "(?:(?<=[{keyword}])|(?<=[{keyword}][{MARKS}])|(?<=[{keyword}][{MARKS}][{MARKS}]))\
(?![{keyword}{MARKS}])"
    )
}
