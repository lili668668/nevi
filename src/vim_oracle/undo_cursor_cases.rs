use super::OracleCase;

const TEXT: &str = "    one two three four\nabcdefghij\n\tindented with tab\nlong line of words here\n\nsecond paragraph\n  two spaces and more\nsecond to last line here\n    last line is long enough\n";

const fn case(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: TEXT,
        keys,
    }
}

/// Where `u` and `CTRL-R` leave the cursor, and their counts, verified against
/// real Neovim.
pub(super) const UNDO_CURSOR_CASES: &[OracleCase] = &[
    case("undo of x", "llllxu"),
    case("redo of x", "llllxu<C-r>"),
    case("undo of X", "llll2Xu"),
    case("undo of dd", "jllllddu"),
    case("redo of dd", "jllllddu<C-r>"),
    case("undo of dk at the end of the file", "Glllldku"),
    case("redo of dk from the line end", "jj$dku<C-r>"),
    case("undo of dG", "jjlllldGu"),
    case("undo of dap", "jlllldapu"),
    case("undo of cc keeps to the indent", "jjllllllccX<Esc>u"),
    case("redo of a counted cc", "jjjllllllll2ccX<Esc>u<C-r>"),
    case("redo of cj", "jjjllllllllcjX<Esc>u<C-r>"),
    case("redo of a change of lines selected", "jlllVjcX<Esc>u<C-r>"),
    case("redo of a change up to the top", "j$cggX<Esc>u<C-r>"),
    case("undo of guu", "jjllllllguuu"),
    case("undo of gUU on the first non-blank", "llllllllgUUu"),
    case("undo of g?? over a count", "lll3g??u"),
    case("redo of g??", "llllg??u<C-r>"),
    case("undo of gcc", "llllllllgccu"),
    case("undo of ==", "llllllll==u"),
    case("undo of >>", "llll>>u"),
    case(
        "redo of a shift of lines selected upwards",
        "jjllllVk>u<C-r>",
    ),
    case("redo of a shift selected from the line end", "jj$Vk>u<C-r>"),
    case("undo of a delete of lines selected upwards", "jjllllVkdu"),
    case("undo of lower case of lines selected upwards", "jjllllVkuu"),
    case("undo of a put over lines selected upwards", "yyjjllllVkpu"),
    case("undo of J over lines selected upwards", "jjllllVkJu"),
    OracleCase {
        name: "undo of adding over lines selected upwards",
        initial_text: "  item 1 of a\n  item 2 of b\n  item 3 of c\n",
        keys: "jjllllVk<C-a>u",
    },
    case("undo of replacing lines selected", "jllllllVkr-u"),
    case("undo of a block change", "lll<C-v>jjcXY<Esc>u"),
    case("redo of a block delete", "lll<C-v>jjdu<C-r>"),
    case("undo of an appended word", "llllaXY<Esc>u"),
    case("undo of a repeated append", "aXY<Esc>j0.u"),
    case("undo of a macro that appends", "qqaXY<Esc>qjj0@qu"),
    case("undo and redo of an insert", "lliXY<Esc>u<C-r>"),
    case("redo after U", "Uu<C-r>"),
    case("undo of an open line", "jjllllOabc<Esc>u"),
    case("undo of a put of lines", "yyjjllllpu"),
    case("redo of a put of characters", "yiwjjllllPu<C-r>"),
    case("undo of an Ex delete", "jjlll:2,3d<CR>u"),
    case("undo of a move down", "jjjjllll:2,3m7<CR>u"),
    case("redo of a move to the end", "jjjjllll:2,3m$<CR>u<C-r>"),
    case("undo of a move to the top", "jjjllllllll:m0<CR>u"),
    case("undo of a copy", "jjjjllll:2,3t6<CR>u"),
    case("undo of a substitute", "jj:%s/line/LINE/g<CR>u"),
    case("undo takes a count", "llxjjllldddjlllrZk3u"),
    case("redo takes a count", "llxjjllldddjlllrZk3u2<C-r>"),
    case("undo with too high a count", "llxjjllldd9u"),
    case("redo with too high a count", "llxjjllldd2u9<C-r>"),
    case("dot after a counted undo repeats the change", "xjxjx2u."),
    case(
        "dot after an undo into a register repeats the change",
        "xjxu\"au.",
    ),
    case(
        "a count too high for u does not stop recording",
        "xxqquuuxq@q",
    ),
    case("a count with nothing to undo stops a macro", "qqu9<C-r>xq"),
    case(
        "undo of a repeated change of lines selected",
        "llllllVjcX<Esc>k4l.u",
    ),
    case(
        "undo of a repeated change of one line selected",
        "llllllVcX<Esc>k4l.u",
    ),
    case(
        "undo of a repeated C over characters selected",
        "llllllvjCX<Esc>k4l.u",
    ),
    case(
        "a repeated upper case of lines selected keeps the column",
        "llllllVjUk4l.",
    ),
    case(
        "a repeated case swap of lines selected keeps the column",
        "llllllVj~k4l.",
    ),
    case(
        "a repeated ROT13 of lines selected keeps the column",
        "llllllVjg?k4l.",
    ),
    case(
        "a repeated gc of lines selected keeps the column",
        "llllllVjgck4l.",
    ),
];
