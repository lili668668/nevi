use super::OracleCase;

const TEXT: &str = "alpha one\nbeta two\n  gamma three\ndelta four\n  eps five\nzeta six\n  eta seven\ntheta eight\n  iota nine\nkappa ten\nlambda eleven\n";
const PARA: &str =
    "aa. Bb.\nbb (one).\n\ncc two {\ndd three.\n}\nee four.\nff five.\n\ngg six.\nhh seven.\n";
const LONG: &str = "line 1 of the text\nline 2 of the text\n    line 3 of the text\nline 4 of the text\nline 5 of the text\n    line 6 of the text\nline 7 of the text\nline 8 of the text\n    line 9 of the text\nline 10 of the text\nline 11 of the text\n    line 12 of the text\nline 13 of the text\nline 14 of the text\n    line 15 of the text\nline 16 of the text\nline 17 of the text\n    line 18 of the text\nline 19 of the text\nline 20 of the text\n    line 21 of the text\nline 22 of the text\nline 23 of the text\n    line 24 of the text\nline 25 of the text\nline 26 of the text\n    line 27 of the text\nline 28 of the text\nline 29 of the text\n    line 30 of the text\nline 31 of the text\nline 32 of the text\n    line 33 of the text\nline 34 of the text\nline 35 of the text\n    line 36 of the text\nline 37 of the text\nline 38 of the text\n    line 39 of the text\nline 40 of the text\nline 41 of the text\n    line 42 of the text\nline 43 of the text\nline 44 of the text\n    line 45 of the text\nline 46 of the text\nline 47 of the text\n    line 48 of the text\nline 49 of the text\nline 50 of the text\n    line 51 of the text\nline 52 of the text\nline 53 of the text\n    line 54 of the text\nline 55 of the text\nline 56 of the text\n    line 57 of the text\nline 58 of the text\nline 59 of the text\n    line 60 of the text\nline 61 of the text\nline 62 of the text\n    line 63 of the text\nline 64 of the text\nline 65 of the text\n    line 66 of the text\nline 67 of the text\nline 68 of the text\n    line 69 of the text\nline 70 of the text\nline 71 of the text\n    line 72 of the text\nline 73 of the text\nline 74 of the text\n    line 75 of the text\nline 76 of the text\nline 77 of the text\n    line 78 of the text\nline 79 of the text\nline 80 of the text\n";

macro_rules! lset {
    () => {
        "5Gzf5j20Gzf10j40Gzf3jgg"
    };
}

macro_rules! nest {
    () => {
        "4Gzfjzo3Gzf2jzo2Gzf5j9Gzfjgg"
    };
}

macro_rules! one {
    () => {
        "3Gzf3jgg"
    };
}

macro_rules! open {
    () => {
        "4Gzfjzo3Gzf2jzo2Gzf5jzogg"
    };
}

macro_rules! case {
    ($name:literal, $text:expr, $keys:expr) => {
        OracleCase {
            name: $name,
            initial_text: $text,
            keys: $keys,
        }
    };
}

/// Motions over closed folds (`:h fold-behavior`, `:h fold-foldopen`), verified against real Neovim.
pub(super) const FOLD_MOTION_CASES: &[OracleCase] = &[
    case!(
        "j treats a closed fold as one line",
        TEXT,
        concat!(nest!(), "j")
    ),
    case!("j twice passes a closed fold", TEXT, concat!(nest!(), "jj")),
    case!(
        "j from inside a closed fold goes past it",
        TEXT,
        concat!(nest!(), "4Gj")
    ),
    case!("j with a count", TEXT, concat!(nest!(), "3j")),
    case!("j on the last fold fails", TEXT, concat!(nest!(), "9Gjx")),
    case!(
        "j into a fold that ends the count",
        TEXT,
        concat!(nest!(), "8Gj")
    ),
    case!(
        "k lands on the first line of a closed fold",
        TEXT,
        concat!(nest!(), "8Gk")
    ),
    case!("k from inside a closed fold", TEXT, concat!(nest!(), "4Gk")),
    case!(
        "k with a count over two folds",
        TEXT,
        concat!(nest!(), "G4k")
    ),
    case!(
        "j keeps the wanted column over a fold",
        TEXT,
        concat!(nest!(), "gg$jj")
    ),
    case!("plus over a fold", TEXT, concat!(nest!(), "j+")),
    case!("minus into a fold", TEXT, concat!(nest!(), "8G-")),
    case!(
        "underscore with a count over a fold",
        TEXT,
        concat!(nest!(), "3_")
    ),
    case!("enter over a fold", TEXT, concat!(nest!(), "j<CR>")),
    case!(
        "G into a closed fold stays on its line",
        TEXT,
        concat!(nest!(), "4G")
    ),
    case!(
        "G then k leaves the fold from its start",
        TEXT,
        concat!(nest!(), "6Gk")
    ),
    case!("gg over folds", TEXT, concat!(nest!(), "Ggg")),
    case!(
        "dollar with a count counts a fold once",
        TEXT,
        concat!(nest!(), "3$")
    ),
    case!("g underscore with a count", TEXT, concat!(nest!(), "3g_")),
    case!("zj goes to the next fold", TEXT, concat!(nest!(), "ggzj")),
    case!(
        "zj counts a closed fold once",
        TEXT,
        concat!(nest!(), "gg2zj")
    ),
    case!(
        "zj past the last fold fails",
        TEXT,
        concat!(nest!(), "gg3zjx")
    ),
    case!(
        "zj from inside a closed fold",
        TEXT,
        concat!(nest!(), "4Gzj")
    ),
    case!(
        "zk goes to the end of the previous fold",
        TEXT,
        concat!(nest!(), "Gzk")
    ),
    case!("zk twice", TEXT, concat!(nest!(), "G2zk")),
    case!(
        "zk before the first fold fails",
        TEXT,
        concat!(nest!(), "ggzkx")
    ),
    case!(
        "bracket z stops at a closed fold",
        TEXT,
        concat!(nest!(), "3G[zx")
    ),
    case!(
        "a jump by zj is remembered",
        TEXT,
        concat!(nest!(), "ggzj<C-o>")
    ),
    case!(
        "w from a closed fold goes past it",
        TEXT,
        concat!(nest!(), "3Gw")
    ),
    case!(
        "w into a closed fold opens it",
        TEXT,
        concat!(nest!(), "gg2w")
    ),
    case!(
        "b into a closed fold lands on its last word",
        TEXT,
        concat!(nest!(), "8Gb")
    ),
    case!(
        "b from the start of a closed fold",
        TEXT,
        concat!(nest!(), "2Gb")
    ),
    case!(
        "e from a closed fold goes past it",
        TEXT,
        concat!(nest!(), "2Ge")
    ),
    case!(
        "ge into a closed fold leaves it closed",
        TEXT,
        concat!(nest!(), "8Gge")
    ),
    case!(
        "e from the line above enters and opens",
        TEXT,
        concat!(nest!(), "gg$e")
    ),
    case!("W from a closed fold", TEXT, concat!(nest!(), "4GW")),
    case!("a counted w through a fold", TEXT, concat!(nest!(), "4w")),
    case!("a counted w over two folds", TEXT, concat!(nest!(), "7w")),
    case!(
        "percent does not move on a fold without brackets",
        TEXT,
        concat!(nest!(), "3G%")
    ),
    case!("l opens a closed fold", TEXT, concat!(nest!(), "2Gl")),
    case!(
        "h in the first column leaves it closed",
        TEXT,
        concat!(nest!(), "2Ghx")
    ),
    case!("zero opens a closed fold", TEXT, concat!(nest!(), "2G0")),
    case!("dollar opens a closed fold", TEXT, concat!(nest!(), "2G$")),
    case!("caret opens a closed fold", TEXT, concat!(nest!(), "3G^")),
    case!("bar leaves it closed", TEXT, concat!(nest!(), "2G3|")),
    case!("a successful f opens", TEXT, concat!(nest!(), "2Gfe")),
    case!(
        "a failing f leaves it closed",
        TEXT,
        concat!(nest!(), "2Gfz")
    ),
    case!("tilde leaves it closed", TEXT, concat!(nest!(), "2G~")),
    case!("r leaves it closed", TEXT, concat!(nest!(), "2GrZ")),
    case!(
        "a search opens the fold it lands in",
        TEXT,
        concat!(nest!(), "/eps<CR>")
    ),
    case!(
        "a search for text in the same fold opens it",
        TEXT,
        concat!(nest!(), "2G/two<CR>")
    ),
    case!("n opens a fold", TEXT, concat!(nest!(), "/eps<CR>zMggn")),
    case!(
        "a search from inside a closed fold starts after it",
        TEXT,
        concat!(nest!(), "2G/a<CR>")
    ),
    case!(
        "a backward search from inside a closed fold starts before it",
        TEXT,
        concat!(nest!(), "4G?a<CR>")
    ),
    case!("star from a closed fold", TEXT, concat!(nest!(), "2G*")),
    case!(
        "a failed search leaves folds closed",
        TEXT,
        concat!(nest!(), "2G/nothing<CR>")
    ),
    case!(
        "a mark jump opens the fold",
        TEXT,
        concat!(nest!(), "4GzOmazMgg'a")
    ),
    case!(
        "an exact mark jump opens the fold",
        TEXT,
        concat!(nest!(), "4GzOllmazMgg`a")
    ),
    case!(
        "ctrl-o opens the fold it returns to",
        TEXT,
        concat!(nest!(), "4GzOGzMGgg<C-o>")
    ),
    case!(
        "G does not open the fold it lands in",
        TEXT,
        concat!(nest!(), "5G")
    ),
    case!(
        "an operator motion does not open folds",
        TEXT,
        concat!(nest!(), "ggy/eps<CR>")
    ),
    case!(
        "a macro does not open folds",
        TEXT,
        concat!(nest!(), "qal<Esc>q2G@a")
    ),
    case!(
        "the previous position jump",
        TEXT,
        concat!(nest!(), "4GzOzMgg''")
    ),
    case!(
        "u opens the fold the change was in",
        TEXT,
        concat!(nest!(), "4Gx4GzMggu")
    ),
    case!(
        "redo opens the fold",
        TEXT,
        concat!(nest!(), "4Gxu4GzMgg<C-r>")
    ),
    case!(
        "g semicolon opens the fold of the change",
        TEXT,
        concat!(nest!(), "4GrZzMgggjg;")
    ),
    case!("H counts rows", TEXT, concat!(nest!(), "G2GH")),
    case!("L counts rows", TEXT, concat!(nest!(), "ggL")),
    case!("M counts rows", TEXT, concat!(nest!(), "ggM")),
    case!("H with a count", TEXT, concat!(nest!(), "gg3H")),
    case!("L with a count", TEXT, concat!(nest!(), "gg2L")),
    case!("j from above a fold", TEXT, concat!(one!(), "j")),
    case!("k from below a fold", TEXT, concat!(one!(), "7Gk")),
    case!(
        "a section motion passes a fold",
        TEXT,
        concat!(one!(), "j}")
    ),
];

/// `zj`, `zk`, `[z` and `]z`, alone and after an operator.
pub(super) const FOLD_STEP_CASES: &[OracleCase] = &[
    case!(
        "zj finds the start of a nested open fold",
        TEXT,
        concat!(open!(), "ggzj")
    ),
    case!("zj twice in open folds", TEXT, concat!(open!(), "gg2zj")),
    case!(
        "zj three times in open folds",
        TEXT,
        concat!(open!(), "gg3zj")
    ),
    case!("zj four times", TEXT, concat!(open!(), "gg4zj")),
    case!("zk into a nested open fold", TEXT, concat!(open!(), "Gzk")),
    case!(
        "zk through nested open folds",
        TEXT,
        concat!(open!(), "G3zk")
    ),
    case!(
        "bracket z goes to the start of the fold",
        TEXT,
        concat!(open!(), "4G[z")
    ),
    case!(
        "bracket z again goes out one level",
        TEXT,
        concat!(open!(), "4G[z[z")
    ),
    case!("bracket z with a count", TEXT, concat!(open!(), "5G3[z")),
    case!(
        "bracket z with a count past the outermost",
        TEXT,
        concat!(open!(), "5G9[z")
    ),
    case!(
        "closing bracket z goes to the end",
        TEXT,
        concat!(open!(), "4G]z")
    ),
    case!(
        "closing bracket z again goes out one level",
        TEXT,
        concat!(open!(), "4G]z]z")
    ),
    case!(
        "closing bracket z with a count",
        TEXT,
        concat!(open!(), "4G2]z")
    ),
    case!(
        "bracket z outside folds fails",
        TEXT,
        concat!(open!(), "gg[zx")
    ),
    case!(
        "closing bracket z outside folds fails",
        TEXT,
        concat!(open!(), "G]zx")
    ),
    case!(
        "bracket z in a closed child uses the parent",
        TEXT,
        concat!(open!(), "4Gzc[z")
    ),
    case!(
        "closing bracket z in a closed child",
        TEXT,
        concat!(open!(), "4Gzc]z")
    ),
    case!("zj over a closed child", TEXT, concat!(open!(), "3Gzczkzj")),
    case!("zj with folding off", TEXT, concat!(open!(), "znggzj")),
    case!(
        "bracket z with folding off",
        TEXT,
        concat!(open!(), "zn4G[z")
    ),
    case!("visual closing bracket z", TEXT, concat!(open!(), "4Gv]zd")),
    case!("visual bracket z", TEXT, concat!(open!(), "4GV[zd")),
    case!(
        "d zj deletes through the next fold start",
        TEXT,
        concat!(nest!(), "ggdzj")
    ),
    case!("d with a counted zj", TEXT, concat!(nest!(), "ggd2zj")),
    case!(
        "d zk deletes from the end of the previous fold",
        TEXT,
        concat!(nest!(), "Gdzk")
    ),
    case!("y zj is linewise", TEXT, concat!(nest!(), "ggyzjGp")),
    case!("d zj with no next fold", TEXT, concat!(nest!(), "10Gdzjx")),
    case!("d bracket z", TEXT, concat!(open!(), "4Gd[z")),
    case!("d closing bracket z", TEXT, concat!(open!(), "4Gd]z")),
    case!("y closing bracket z", TEXT, concat!(open!(), "4Gy]zGp")),
];

/// Paragraph, sentence and bracket motions beside folds.
pub(super) const FOLD_PARAGRAPH_CASES: &[OracleCase] = &[
    case!(
        "brace goes into a closed fold and opens it",
        PARA,
        "2Gzf6jgg}"
    ),
    case!(
        "brace from inside a closed fold skips it",
        PARA,
        "2Gzf6j4G}"
    ),
    case!(
        "a brace count skips from a fold it reached",
        PARA,
        "2Gzf6jgg2}"
    ),
    case!("a brace count past the end fails", PARA, "2Gzf6jgg3}x"),
    case!(
        "backward brace from inside a closed fold",
        PARA,
        "2Gzf6j4G{"
    ),
    case!("backward brace into a fold", PARA, "2Gzf6jG2{"),
    case!("a sentence motion goes into a fold", PARA, "2Gzf6jgg2)"),
    case!("a backward sentence motion", PARA, "2Gzf6jG("),
    case!("a sentence motion from inside a fold", PARA, "2Gzf6j4G)"),
    case!("section forward over a fold", PARA, "2Gzf6jgg]]"),
    case!("section back over a fold", PARA, "2Gzf6jG[["),
    case!(
        "percent into a closed fold opens it",
        PARA,
        "2Gzf6j4GzozO$%"
    ),
    case!("percent from a closed fold", PARA, "4Gzf2jgg/{<CR>zM%"),
    case!("unmatched brace jumps open folds", PARA, "4Gzf2jgg4Gzo[{"),
    case!("delete to a brace inside a closed fold", PARA, "2Gzf6jggd}"),
    case!("yank to a brace inside a fold", PARA, "2Gzf6jggy}P"),
    case!("delete from inside a fold to a brace", PARA, "2Gzf6j3Gd}"),
    case!("delete back to a brace takes no fold", PARA, "2Gzf6jGd{"),
];

/// Scrolling and screen motions count a closed fold as one row.
pub(super) const FOLD_SCROLL_CASES: &[OracleCase] = &[
    case!("j scrolls in rows", LONG, concat!(lset!(), "30j")),
    case!("a long run of j", LONG, concat!(lset!(), "gg50j")),
    case!("k scrolls in rows", LONG, concat!(lset!(), "G40k")),
    case!("G centers across folds", LONG, concat!(lset!(), "50G")),
    case!("G into a fold", LONG, concat!(lset!(), "25G")),
    case!("G to the end", LONG, concat!(lset!(), "G")),
    case!("G then gg", LONG, concat!(lset!(), "Ggg")),
    case!("H after scrolling", LONG, concat!(lset!(), "50GH")),
    case!("M after scrolling", LONG, concat!(lset!(), "50GM")),
    case!("L after scrolling", LONG, concat!(lset!(), "50GL")),
    case!("L at the top", LONG, concat!(lset!(), "ggL")),
    case!("M at the top", LONG, concat!(lset!(), "ggM")),
    case!("zz over folds", LONG, concat!(lset!(), "50Gzz")),
    case!("zt over folds", LONG, concat!(lset!(), "50Gzt")),
    case!("zb over folds", LONG, concat!(lset!(), "50Gzb")),
    case!("zz inside a fold", LONG, concat!(lset!(), "25Gzz")),
    case!("zt inside a fold", LONG, concat!(lset!(), "25Gzt")),
    case!("z enter", LONG, concat!(lset!(), "50Gz<CR>")),
    case!("z dot", LONG, concat!(lset!(), "45Gz.")),
    case!("z minus", LONG, concat!(lset!(), "45Gz-")),
    case!("ctrl-d over folds", LONG, concat!(lset!(), "30Gzz<C-d>")),
    case!("ctrl-d twice", LONG, concat!(lset!(), "30Gzz<C-d><C-d>")),
    case!("ctrl-d with a count", LONG, concat!(lset!(), "30Gzz3<C-d>")),
    case!("ctrl-d into a fold", LONG, concat!(lset!(), "15Gzz<C-d>")),
    case!("ctrl-u over folds", LONG, concat!(lset!(), "60G<C-u>")),
    case!(
        "ctrl-u from the middle",
        LONG,
        concat!(lset!(), "50Gzz<C-u><C-u>")
    ),
    case!("ctrl-f over folds", LONG, concat!(lset!(), "<C-f>")),
    case!("ctrl-f twice", LONG, concat!(lset!(), "<C-f><C-f>")),
    case!(
        "ctrl-f to the end",
        LONG,
        concat!(lset!(), "<C-f><C-f><C-f><C-f><C-f>")
    ),
    case!("ctrl-b over folds", LONG, concat!(lset!(), "G<C-b>")),
    case!("ctrl-b twice", LONG, concat!(lset!(), "G<C-b><C-b>")),
    case!("ctrl-e over folds", LONG, concat!(lset!(), "10<C-e>")),
    case!("ctrl-e far", LONG, concat!(lset!(), "40<C-e>")),
    case!("ctrl-y over folds", LONG, concat!(lset!(), "G10<C-y>")),
    case!(
        "closing a fold above the view",
        LONG,
        concat!(lset!(), "60Gzzgg5Gzo15Gzc")
    ),
    case!("zM far down", LONG, concat!(lset!(), "60GzRzM")),
    case!(
        "search down into a fold",
        LONG,
        concat!(lset!(), "/line 45 <CR>")
    ),
];
