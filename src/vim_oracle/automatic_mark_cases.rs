use super::OracleCase;

const PROSE: &str = "one two. three four.  five\nsix seven.\n\n  para two one. more\nend of two. x\n\n\nthird para\n";

const NAMED: &str =
    "alpha one\n  beta two\ngamma three\n    delta four\nepsilon five\n  zeta six\n";

const fn case(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// `'{` `'}` `'(` `')` and `]'` `` ]` `` `['` `` [` ``, verified against real Neovim.
pub(super) const AUTOMATIC_MARK_CASES: &[OracleCase] = &[
    case("jump to the paragraph end mark", PROSE, "l'}iQ<Esc>"),
    case(
        "jump to the exact paragraph start mark",
        PROSE,
        "3j2l`{iQ<Esc>",
    ),
    case("jump to the sentence end mark", PROSE, "l')iQ<Esc>"),
    case(
        "jump to the exact sentence start mark",
        PROSE,
        "j2l`(iQ<Esc>",
    ),
    case("a paragraph mark is a jump", PROSE, "llll`}``iQ<Esc>"),
    case("delete linewise to the paragraph end mark", PROSE, "d'}"),
    case("delete to the exact paragraph end mark", PROSE, "d`}"),
    case("delete to the exact sentence end mark", PROSE, "d`)"),
    case("delete back to the sentence start mark", PROSE, "jlld`("),
    case(
        "change linewise to the paragraph end mark",
        PROSE,
        "c'}Q<Esc>",
    ),
    case("yank to the exact sentence end mark", PROSE, "y`)P"),
    case("uppercase to the sentence end mark", PROSE, "lgU')"),
    case("forced delete to a paragraph mark", PROSE, "dv'}"),
    case("Visual to the paragraph end mark", PROSE, "v'}d"),
    case("a paragraph mark in a one line buffer", "abc\n", "d`}"),
    case("no sentence before the start cancels", PROSE, "d'(iQ<Esc>"),
    case("next lowercase mark line", NAMED, "jjlmagg]'iQ<Esc>"),
    case("next lowercase mark exactly", NAMED, "jjlmagg]`iQ<Esc>"),
    case("previous lowercase mark line", NAMED, "jllmaG['iQ<Esc>"),
    case("previous lowercase mark exactly", NAMED, "jllmaG[`iQ<Esc>"),
    case(
        "a count of marks stops at the last one",
        NAMED,
        "jma2jmbgg9]`iQ<Esc>",
    ),
    case("the second mark back", NAMED, "jma2jmbG2[`iQ<Esc>"),
    case(
        "the exact form finds a later mark on the line",
        NAMED,
        "4lma0]`iQ<Esc>",
    ),
    case(
        "the line form skips the cursor line",
        NAMED,
        "4lma0]'iQ<Esc>",
    ),
    case(
        "with no mark the line form goes to the first non blank",
        NAMED,
        "j$]'iQ<Esc>",
    ),
    case("delete to the next mark line", NAMED, "jjmaggd]'"),
    case("delete to the exact next mark", NAMED, "jjllmaggd]`"),
    case("delete back to the exact previous mark", NAMED, "llmajjd[`"),
    case("with no mark a delete takes the line", NAMED, "jd]'"),
    case("a mark motion is a jump", NAMED, "jjmagg]``iQ<Esc>"),
    case(
        "a mark motion sets the wanted column",
        NAMED,
        "jj5lmagg]`jiQ<Esc>",
    ),
    case("Visual to the next mark", NAMED, "jjllmaggv]`d"),
];
