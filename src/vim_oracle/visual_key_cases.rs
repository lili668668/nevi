use super::{OracleCase, SCREEN_POSITION_TEXT};

const TEXT: &str = "alpha beta gamma\n  indented line\nshort\nlonger line here now\n";

const fn case(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: TEXT,
        keys,
    }
}

const fn scroll(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: SCREEN_POSITION_TEXT,
        keys,
    }
}

/// Visual `<C-e>`, `<C-y>`, `<Home>`, `<End>`, `<Insert>` and `CTRL-^`,
/// verified against real Neovim.
pub(super) const VISUAL_KEY_CASES: &[OracleCase] = &[
    scroll("CTRL-E scrolls and leaves a far cursor alone", "20Gv<C-e>"),
    scroll("CTRL-E takes a count", "20GV5<C-e>d"),
    scroll("CTRL-E pushes the cursor at the top margin", "v3<C-e>d"),
    scroll("CTRL-E in a block", "<C-v>ll12<C-e>d"),
    scroll("CTRL-Y near the end pushes the cursor", "GV10<C-y>d"),
    scroll("CTRL-Y at the top does nothing", "jv<C-y>d"),
    scroll("CTRL-E then CTRL-Y", "30Gv9<C-e>4<C-y>d"),
    case("Home goes to the first column", "llllv<Home>d"),
    case("End takes the line break", "llllv<End>d"),
    case("End with a count goes down", "llllv3<End>d"),
    case("End keeps to the line ends", "<C-v>jj<End>AZ<Esc>"),
    case("End in a block reaches every line end", "<C-v>jjj<End>d"),
    case("End is remembered going down", "v<End>jd"),
    case("Insert is ignored", "v<Insert>wd"),
    case("Insert stops a macro", "qqv<Insert>ldq@q"),
    case("CTRL-^ is ignored", "lllv<C-^>d"),
    case("CTRL-^ stops a macro", "qqv<C-^>ldq@q"),
];
