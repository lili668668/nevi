use super::OracleCase;

const TEXT: &str =
    "a 5 b 7\nx 10\nnothing\n  -3 and -4\n0099 0x1f 0b11 007\n\t漢字 12 end\nfoo-9\n";

const fn case(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: TEXT,
        keys,
    }
}

const fn line(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// Visual `<C-a>`, `<C-x>`, `g<C-a>` and `g<C-x>`, and the Normal mode rules at
/// the ends of the number range, verified against real Neovim.
pub(super) const NUMBER_CASES: &[OracleCase] = &[
    case("each selected line's first number goes up", "VG<C-a>"),
    case("a count is added to every line", "VG5<C-a>"),
    case("Visual CTRL-X subtracts", "VG<C-x>"),
    case(
        "g CTRL-A counts up over the lines that had a number",
        "VGg<C-a>",
    ),
    case("g CTRL-A grows by the count", "VG3g<C-a>"),
    case("g CTRL-X counts down", "VGg<C-x>"),
    case("a charwise selection starts at its column", "llvjj<C-a>"),
    case("a block takes the numbers inside it", "lll<C-v>jjll<C-a>"),
    case("a block to the line ends", "<C-v>G$<C-a>"),
    case("the cursor returns to the start of the area", "jjV<C-a>x"),
    case("undo takes the whole change back", "VG<C-a>u"),
    case("redo makes it again", "jVj<C-a>u<C-r>"),
    case("dot repeats on an area of the same size", "Vj<C-a>jj."),
    case("dot repeats g CTRL-A", "Vg<C-a>jj."),
    case("dot ignores its count", "V<C-a>2."),
    case("dot repeats after nothing changed", "jjV<C-a>gg."),
    case("the change start mark", "VG<C-a>`["),
    case("the change end mark", "lVj<C-a>`]"),
    case(
        "a selection with no number does not stop a macro",
        "qqjjV<C-a>jjq@q",
    ),
    case("the area sets the size for 1v", "V<C-a>j1vd"),
    case("a number cut by the selection end", "jjjj0vll<C-a>"),
    case("leading zeros keep the selected width", "jjjj0vl<C-a>"),
    case("a hex prefix without digits is not hex", "jjjjfxhvl<C-a>"),
    case("digits after the x are decimal", "jjjjfxlv$<C-a>"),
    case("digits after the b are decimal", "jjjjfblv$<C-a>"),
    case("a minus outside the selection is no sign", "jjjlllv$<C-a>"),
    case("a minus inside the selection is a sign", "jjjlv$<C-a>"),
    case("a huge count is capped", "V99999999999999999999<C-a>"),
    line(
        "a huge count in Normal mode is capped",
        "5\n",
        "99999999999999999999<C-a>",
    ),
    line(
        "adding past 64 bits changes the sign",
        "18446744073709551615\n",
        "<C-a>",
    ),
    line(
        "adding well past 64 bits",
        "18446744073709551614\n",
        "5<C-a>",
    ),
    line(
        "subtracting past 64 bits changes the sign",
        "-18446744073709551615\n",
        "<C-x>",
    ),
    line(
        "a number too large is clamped and left there",
        "99999999999999999999\n",
        "<C-a>",
    ),
    line(
        "a negative number too large",
        "-99999999999999999999\n",
        "5<C-x>",
    ),
    line(
        "a hex number too large keeps its width",
        "0x1ffffffffffffffff\n",
        "<C-a>",
    ),
    line("zero has no sign", "-1\n", "<C-a>"),
    case("Normal CTRL-A marks the start of the number", "<C-a>0`[rX"),
    case("Normal CTRL-A marks the end of the number", "<C-a>0`]rX"),
    case("redo returns to where CTRL-A was typed", "wl<C-a>u<C-r>"),
    case("redo from another line", "j<C-a>ugg<C-r>"),
    line(
        "a Visual selection past 64 bits",
        "18446744073709551615\n",
        "V<C-a>",
    ),
];
