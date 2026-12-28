use super::OracleCase;

const WORDS: &str = "foo.bar(baz) qux  end\n  second-line.x here\n\nlast one\n";

const fn case(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// The cursor keys with Shift or Control, and `<Insert>`, verified against real
/// Neovim.
pub(super) const CURSOR_KEY_CASES: &[OracleCase] = &[
    case("Shift-Right is w", WORDS, "<S-Right><S-Right>iQ<Esc>"),
    case("Control-Right is W", WORDS, "<C-Right>iQ<Esc>"),
    case("Shift-Left is b", WORDS, "$<S-Left><S-Left>iQ<Esc>"),
    case("Control-Left is B", WORDS, "$<C-Left>iQ<Esc>"),
    case("Control-Shift-Right is w", WORDS, "<C-S-Right>iQ<Esc>"),
    case("Control-Shift-Left is b", WORDS, "$<C-S-Left>iQ<Esc>"),
    case("a word key with a count", WORDS, "3<S-Right>iQ<Esc>"),
    case("delete with Shift-Right", WORDS, "d<S-Right>"),
    case("delete with Control-Left", WORDS, "$d<C-Left>"),
    case(
        "change with Shift-Right stops at the word end",
        WORDS,
        "c<S-Right>Q<Esc>",
    ),
    case(
        "change with Control-Right stops at the WORD end",
        WORDS,
        "c<C-Right>Q<Esc>",
    ),
    case("Visual Shift-Right is w", WORDS, "v<S-Right>d"),
    case("Visual Control-Right is W", WORDS, "v<C-Right>d"),
    case("Visual Control-Shift-Left is b", WORDS, "$v<C-S-Left>d"),
    case(
        "Shift-Home is 0 and sets the column",
        WORDS,
        "$<S-Home><C-n>iQ<Esc>",
    ),
    case(
        "Shift-End with a count is $",
        WORDS,
        "2<S-End><C-n><C-n>iQ<Esc>",
    ),
    case("delete with Shift-End and a count", WORDS, "d2<S-End>"),
    case(
        "Control-Home is the first line and keeps the column",
        WORDS,
        "jjj3<S-Right>l<C-Home>iQ<Esc>",
    ),
    case(
        "Control-Home with a count names a line",
        WORDS,
        "2<C-Home>iQ<Esc>",
    ),
    case("delete with Control-Home is linewise", WORDS, "jjd<C-Home>"),
    case("Control-End is the last character", WORDS, "<C-End>iQ<Esc>"),
    case(
        "Control-End with a count names a line",
        WORDS,
        "2<C-End>iQ<Esc>",
    ),
    case(
        "Control-End sticks to the line ends",
        WORDS,
        "<C-End>kkiQ<Esc>",
    ),
    case("Control-End is a jump", WORDS, "l<C-End>``iQ<Esc>"),
    case("delete with Control-End", WORDS, "ld<C-End>"),
    case(
        "delete with Control-End and a count before",
        WORDS,
        "l2d<C-End>",
    ),
    case("forced delete with Control-End", WORDS, "ldv<C-End>"),
    case(
        "Visual Control-End takes the last line break",
        WORDS,
        "v<C-End>d",
    ),
    case("Visual Control-End with a count", WORDS, "v2<C-End>y`>p"),
    case("Visual Control-Home", WORDS, "jjv<C-Home>d"),
    case("Insert inserts", WORDS, "l<Insert>ab<Esc>"),
    case("Insert with a count", WORDS, "3<Insert>ab<Esc>"),
    case("dot repeats Insert", WORDS, "<Insert>ab<Esc>j."),
];
