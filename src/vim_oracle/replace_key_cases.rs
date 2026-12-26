//! `r` with `CTRL-V`, `CTRL-E` and `CTRL-Y`.

use super::OracleCase;

const TEXT: &str = "abcdefgh\n\tXY\nijklmnop\nqr\n";
const LINE: &str = "abc def\n";

const fn case(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// Verified against real Neovim.
pub(super) const REPLACE_KEY_CASES: &[OracleCase] = &[
    case("CTRL-V reads a decimal code", TEXT, "r<C-v>065"),
    case("CTRL-Q reads the same codes", TEXT, "r<C-q>065"),
    case("a hexadecimal code", TEXT, "r<C-v>x41"),
    case("an octal code", TEXT, "r<C-v>o101"),
    case("a four digit code point", TEXT, "r<C-v>u20ac"),
    case("an eight digit code point", TEXT, "r<C-v>U0001f600"),
    case(
        "a code above a byte stops at the largest one",
        TEXT,
        "r<C-v>999",
    ),
    case("a literal letter", TEXT, "r<C-v>a"),
    case("a literal escape", TEXT, "r<C-v><Esc>"),
    case(
        "a literal enter does not break the line",
        TEXT,
        "3r<C-v><CR>x",
    ),
    case("a literal tab", TEXT, "r<C-v><Tab>x"),
    case("the key that ends a code is typed", LINE, "r<C-v>65lx"),
    case("a count typed after a short code", LINE, "r<C-v>65l2x"),
    case(
        "a prefix typed after a digit changes the base",
        LINE,
        "r<C-v>1x41l",
    ),
    case(
        "dot repeats the character and not the key after it",
        TEXT,
        "r<C-v>65j.",
    ),
    case("dot repeats a counted literal", TEXT, "2r<C-v>x41l."),
    case("a new count for dot on a literal", TEXT, "r<C-v>x41l3."),
    case("a macro records the code once", LINE, "qqr<C-v>65lq@qx"),
    case(
        "q after a short code ends the recording",
        LINE,
        "qqr<C-v>65qlx",
    ),
    case("a literal replace is one undo step", TEXT, "llr<C-v>65lu"),
    case(
        "a count beyond the line fails a literal replace",
        LINE,
        "$2r<C-v>x41x",
    ),
    case("a literal in a Visual selection", TEXT, "vllr<C-v>065"),
    case("a literal in a linewise selection", TEXT, "Vr<C-v>065"),
    case("a literal in a block", TEXT, "<C-v>jjlr<C-v>065"),
    case(
        "a literal enter in a block does not break the lines",
        TEXT,
        "<C-v>jlr<C-v><CR>x",
    ),
    case(
        "dot repeats a literal Visual replace",
        TEXT,
        "vlr<C-v>x41ll.",
    ),
    case(
        "CTRL-E is a plain control character in Visual mode",
        TEXT,
        "vllr<C-e>",
    ),
    case(
        "CTRL-E copies the character below a tab cell by cell",
        TEXT,
        "r<C-e>",
    ),
    case(
        "CTRL-Y above the first line changes nothing",
        TEXT,
        "r<C-y>",
    ),
    case("CTRL-Y from a tab reads at its last cell", TEXT, "jr<C-y>"),
    case("CTRL-E from a tab reads at its last cell", TEXT, "jr<C-e>"),
    case("CTRL-Y copies a tab as a tab", TEXT, "jjr<C-y>"),
    case("CTRL-Y below a tab", TEXT, "jjlr<C-y>"),
    case(
        "a counted copy follows the screen columns as they move",
        TEXT,
        "3r<C-e>",
    ),
    case(
        "a copy keeps what the other line does not reach",
        TEXT,
        "5lr<C-e>",
    ),
    case(
        "a counted copy past the end of the line fails",
        TEXT,
        "jj9r<C-y>",
    ),
    case(
        "dot copies from the line next to the cursor",
        TEXT,
        "jjr<C-y>jl.",
    ),
    case(
        "a copy that changes nothing is an undo step",
        LINE,
        "xr<C-y>u",
    ),
    case(
        "a copy without a source does not stop a macro",
        TEXT,
        "qqr<C-y>xq@q",
    ),
];
