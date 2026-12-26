//! `"{reg}` naming a register that cannot be written, and reading those that
//! hold what was typed.

use super::OracleCase;

const TEXT: &str = "abc def\nghi\njkl\n";
const INDENTED: &str = "    abc def\n  x\n";

const fn case(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// Verified against real Neovim.
pub(super) const READ_ONLY_REGISTER_CASES: &[OracleCase] = &[
    case(
        "a line delete into a read-only register is refused",
        TEXT,
        "\"%ddx",
    ),
    case(
        "a refused linewise delete still moves to the first line",
        TEXT,
        "jjll\"%dkx",
    ),
    case(
        "a refused charwise delete still moves to its start",
        TEXT,
        "$\"%dbx",
    ),
    case(
        "a refused delete before the cursor moves the cursor",
        TEXT,
        "ll\"/Xx",
    ),
    case("dot after a refused delete does nothing", TEXT, "x\".dw.x"),
    case(
        "a refused change enters Insert mode without deleting",
        TEXT,
        "ll\":cwZ<Esc>",
    ),
    case(
        "a refused line change keeps the indent",
        INDENTED,
        "7l\"%ccZ<Esc>",
    ),
    case(
        "a refused linewise change keeps the column",
        INDENTED,
        "7l\"%cjZ<Esc>",
    ),
    case(
        "a refused yank leaves the registers alone",
        TEXT,
        "yw\"%yyp",
    ),
    case("a refused Y yanks nothing", TEXT, "\"%Yp"),
    case(
        "the expression register cannot be written",
        TEXT,
        "\"=1<CR>ddx",
    ),
    case(
        "an empty expression repeats the one before",
        TEXT,
        "\"=1+1<CR>ddx\"=<CR>p",
    ),
    case("an invalid register name takes only itself", TEXT, "\"!ddx"),
    case(
        "a refused delete ends a playing macro",
        TEXT,
        "qqx\"%ddxq@q",
    ),
    case("a refused yank ends a playing macro", TEXT, "qqx\"%yyxq@q"),
    case(
        "a refused change lets a macro go on",
        TEXT,
        "qqx\"%cwZ<Esc>xq@q",
    ),
    case(
        "a refused Visual delete ends a playing macro",
        TEXT,
        "qqxvl\"%dxq@q",
    ),
    case(
        "the search register holds the last pattern",
        TEXT,
        "/de<CR>0\"/p",
    ),
    case(
        "a counted put of the search register",
        TEXT,
        "/de<CR>02\"/P",
    ),
    case(
        "the search register typed in Insert mode",
        TEXT,
        "/de<CR>0i<C-r>/<Esc>",
    ),
    case("the text o typed has no line break", TEXT, "oXY<Esc>\".p"),
    case(
        "a put of typed lines ends on the last character",
        TEXT,
        "iX<CR>Y<Esc>j\".p",
    ),
];
