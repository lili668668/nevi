use super::OracleCase;

const TEXT: &str = "alpha one\nbeta two\n  gamma three\ndelta four\n  eps five\nzeta six\n  eta seven\ntheta eight\n  iota nine\nkappa ten\nlambda eleven\n";

macro_rules! nest {
    () => {
        "4Gzfjzo3Gzf2jzo2Gzf5j9Gzfjgg"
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

/// `zf` and `zF` (`:h fold-create`), verified against real Neovim.
pub(super) const FOLD_CREATE_CASES: &[OracleCase] = &[
    case!("zf with j folds two lines and closes them", TEXT, "3Gzfj"),
    case!("zf with a count before the motion", TEXT, "3Gzf3j"),
    case!("zf with a count before the z", TEXT, "3G2zfj"),
    case!(
        "zf backwards leaves the cursor on the first line",
        TEXT,
        "5Gzfk"
    ),
    case!(
        "zf keeps the column of the start of the range",
        TEXT,
        "gg3lzf2j"
    ),
    case!("zf with a failing motion folds nothing", TEXT, "ggzfk"),
    case!("zf with an empty motion folds one line", TEXT, "3Gzf0zd"),
    case!("zf with G folds to the end", TEXT, "8GzfG"),
    case!("zf with gg folds to the start", TEXT, "4Gzfgg"),
    case!(
        "zF folds the current line and shows it open",
        TEXT,
        "3GzFzd"
    ),
    case!("a count makes zF that many lines", TEXT, "3G3zF"),
    case!(
        "zF past the end takes the rest of the buffer",
        TEXT,
        "9G99zF"
    ),
    case!("zf with a mark motion", TEXT, "5Gma3Gzf'a"),
    case!("zf with a search motion", TEXT, "2Gzf/eta<CR>"),
    case!("zf takes a text object", TEXT, "3Gzfip"),
    case!("a register before zf is accepted", TEXT, "3G\"azfj"),
    case!("visual zf folds the selected lines", TEXT, "3GvjjzfGzk"),
    case!("linewise visual zf", TEXT, "3GVjzf"),
    case!("blockwise visual zf", TEXT, "3G<C-v>jjzf"),
    case!("dot does not repeat zf", TEXT, "xzfj."),
    case!("a macro replays zf", TEXT, "3Gqazfjq7G@a"),
    case!("u does not undo a fold", TEXT, "3Gzfju"),
    case!(
        "zf around folds takes them in",
        TEXT,
        concat!(open!(), "1Gzf7jzM")
    ),
    case!(
        "zf inside an open fold nests",
        TEXT,
        concat!(open!(), "6GzfjzM")
    ),
    case!(
        "zf cutting a fold grows over it",
        TEXT,
        concat!(open!(), "6Gzf2jzo")
    ),
    case!(
        "zf from inside one fold into the next",
        TEXT,
        concat!(open!(), "6Gzf4jzM")
    ),
    case!(
        "a closed fold counts as one line for zf",
        TEXT,
        concat!(nest!(), "1Gzf2jzM")
    ),
    case!(
        "zf starting on a closed fold",
        TEXT,
        concat!(nest!(), "2Gzfj")
    ),
    case!(
        "a new fold is closed when foldlevel would leave it open",
        TEXT,
        concat!(nest!(), "zR6Gzfj")
    ),
    case!(
        "zM closes a fold made after zR",
        TEXT,
        concat!(nest!(), "zR6GzfjzM")
    ),
];

/// Opening, closing and deleting folds (`:h fold-commands`).
pub(super) const FOLD_OPEN_CASES: &[OracleCase] = &[
    case!("zo opens one level", TEXT, concat!(nest!(), "2Gzo")),
    case!(
        "zo twice opens two levels",
        TEXT,
        concat!(nest!(), "4Gzozo")
    ),
    case!(
        "a count makes zo open more levels",
        TEXT,
        concat!(nest!(), "4G3zo")
    ),
    case!(
        "zo with a count past the depth",
        TEXT,
        concat!(nest!(), "4G9zo")
    ),
    case!(
        "zO opens everything under the cursor",
        TEXT,
        concat!(nest!(), "4GzO")
    ),
    case!(
        "zO leaves other folds closed",
        TEXT,
        concat!(nest!(), "2GzOgg")
    ),
    case!("zo where there is no fold", TEXT, concat!(nest!(), "1Gzo")),
    case!("zO where there is no fold", TEXT, concat!(nest!(), "1GzOx")),
    case!("zc where there is no fold", TEXT, concat!(nest!(), "1Gzcx")),
    case!(
        "zc closes the deepest open fold",
        TEXT,
        concat!(nest!(), "4GzOzc")
    ),
    case!(
        "zc again closes the one around it",
        TEXT,
        concat!(nest!(), "4GzOzczc")
    ),
    case!(
        "a count makes zc close more levels",
        TEXT,
        concat!(nest!(), "4GzO2zc")
    ),
    case!(
        "zc with a count past the depth",
        TEXT,
        concat!(nest!(), "4GzO9zc")
    ),
    case!(
        "zC closes all folds under the cursor",
        TEXT,
        concat!(nest!(), "4GzOzC4Gzo")
    ),
    case!("za opens a closed fold", TEXT, concat!(nest!(), "2Gza")),
    case!("za closes an open fold", TEXT, concat!(nest!(), "4GzOza")),
    case!(
        "a count makes za open more levels",
        TEXT,
        concat!(nest!(), "4G3za")
    ),
    case!(
        "a count makes za close more levels",
        TEXT,
        concat!(nest!(), "4GzO2za")
    ),
    case!("zA opens recursively", TEXT, concat!(nest!(), "4GzA")),
    case!(
        "zA closes recursively",
        TEXT,
        concat!(nest!(), "4GzOzA4Gzo")
    ),
    case!(
        "zv opens just enough for the cursor line",
        TEXT,
        concat!(nest!(), "6Gzv")
    ),
    case!("zv in the deepest fold", TEXT, concat!(nest!(), "5Gzv")),
    case!("zR opens every fold", TEXT, concat!(nest!(), "zR")),
    case!("zM closes every fold", TEXT, concat!(nest!(), "zRzM2Gzo")),
    case!(
        "zr opens one level of all folds",
        TEXT,
        concat!(nest!(), "zr")
    ),
    case!("zr twice", TEXT, concat!(nest!(), "zrzr")),
    case!(
        "a count makes zr open more levels",
        TEXT,
        concat!(nest!(), "2zr")
    ),
    case!(
        "zr stops at the deepest level",
        TEXT,
        concat!(nest!(), "9zrzm")
    ),
    case!(
        "zm closes one level of all folds",
        TEXT,
        concat!(nest!(), "zRzm")
    ),
    case!(
        "a count makes zm close more levels",
        TEXT,
        concat!(nest!(), "zR2zm")
    ),
    case!(
        "zm at level zero closes what was opened by hand",
        TEXT,
        concat!(nest!(), "4GzOzm")
    ),
    case!(
        "zM closes what was opened by hand",
        TEXT,
        concat!(nest!(), "4GzOzM")
    ),
    case!("zR after opening by hand", TEXT, concat!(nest!(), "4GzozR")),
    case!(
        "zx applies foldlevel again and shows the cursor line",
        TEXT,
        concat!(nest!(), "4GzO5Gzx")
    ),
    case!(
        "zX applies foldlevel again",
        TEXT,
        concat!(nest!(), "4GzOzX")
    ),
    case!(
        "zx after zr keeps the level",
        TEXT,
        concat!(nest!(), "zr4GzOgg9Gzx")
    ),
    case!("zn opens all folds", TEXT, concat!(nest!(), "zn")),
    case!("zN brings them back", TEXT, concat!(nest!(), "2GzoznzN")),
    case!("zi twice brings them back", TEXT, concat!(nest!(), "zizi")),
    case!("zi once shows everything", TEXT, concat!(nest!(), "zi6G")),
    case!(
        "zc turns folding on again",
        TEXT,
        concat!(nest!(), "zn4Gzc")
    ),
    case!(
        "za turns folding on again",
        TEXT,
        concat!(nest!(), "zn4Gza")
    ),
    case!(
        "zo does not turn folding on again",
        TEXT,
        concat!(nest!(), "zn4Gzo")
    ),
    case!("zM turns folding on again", TEXT, concat!(nest!(), "znzM")),
    case!("zm turns folding on again", TEXT, concat!(nest!(), "znzm")),
    case!(
        "zr does not turn folding on again",
        TEXT,
        concat!(nest!(), "znzr")
    ),
    case!(
        "zf turns folding on again",
        TEXT,
        concat!(nest!(), "zn9Gkzfk")
    ),
    case!(
        "zd deletes the closed fold under the cursor",
        TEXT,
        concat!(nest!(), "2Gzd")
    ),
    case!(
        "zd moves the folds inside one level up",
        TEXT,
        concat!(nest!(), "2GzdzM")
    ),
    case!(
        "zd deletes the deepest open fold",
        TEXT,
        concat!(nest!(), "4GzOzdzM")
    ),
    case!(
        "zD deletes the nest under the cursor",
        TEXT,
        concat!(nest!(), "2GzD")
    ),
    case!("zD in an open nest", TEXT, concat!(nest!(), "4GzOzDzM")),
    case!("zd where there is no fold", TEXT, concat!(nest!(), "1Gzdx")),
    case!("zD where there is no fold", TEXT, concat!(nest!(), "1GzDx")),
    case!("zE deletes every fold", TEXT, concat!(nest!(), "zE")),
    case!(
        "zE with the cursor outside a fold",
        TEXT,
        concat!(nest!(), "1GzEzM")
    ),
    case!(
        "a count before zd is ignored",
        TEXT,
        concat!(nest!(), "2G3zd")
    ),
    case!("zE without folds does nothing", TEXT, "zEx"),
    case!("zM without folds", TEXT, "zM3Gzfj"),
    case!("zR without folds then a new fold", TEXT, "zR3Gzfj"),
    case!("zn before the first fold then zf", TEXT, "zn3Gzfj"),
    case!("zj with no folds fails", TEXT, "zjx"),
    case!("zd with no folds fails", TEXT, "zdx"),
];

/// The fold keys on a selection.
pub(super) const FOLD_VISUAL_CASES: &[OracleCase] = &[
    case!(
        "visual zo opens one level of the selected folds",
        TEXT,
        concat!(nest!(), "Vjjjjjjjjzo")
    ),
    case!(
        "visual zO opens every level of the selected folds",
        TEXT,
        concat!(nest!(), "VjjjzO")
    ),
    case!(
        "visual zc closes one level",
        TEXT,
        concat!(nest!(), "zRVjjjjjjjjzc")
    ),
    case!(
        "visual zC closes every level",
        TEXT,
        concat!(nest!(), "zR2GVjjzC2Gzo")
    ),
    case!(
        "visual zd deletes one level of the selected folds",
        TEXT,
        concat!(nest!(), "Vjjjjjjjjzd")
    ),
    case!(
        "visual zd in an open nest",
        TEXT,
        concat!(nest!(), "zR3GVzdzM")
    ),
    case!(
        "visual zD deletes the selected nests",
        TEXT,
        concat!(nest!(), "VjzD")
    ),
    case!("visual zo without a fold", TEXT, concat!(nest!(), "Vzox")),
    case!("characterwise visual zo", TEXT, concat!(nest!(), "jvzo")),
    case!(
        "visual zo leaves the cursor at the start of the selection",
        TEXT,
        concat!(nest!(), "2G3lvjzo")
    ),
    case!(
        "visual za acts on the cursor line",
        TEXT,
        concat!(nest!(), "jVza")
    ),
    case!(
        "visual zA acts on the cursor line",
        TEXT,
        concat!(nest!(), "jVzA")
    ),
    case!(
        "visual zR keeps the selection",
        TEXT,
        concat!(nest!(), "VjzRjd")
    ),
    case!(
        "visual zM keeps the selection",
        TEXT,
        concat!(nest!(), "zRVjzMd")
    ),
];
