use super::{OracleCase, SCREEN_POSITION_TEXT};

const TEXT: &str = "    one two three four\nabcdefghij\n\tindented with tab\nlong line of words here\n\n  two spaces and more\nsecond to last line here\n    last line is long enough\n";

const EX_TEXT: &str = "one two\nabcdefgh\n\nxy\n\nlong line here\nmore text lines\n";

const fn case(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: TEXT,
        keys,
    }
}

const fn ex(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: EX_TEXT,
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

const BLANK_TEXT: &str = "  ab\nx\n      \ny\n";

const fn blank(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: BLANK_TEXT,
        keys,
    }
}

const BRACED_TEXT: &str = "{\n  one two three four;\nabcdefghij;\n}\n";

const fn braced(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: BRACED_TEXT,
        keys,
    }
}

/// Where the cursor's column goes with 'nostartofline', verified against real
/// Neovim.
pub(super) const KEPT_COLUMN_CASES: &[OracleCase] = &[
    case("G keeps the column", "llllllG"),
    case("gg keeps the column", "Gllllllgg"),
    case("a count and G keeps the column", "llllll4G"),
    case("a count and gg keeps the column", "llllll4gg"),
    case("G remembers the column through a shorter line", "llllll5Gj"),
    case("G after $ goes to the line end", "$4G"),
    case("G keeps the screen column across a tab", "llllll3G"),
    case("Visual G keeps the column", "llllllvGd"),
    case("Visual gg keeps the column", "Gllllllvggd"),
    scroll("G keeps the column while scrolling", "llllllG"),
    scroll("gg keeps the column while scrolling", "Gllllllgg"),
    case("dd keeps the column", "llllllldd"),
    case("dd at the end of the file keeps the column", "Gllllllldd"),
    case("a count and dd keeps the column", "lllllll3dd"),
    case("dj keeps the column", "llllllldj"),
    case("dk at the end of the file keeps the column", "Gllllllldk"),
    case("dG keeps the column", "jjjllllllldG"),
    case("dgg keeps the column", "jjjllllllldgg"),
    case("dap keeps the column", "llllllldap"),
    case("Ex delete keeps the column", "lllllll:d<CR>"),
    case("linewise Visual delete keeps the column", "lllllllVjd"),
    case(
        "yank of lines selected upwards stays in the column",
        "jjlllllVky",
    ),
    case("lower case of lines selected upwards", "jjlllllVku"),
    case("upper case of lines selected upwards", "jjlllllVkU"),
    case("tilde of lines selected upwards", "jjlllllVk~"),
    case("ROT13 of lines selected upwards", "jjlllllVkg?"),
    case("shift of lines selected upwards", "jjlllllVk>"),
    case(
        "J on the last line selected goes to the first column",
        "GlllllVJ",
    ),
    case(
        "gJ on the last line selected goes to the first column",
        "GlllllVgJ",
    ),
    braced("= stays in the column", "jlllll=="),
    braced("= over a motion stays in the column", "jlllll=j"),
    ex("a line number keeps the column", "llll:6<CR>"),
    ex(
        "the column survives a line number on an empty line",
        "llll:3<CR>j",
    ),
    ex(
        "the column survives a move onto an empty line",
        "llll:5m2<CR>jj",
    ),
    ex(
        "the column survives a copy onto an empty line",
        "llll:3t1<CR>k",
    ),
    ex("sorting one line leaves the cursor", "llll:3sort<CR>"),
    ex(
        "a shift that changes nothing keeps the column",
        "llll:3><CR>j",
    ),
    blank(
        "a charwise register put over a line keeps to the blanks",
        "yiwVp",
    ),
    blank(
        "a charwise register put over a second line keeps to the blanks",
        "yiwjVp",
    ),
    blank(
        "putting a line of blanks goes to its last character",
        "jjyyp",
    ),
    blank(
        "putting a line of blanks above goes to its last character",
        "jjyyggPx",
    ),
    blank("putting back a changed line of blanks", "jj0cc<Esc>p"),
];
