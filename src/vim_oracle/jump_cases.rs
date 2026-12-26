use super::OracleCase;

const TEXT: &str = "    one two three four\nabcdefghij\n\tindented with tab\nlong line of words here\n\n  two spaces and more\nsecond to last line here\n    last line is long enough\n";

const PROSE: &str =
    "aa (b) one. two.\n  bb foo\ncc {\n  dd foo\n}\n  ee. ff. gg\n\n{\n  hh\n}\n  ii last\n";

const fn case(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: TEXT,
        keys,
    }
}

const fn prose(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: PROSE,
        keys,
    }
}

/// Operators on mark motions, the previous context mark, the jump list and
/// where `'.` and `g;` lead, verified against real Neovim.
pub(super) const JUMP_CASES: &[OracleCase] = &[
    case("delete to a mark stops before it", "jjllllllmaggd`a"),
    case("delete to a mark line takes whole lines", "jjllllllmaggd'a"),
    case("delete backwards to a mark", "jjllllllmaGd`a"),
    case("change to a mark", "jjllllllmaggllllc`aX<Esc>"),
    case("yank to a mark line and put", "jjllllllmaggy'ap"),
    case("shift to a mark line", "jjllllllmagg>'a"),
    case("upper case to a mark", "jjllllllmaggllllgU`a"),
    case("a count before a mark motion", "jjllllllmaggd2`a"),
    case("dot repeats a delete to a mark", "jjllllllmaggd`ajj."),
    case("delete to the start of the last change", "ddd`["),
    case(
        "delete to the end of the last visual area",
        "jjllviw<Esc>ggd`>",
    ),
    case(
        "delete to the line of the last visual area",
        "jjllVj<Esc>ggd'>",
    ),
    case("delete to the previous context without a jump", "jjd''"),
    case("the exact previous context without a jump", "jj``x"),
    case("a mark jump sets the previous context", "3Gmagg`a''x"),
    case("going back twice with the previous context", "jj''''x"),
    case(
        "a jump that does not move keeps the previous context",
        "5Ggggg''x",
    ),
    case("a delete over the line jumped from", "3Gmagg5Gd'a''x"),
    case(
        "the only jump taking its own line leaves no context",
        "jjdggj''x",
    ),
    case(
        "an operator with a jump motion sets the context",
        "3Gmagg5Gy'a''x",
    ),
    case("a yank that stays put keeps the context", "jjyG''x"),
    prose("a sentence motion is a jump", "jj)''x"),
    prose("a backward sentence motion is a jump", "G(''x"),
    prose("a section motion is a jump", "j]]''x"),
    prose("a backward section motion is a jump", "G[[''x"),
    prose("a section end motion is a jump", "j][''x"),
    prose("a backward section end motion is a jump", "G[]''x"),
    prose("a paragraph motion is a jump", "jj}''x"),
    prose("percent is a jump", "jj%''x"),
    prose(
        "a mark jump to the last change sets the context",
        "llxG`.''x",
    ),
    prose("an Ex line number is no jump", "j5G:7<CR>''x"),
    case(
        "older jumps stay after jumping from the middle",
        "3G5G7G<C-o>4G<C-o><C-o>x",
    ),
    case("a jump list entry per line", "5Ggg<C-o><C-o>x"),
    case(
        "CTRL-O drops the entry on the current line",
        "5G7G5G<C-o><C-o>x",
    ),
    case("CTRL-O and CTRL-I", "3G5G7G<C-o><C-o><C-i>x"),
    case("a counted CTRL-O past the list does nothing", "3G5G9<C-o>x"),
    case("a counted J is listed", "3G3Jggg;x"),
    case("J is listed at the joined line", "3GJgg`.x"),
    case("a shift is listed at its first line", "jVj>G`.x"),
    case(
        "a substitute is listed at its first line",
        "j:%s/line/LINE/<CR>gg`.x",
    ),
    case("a new line is listed", "3G0ox<Esc>G$g;x"),
    case("a put of lines is listed at the new line", "jjyypgg`.x"),
    case("a delete over lines is listed after the join", "jlvjdG`.x"),
    case("undo is listed at the restored line", "jddggu`.x"),
    case("typed text is listed where it began", "jjlliXY<Esc>gg`.x"),
];
