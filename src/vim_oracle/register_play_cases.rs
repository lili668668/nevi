//! Recording into any register, and `@` typing what a register holds.

use super::OracleCase;

const TEXT: &str = "abcdefg hij\nb\nc\n";
const PLAY: &str = "x\nabcdefgh\n";

const fn case(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// Verified against real Neovim.
pub(super) const REGISTER_PLAY_CASES: &[OracleCase] = &[
    case("a recording is the text of its register", TEXT, "qqlxq\"qp"),
    case(
        "recording leaves the unnamed register alone",
        TEXT,
        "qqlxq\"\"p",
    ),
    case("a numbered register takes a recording", TEXT, "q1lxq\"1p"),
    case("a later delete shifts a recorded macro", TEXT, "q1lxqjdd@2"),
    case(
        "q with a quote records into register zero",
        TEXT,
        "q\"xq\"0p",
    ),
    case("q with zero is overwritten by a yank", TEXT, "q0lxqyy\"0p"),
    case(
        "Q after q with a quote plays the unnamed register",
        TEXT,
        "q\"xqQ<Esc>",
    ),
    case(
        "an uppercase register appends to yanked text",
        TEXT,
        "\"ayiwqAxq\"ap",
    ),
    case("text yanked into a register is played", PLAY, "\"ay$j@a"),
    case(
        "a yanked line ends in NL which moves like j",
        PLAY,
        "\"ayyj@ax",
    ),
    case(
        "a yanked line in Insert mode ends with a new line",
        TEXT,
        "o<Esc>ggiiZ<Esc>0\"ayyj@a<Esc>",
    ),
    case(
        "a count plays yanked text that many times",
        PLAY,
        "\"ay$j3@a",
    ),
    case("at at repeats yanked text", PLAY, "\"ay$j@a@@"),
    case(
        "an uppercase name plays the same register",
        PLAY,
        "\"ay$j@Ax",
    ),
    case("the unnamed register is played", PLAY, "yiwj@\"<Esc>"),
    case("register zero is played", PLAY, "yiwj@0"),
    case("the small delete register is played", TEXT, "xx\"-p@-<Esc>"),
    case("a numbered delete register is played", PLAY, "dd@1"),
    case("the last inserted text is played", TEXT, "ix<Esc>@."),
    case("an expression is typed and played", TEXT, "@=\"x\"<CR>"),
    case(
        "an empty expression plays the one before",
        TEXT,
        "@=\"x\"<CR>@=<CR>",
    ),
    case("a counted expression", TEXT, "3@=\"x\"<CR>"),
    case("at at repeats an expression", TEXT, "@=\"x\"<CR>@@"),
    case(
        "an expression typed while recording is recorded",
        TEXT,
        "qq@=\"x\"<CR>q@q",
    ),
    case(
        "an expression in Insert mode is recorded",
        TEXT,
        "qqi<C-r>=1+2<CR><Esc>q@q",
    ),
    case(
        "CTRL-C after at ends the macro it is in",
        TEXT,
        "qqx@<C-c>xq0@q",
    ),
    case("the file name register cannot be played", TEXT, "qqx@%xq@q"),
    case("the clipboard is played", PLAY, "\"+yyj@+"),
    case("q after an operator cancels it", TEXT, "jdqdgo"),
    case("q after a g operator cancels it", TEXT, "gUqax<Esc>"),
    case("a count before the last q is dropped", TEXT, "qax3qjp"),
    case(
        "a count before the last q does not reach the next command",
        TEXT,
        "qqx3qfg",
    ),
    case("a register before the last q is dropped", TEXT, "qax3q\"ap"),
    case(
        "Ctrl-N and a word key are recorded",
        TEXT,
        "qa<C-Right><C-n>xq0gg@a",
    ),
];
