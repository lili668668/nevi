use super::OracleCase;

const CODE: &str =
    "    one two three\n\n\tindented with tab\n      deeper line here\n\n    x\nlast\n";

const COMMENTS: &str = "  //one\n  // two\n\n  //   three\n  four // not\n// \n//\n";

const TABS: &str = "\ttab one\n\t\ttab two\n";

const fn case(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// How `gc` lays comments out and where it leaves the cursor and marks,
/// verified against real Neovim.
pub(super) const COMMENT_CASES: &[OracleCase] = &[
    case("comments line up at the smallest indent", CODE, "llllllgcG"),
    case("a tab indent is kept after the marks", CODE, "jjlllllgcj"),
    case("blank lines get the marks alone", CODE, "2gcc"),
    case("a count of lines", CODE, "llllll3gcc"),
    case("a paragraph", CODE, "gcip"),
    case("up to the next empty line", CODE, "gc}"),
    case("linewise Visual downwards", CODE, "llllllVjjgc"),
    case("linewise Visual upwards", CODE, "jjjllllllVkkgc"),
    case("characterwise Visual", CODE, "jjlllllvjgc"),
    case("undo of commenting", CODE, "llllllgcGu"),
    case("redo of commenting", CODE, "llllllgcGu<C-r>"),
    case("dot repeats commenting", CODE, "llllllgcjj."),
    case("commenting and uncommenting", CODE, "llllllgcGgcG"),
    case(
        "the start mark stays where the operator began",
        CODE,
        "jjlllgcj`[x",
    ),
    case(
        "the end mark stays where the motion ended",
        CODE,
        "jjlllgcj`]x",
    ),
    case(
        "the change is listed at the first line",
        CODE,
        "jjlllgcjG`.x",
    ),
    case("a mark inside the lines stays", CODE, "jjjmajllgcG`ax"),
    case(
        "commented lines with text are commented again",
        COMMENTS,
        "gcG",
    ),
    case(
        "comments are taken off with and without a space",
        COMMENTS,
        "llllgc4j",
    ),
    case("an empty comment loses its indent", COMMENTS, "6Ggcc"),
    case("a comment with trailing space", COMMENTS, "5Ggcc"),
    case("a deeper indent stays after the marks", TABS, "gcG"),
    case("tabs come back on uncommenting", TABS, "gcGgcG"),
    case("an empty line is left alone by gcc", "", "gcc"),
    case("lines of blanks among text", "  \n  x\n", "gcG"),
];
