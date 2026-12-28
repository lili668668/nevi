use super::OracleCase;

const BLOCKS: &str = "x\n// a\n  // bb\n// ccc\ncode\nmore\n// solo\nend\n";

const fn case(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// The `gc` text object, verified against real Neovim.
pub(super) const COMMENT_OBJECT_CASES: &[OracleCase] = &[
    case("delete a comment block", BLOCKS, "j5ldgc"),
    case("delete a comment block from its last line", BLOCKS, "3jdgc"),
    case(
        "change a comment block keeps the indent",
        BLOCKS,
        "jjcgcQ<Esc>",
    ),
    case("yank a comment block", BLOCKS, "j5lygcjjjjP"),
    case(
        "yank leaves the cursor on the first line",
        BLOCKS,
        "3jllygciQ<Esc>",
    ),
    case("gcgc uncomments a block", BLOCKS, "jgcgc"),
    case("a count before gcgc is ignored", BLOCKS, "j2gcgc"),
    case("dot repeats gcgc on another block", BLOCKS, "jgcgc3j."),
    case("undo of gcgc", BLOCKS, "jgcgcu"),
    case("dot repeats dgc", BLOCKS, "jdgc3j."),
    case("a single comment line", BLOCKS, "6Gdgc"),
    case("off a comment nothing is deleted", BLOCKS, "dgc"),
    case(
        "off a comment change starts Insert mode",
        BLOCKS,
        "4jcgcQ<Esc>",
    ),
    case("indent a comment block", BLOCKS, "j3l>gc"),
    case("uppercase a comment block", BLOCKS, "jgUgc"),
    case("format a comment block", BLOCKS, "jgqgc"),
    case(
        "forced characterwise takes the block as lines",
        BLOCKS,
        "jdvgc",
    ),
    case("forced linewise takes the block as lines", BLOCKS, "jdVgc"),
    case(
        "forced block takes the cursor column",
        BLOCKS,
        "jj5ld<C-v>gc",
    ),
    case(
        "the previous context is the first line of the block",
        BLOCKS,
        "jjlygc''iQ<Esc>",
    ),
    case(
        "the exact previous context after yanking a block",
        BLOCKS,
        "jjlygc``iQ<Esc>",
    ),
    case(
        "Control-O after yanking a block",
        BLOCKS,
        "7Gggjjlygc<C-o>iQ<Esc>",
    ),
    case("the end mark after gcgc", BLOCKS, "jgcgc`]iQ<Esc>"),
    case("in Visual mode gc stays the operator", BLOCKS, "jvgc"),
    case(
        "a fold over the first line is taken from its start",
        BLOCKS,
        "zfjjdgc",
    ),
    case(
        "a fold over the last line does not widen the block",
        BLOCKS,
        "3jzfjkkdgc",
    ),
    case("a blank line ends a block", "// a\n\n// b\nc\n", "dgc"),
];
