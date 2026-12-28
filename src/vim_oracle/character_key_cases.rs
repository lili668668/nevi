use super::OracleCase;

const LINES: &str = "ab\ncd\n\n  ef\nlast\n";

const WIDE: &str = "a中b\ne\u{301}x\n\ty\nz\n";

const fn case(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// `<Space>`, `<BS>`, `CTRL-N`, `CTRL-P` and, after an operator, `CTRL-H` and
/// `CTRL-J`, verified against real Neovim. A `<Space>` alone is the leader, so
/// these give it a count or an operator.
pub(super) const CHARACTER_KEY_CASES: &[OracleCase] = &[
    case("Space goes on to the next line", LINES, "2<Space>"),
    case("Space counts an empty line as one place", LINES, "5<Space>"),
    case(
        "Space stops at the end of the buffer",
        LINES,
        "99<Space>iQ<Esc>",
    ),
    case(
        "Space steps over wide and combining characters",
        WIDE,
        "3<Space>iQ<Esc>",
    ),
    case(
        "BS goes back to the last character of the line above",
        LINES,
        "j1<Space><BS><BS>",
    ),
    case("BS with a count over an empty line", LINES, "G4<BS>iQ<Esc>"),
    case("BS at the start of the buffer stays", LINES, "<BS>iQ<Esc>"),
    case("delete to the right takes one character", LINES, "d<Space>"),
    case(
        "delete to the right takes the last character",
        LINES,
        "ld<Space>",
    ),
    case(
        "delete to the right counts the line break",
        LINES,
        "ld2<Space>",
    ),
    case("delete to the right over two lines", LINES, "d3<Space>"),
    case(
        "delete to the right on an empty line takes it",
        LINES,
        "jjd<Space>",
    ),
    case(
        "delete to the right at the end of the buffer",
        LINES,
        "G$d5<Space>",
    ),
    case(
        "change to the right on the last character",
        LINES,
        "lc<Space>Q<Esc>",
    ),
    case("yank to the right across lines", LINES, "y4<Space>P"),
    case("uppercase to the right across lines", LINES, "lgU3<Space>"),
    case(
        "delete back from column one takes the line break",
        LINES,
        "jd<BS>p",
    ),
    case(
        "change back from column one takes the line break",
        LINES,
        "jc<BS>Q<Esc>",
    ),
    case("yank back from column one", LINES, "jy<BS>P"),
    case("uppercase back from column one", LINES, "jgU<BS>"),
    case("delete back over two line breaks", LINES, "jjjd3<BS>"),
    case("delete back to an empty line", LINES, "jjjd<BS>"),
    case(
        "delete back at the start of the buffer",
        LINES,
        "d<BS>iQ<Esc>",
    ),
    case("dot repeats a delete over the line break", LINES, "jd<BS>."),
    case("forced characterwise to the right", LINES, "dv1<Space>"),
    case("forced linewise to the left", LINES, "jdV<BS>"),
    case("forced block to the right", LINES, "d<C-v>1<Space>"),
    case("Visual Space takes the line break", LINES, "lv1<Space>d"),
    case("Visual BS takes the line break", LINES, "jv<BS>d"),
    case("Visual Space with a count", LINES, "v5<Space>d"),
    case(
        "Ctrl-N and Ctrl-P keep the column",
        LINES,
        "l<C-n><C-n><C-n><C-p>iQ<Esc>",
    ),
    case("Ctrl-N with a count and an operator", LINES, "d2<C-n>"),
    case("Ctrl-P with an operator", LINES, "jdd<C-p>"),
    case("Ctrl-P on the first line cancels", LINES, "d<C-p>iQ<Esc>"),
    case("Ctrl-N in Visual mode", LINES, "v<C-n>d"),
    case("Ctrl-H after an operator is BS", LINES, "jd<C-h>"),
    case("Ctrl-J after an operator is j", LINES, "d<C-j>"),
    case("Ctrl-N after a g operator", LINES, "gU<C-n>"),
    case("Space in a macro", LINES, "qaj0<BS>xq@a"),
];
