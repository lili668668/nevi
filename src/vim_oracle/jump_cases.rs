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
    // `''` before any jump, and after `u`.
    OracleCase {
        name: "d'' after dd before any jump deletes nothing",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "ddd''",
    },
    OracleCase {
        name: "'' fails once the first line is deleted before any jump",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "ddj''x",
    },
    OracleCase {
        name: "'' follows the first line down when a line is put above",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "Onew<Esc>2j''x",
    },
    OracleCase {
        name: "'' stays on line one when the lines below are deleted",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "3jddgg''x",
    },
    OracleCase {
        name: "`` keeps the column the first line was loaded with",
        initial_text: "    a1\nb2\n    c3\nd4\n",
        keys: "d^2j``ix<Esc>",
    },
    OracleCase {
        name: "`` keeps its column when the first line is indented",
        initial_text: "    a1\nb2\n    c3\nd4\n",
        keys: ">>2j``ix<Esc>",
    },
    OracleCase {
        name: "`` keeps its column over a substitute on the first line",
        initial_text: "    a1\nb2\n    c3\nd4\n",
        keys: ":1s/    //<CR>j``ix<Esc>",
    },
    OracleCase {
        name: "'' fails after the first line moved by :m was deleted",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":1m$<CR>''x",
    },
    OracleCase {
        name: "ex range '' is not set after the first line is deleted",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "dd:''d<CR>",
    },
    OracleCase {
        name: "u sets '' to where the cursor was before it",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "2jx2ju2j''x",
    },
    OracleCase {
        name: "Ctrl+r sets '' to where the cursor was before it",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "2jx2ju2j<C-r>2j''x",
    },
    OracleCase {
        name: "u after dd on the first line leaves '' below the line it brings back",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "ddu2j''x",
    },
    OracleCase {
        name: "each step of a counted u sets ''",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "xjx2j2u2j''x",
    },
    OracleCase {
        name: "u that leaves the cursor in place does not set ''",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "2jxu3k''x",
    },
    OracleCase {
        name: "u that fails does not set ''",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "2jG''kuxx",
    },
    OracleCase {
        name: "Ctrl+o goes back to where u was typed",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "2jxGu<C-o>x",
    },
    OracleCase {
        name: "'' after dd, x and u",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "ddxuj''x",
    },
    OracleCase {
        name: "`` leads back to where go was typed",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "jlgo``x",
    },
    OracleCase {
        name: "`` leads back to where an operator took go",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "jygo``P",
    },
    OracleCase {
        name: "Ctrl+o leads back to where go was typed",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "jjgo<C-o>x",
    },
    OracleCase {
        name: "`` after go in Visual mode",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "jvgo<Esc>``x",
    },
    case("g; with a count", "Aa<Esc>jAb<Esc>jAc<Esc>jAd<Esc>3g;x"),
    case(
        "g; with a count past the oldest change stops there",
        "Aa<Esc>jAb<Esc>jAc<Esc>jAd<Esc>99g;x",
    ),
    case(
        "g; fails on the oldest change",
        "Aa<Esc>jAb<Esc>jAc<Esc>jAd<Esc>9g;2g;x",
    ),
    case("g, with a count", "Aa<Esc>jAb<Esc>jAc<Esc>jAd<Esc>9g;2g,x"),
    case(
        "g, with a count past the newest change stops there",
        "Aa<Esc>jAb<Esc>jAc<Esc>jAd<Esc>9g;9g,x",
    ),
    OracleCase {
        name: "a new window takes the previous context with it",
        initial_text: "l1\n  l2\n  l3\n  l4\nl5\nl6\n",
        keys: "3G5G<C-w>s''x",
    },
    OracleCase {
        name: "moving in a new window leaves the previous context of the old one",
        initial_text: "l1\n  l2\n  l3\n  l4\nl5\nl6\n",
        keys: "3G5G<C-w>s2G<C-w>w''x",
    },
    OracleCase {
        name: "each window goes back to its own previous context",
        initial_text: "l1\n  l2\n  l3\n  l4\nl5\nl6\n",
        keys: "3G<C-w>s3G5G<C-w>w6G<C-w>w''x",
    },
    OracleCase {
        name: "the previous context of a window left behind does not follow deleted lines",
        initial_text: "l1\n  l2\n  l3\n  l4\nl5\nl6\n",
        keys: "5G6G<C-w>sgg3Gdj<C-w>w''x",
    },
    OracleCase {
        name: "a previous context below the last line fails",
        initial_text: "l1\n  l2\n  l3\n  l4\nl5\nl6\n",
        keys: "5G6G<C-w>sgg2GdG<C-w>wd''",
    },
    OracleCase {
        name: "the previous context of the active window follows inserted lines",
        initial_text: "l1\n  l2\n  l3\n  l4\nl5\nl6\n",
        keys: "3G5G<C-w>sggOzz<Esc><C-w>w''x",
    },
];
