use super::OracleCase;

const TEXT: &str = "alpha one\nbeta two\n  gamma three\ndelta four\n  eps five\nzeta six\n  eta seven\ntheta eight\n  iota nine\nkappa ten\nlambda eleven\n";

const BRACED_TEXT: &str = "alpha one {\nbeta two;\n  gamma three;\ndelta four;\n  eps five;\nzeta six;\n  eta seven;\ntheta eight;\n  iota nine;\nkappa ten;\n}\n";

macro_rules! nest {
    () => {
        "4Gzfjzo3Gzf2jzo2Gzf5j9Gzfjgg"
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

/// Operators take a closed fold as a whole (`:h fold-behavior`), verified against real Neovim.
pub(super) const FOLD_OPERATOR_CASES: &[OracleCase] = &[
    case!(
        "dd on a closed fold deletes all of it",
        TEXT,
        concat!(nest!(), "2Gdd")
    ),
    case!(
        "dd from inside a closed fold",
        TEXT,
        concat!(nest!(), "4Gdd")
    ),
    case!(
        "2dd counts the fold as one line",
        TEXT,
        concat!(nest!(), "2Gggj2dd")
    ),
    case!(
        "a count of dd over two folds",
        TEXT,
        concat!(nest!(), "gg3dd")
    ),
    case!("d2d over a fold", TEXT, concat!(nest!(), "gg2d2d")),
    case!("dd above a closed fold", TEXT, concat!(nest!(), "dd")),
    case!("dd below a closed fold", TEXT, concat!(nest!(), "8Gdd")),
    case!("dj into a closed fold", TEXT, concat!(nest!(), "dj")),
    case!(
        "dk from below a closed fold",
        TEXT,
        concat!(nest!(), "8Gdk")
    ),
    case!("dj on a closed fold", TEXT, concat!(nest!(), "2Gdj")),
    case!("dj on the last fold fails", TEXT, concat!(nest!(), "9Gdjx")),
    case!(
        "yy on a closed fold then put",
        TEXT,
        concat!(nest!(), "2GyyGp")
    ),
    case!("yy counts folds", TEXT, concat!(nest!(), "gg3yyGp")),
    case!("cc on a closed fold", TEXT, concat!(nest!(), "2GccX<Esc>")),
    case!(
        "S on a closed fold keeps the first indent",
        TEXT,
        concat!(nest!(), "3GSX<Esc>")
    ),
    case!(
        "indent a closed fold opens it",
        TEXT,
        concat!(nest!(), "2G>>")
    ),
    case!(
        "dedent over a closed fold",
        TEXT,
        concat!(nest!(), "2G<lt><lt>")
    ),
    case!("indent down into a fold", TEXT, concat!(nest!(), ">j")),
    case!("indent up into a fold", TEXT, concat!(nest!(), "8G>k")),
    case!(
        "indent to the end opens at the cursor",
        TEXT,
        concat!(nest!(), "gg>G")
    ),
    case!(
        "auto indent keeps the fold closed",
        BRACED_TEXT,
        concat!(nest!(), "2G==")
    ),
    case!("gUU takes the whole fold", TEXT, concat!(nest!(), "2GgUU")),
    case!(
        "guw on a closed fold takes it all",
        TEXT,
        concat!(nest!(), "2Gguw")
    ),
    case!(
        "g tilde tilde over a count with folds",
        TEXT,
        concat!(nest!(), "gg3g~~")
    ),
    case!(
        "gcc comments nothing outside the fold",
        TEXT,
        concat!(nest!(), "9GgccGzk")
    ),
    case!(
        "gqq formats the whole fold",
        TEXT,
        concat!(nest!(), "2Ggqq")
    ),
    case!(
        "J joins two lines of a closed fold",
        TEXT,
        concat!(nest!(), "2GJ")
    ),
    case!("J above a closed fold", TEXT, concat!(nest!(), "J")),
    case!(
        "tilde acts on the cursor line only",
        TEXT,
        concat!(nest!(), "2G~")
    ),
    case!(
        "r acts on the cursor line only",
        TEXT,
        concat!(nest!(), "4GrZ")
    ),
    case!(
        "ctrl-a acts on the cursor line only",
        TEXT,
        concat!(nest!(), "2G<C-a>")
    ),
    case!(
        "x on a closed fold deletes it",
        TEXT,
        concat!(nest!(), "2Gx")
    ),
    case!(
        "a count of x on a closed fold",
        TEXT,
        concat!(nest!(), "2G3x")
    ),
    case!(
        "X in a fold takes a character",
        TEXT,
        concat!(nest!(), "2G3|X")
    ),
    case!("D on a closed fold", TEXT, concat!(nest!(), "2GD")),
    case!("C on a closed fold", TEXT, concat!(nest!(), "2GCX<Esc>")),
    case!("Y on a closed fold", TEXT, concat!(nest!(), "2GYGp")),
    case!(
        "dollar delete on a closed fold",
        TEXT,
        concat!(nest!(), "2Gd$")
    ),
    case!("dw on a closed fold", TEXT, concat!(nest!(), "2Gdw")),
    case!(
        "de on a closed fold goes past it",
        TEXT,
        concat!(nest!(), "2Gde")
    ),
    case!("dl on a closed fold", TEXT, concat!(nest!(), "2Gdl")),
    case!(
        "db from a closed fold does not take it",
        TEXT,
        concat!(nest!(), "2Gdb")
    ),
    case!(
        "d0 from a closed fold does nothing",
        TEXT,
        concat!(nest!(), "2Gd0")
    ),
    case!(
        "db in a closed fold takes the word only",
        TEXT,
        concat!(nest!(), "2G3|db")
    ),
    case!("yb from a closed fold", TEXT, concat!(nest!(), "2GybGp")),
    case!("d to a character forward", TEXT, concat!(nest!(), "2Gdfa")),
    case!(
        "d with a failing f does nothing",
        TEXT,
        concat!(nest!(), "2GdfZ")
    ),
    case!(
        "d percent without brackets does nothing",
        TEXT,
        concat!(nest!(), "2Gd%x")
    ),
    case!("d search into a fold", TEXT, concat!(nest!(), "d/eps<CR>")),
    case!(
        "d search from a closed fold",
        TEXT,
        concat!(nest!(), "2Gd/iota<CR>")
    ),
    case!(
        "d backward search stops at the match",
        TEXT,
        concat!(nest!(), "8Gd?eps<CR>")
    ),
    case!("d G from a closed fold", TEXT, concat!(nest!(), "2GdG")),
    case!("d gg from a closed fold", TEXT, concat!(nest!(), "9Gdgg")),
    case!("dL to the bottom", TEXT, concat!(nest!(), "2GdL")),
    case!(
        "d to a mark inside a fold",
        TEXT,
        concat!(nest!(), "4GzOmazMggd'a")
    ),
    case!(
        "dw from above runs into the fold",
        TEXT,
        concat!(nest!(), "gg$dw")
    ),
    case!(
        "y dollar yanks the fold without its break",
        TEXT,
        concat!(nest!(), "2Gy$Gp")
    ),
    case!(
        "yl on a closed fold yanks all of it",
        TEXT,
        concat!(nest!(), "2GylGp")
    ),
    case!("cw on a closed fold", TEXT, concat!(nest!(), "2GcwX<Esc>")),
    case!(
        "cw from inside a closed fold",
        TEXT,
        concat!(nest!(), "4GcwX<Esc>")
    ),
    case!(
        "ciw on a closed fold",
        TEXT,
        concat!(nest!(), "2GciwX<Esc>")
    ),
    case!("yiw on a closed fold", TEXT, concat!(nest!(), "2GyiwGp")),
    case!("daw on a closed fold", TEXT, concat!(nest!(), "2Gdaw")),
    case!("dip with folds", TEXT, concat!(nest!(), "2Gdip")),
    case!(
        "a filter takes the fold",
        TEXT,
        concat!(nest!(), "2G!!sort<CR>")
    ),
];

/// Putting, opening lines and starting Insert mode beside closed folds.
pub(super) const FOLD_PUT_CASES: &[OracleCase] = &[
    case!(
        "p puts after the whole fold",
        TEXT,
        concat!(nest!(), "ggyy2Gp")
    ),
    case!(
        "P puts before the whole fold",
        TEXT,
        concat!(nest!(), "ggyy4GP")
    ),
    case!("gp after a fold", TEXT, concat!(nest!(), "ggyy2Ggp")),
    case!(
        "a charwise put stays on the line",
        TEXT,
        concat!(nest!(), "ggyl2Gp")
    ),
    case!(
        "dd then p puts after the next fold",
        TEXT,
        concat!(nest!(), "ggddp")
    ),
    case!(
        "o opens a line after the fold",
        TEXT,
        concat!(nest!(), "2GoX<Esc>")
    ),
    case!(
        "O opens a line above the fold",
        TEXT,
        concat!(nest!(), "4GOX<Esc>")
    ),
    case!("o on the last fold", TEXT, concat!(nest!(), "9GoX<Esc>")),
    case!("I opens the fold", TEXT, concat!(nest!(), "2GIX<Esc>")),
    case!("A opens the fold", TEXT, concat!(nest!(), "4GAX<Esc>")),
    case!("i opens the fold", TEXT, concat!(nest!(), "2GiX<Esc>")),
    case!("a opens the fold", TEXT, concat!(nest!(), "2GaX<Esc>")),
    case!("R opens the fold", TEXT, concat!(nest!(), "2GRXY<Esc>")),
    case!(
        "gi opens the fold",
        TEXT,
        concat!(nest!(), "4GzOAX<Esc>zMgggiY<Esc>")
    ),
    case!(
        "A with nothing typed leaves it open",
        TEXT,
        concat!(nest!(), "2GA<Esc>")
    ),
    case!(
        "a count of o after a fold",
        TEXT,
        concat!(nest!(), "2G2oX<Esc>")
    ),
];

/// Visual mode beside closed folds.
pub(super) const FOLD_SELECTION_CASES: &[OracleCase] = &[
    case!(
        "V on a closed fold selects all of it",
        TEXT,
        concat!(nest!(), "2GVd")
    ),
    case!(
        "v on a closed fold selects all of it",
        TEXT,
        concat!(nest!(), "4Gvd")
    ),
    case!(
        "v on a closed fold then a motion",
        TEXT,
        concat!(nest!(), "2Gvjd")
    ),
    case!(
        "V down onto a closed fold takes its first line",
        TEXT,
        concat!(nest!(), "Vjd")
    ),
    case!("v down onto a closed fold", TEXT, concat!(nest!(), "vjd")),
    case!("V up into a fold", TEXT, concat!(nest!(), "8GVkd")),
    case!("v then l opens the fold", TEXT, concat!(nest!(), "2Gvld")),
    case!("visual yank of a fold", TEXT, concat!(nest!(), "2GVyGp")),
    case!(
        "visual change of a fold",
        TEXT,
        concat!(nest!(), "2GVcX<Esc>")
    ),
    case!("visual indent of a fold", TEXT, concat!(nest!(), "2GV>")),
    case!("visual case of a fold", TEXT, concat!(nest!(), "2GVU")),
    case!("visual join of a fold", TEXT, concat!(nest!(), "2GVJ")),
    case!(
        "block delete over a fold",
        TEXT,
        concat!(nest!(), "2G<C-v>d")
    ),
    case!(
        "block insert over a fold",
        TEXT,
        concat!(nest!(), "2G<C-v>IX<Esc>")
    ),
    case!("visual put over a fold", TEXT, concat!(nest!(), "ggyy2GVp")),
    case!(
        "escape from a selected fold",
        TEXT,
        concat!(nest!(), "2Gv<Esc>")
    ),
    case!(
        "gv after selecting down to a fold",
        TEXT,
        concat!(nest!(), "Vj<Esc>Ggvd")
    ),
    case!(
        "o swaps the ends of a selected fold",
        TEXT,
        concat!(nest!(), "2Gvod")
    ),
    case!(
        "visual j over a closed fold",
        TEXT,
        concat!(nest!(), "vjjd")
    ),
];

/// Insert mode, `.`, macros and undo with closed folds.
pub(super) const FOLD_INSERT_CASES: &[OracleCase] = &[
    case!(
        "down in insert mode lands on the first line of a fold",
        TEXT,
        concat!(nest!(), "A<Down><Esc>")
    ),
    case!(
        "a second down goes past the fold",
        TEXT,
        concat!(nest!(), "A<Down><Down><Esc>")
    ),
    case!(
        "up in insert mode lands on the last line of a fold",
        TEXT,
        concat!(nest!(), "8GI<Up><Esc>")
    ),
    case!(
        "typing after moving into a fold opens it",
        TEXT,
        concat!(nest!(), "A<Down>X<Esc>")
    ),
    case!(
        "enter after moving into a fold opens it",
        TEXT,
        concat!(nest!(), "A<Down><CR><Esc>")
    ),
    case!(
        "tab after moving into a fold opens it",
        TEXT,
        concat!(nest!(), "i<Down><Tab><Esc>")
    ),
    case!(
        "backspace within a line of a fold opens it",
        TEXT,
        concat!(nest!(), "A<Down><BS><Esc>")
    ),
    case!(
        "delete within a fold opens it",
        TEXT,
        concat!(nest!(), "i<Down><Del><Esc>")
    ),
    case!(
        "ctrl-w in a fold opens it",
        TEXT,
        concat!(nest!(), "A<Down><C-w><Esc>")
    ),
    case!(
        "ctrl-u after moving into a fold",
        TEXT,
        concat!(nest!(), "A<Down><C-u><Esc>")
    ),
    case!(
        "ctrl-t in a fold opens it",
        TEXT,
        concat!(nest!(), "i<Down><C-t><Esc>")
    ),
    case!(
        "a register put in a fold opens it",
        TEXT,
        concat!(nest!(), "ggyyA<Down><C-r>0<Esc>")
    ),
    case!(
        "leaving insert without typing keeps the fold closed",
        TEXT,
        concat!(nest!(), "A<Down><Esc>")
    ),
    case!(
        "an arrow along a fold line opens it",
        TEXT,
        concat!(nest!(), "A<Down><Left><Esc>")
    ),
    case!(
        "an arrow that cannot move still opens the fold",
        TEXT,
        concat!(nest!(), "i<Down><Left><Esc>")
    ),
    case!(
        "home in the first column opens the fold",
        TEXT,
        concat!(nest!(), "i<Down><Home><Esc>")
    ),
    case!(
        "control home opens the fold it leaves",
        TEXT,
        concat!(nest!(), "i<Down><lt>C-Home><Esc>")
    ),
    case!(
        "a line break above a fold moves it",
        TEXT,
        concat!(nest!(), "A<CR>X<Esc>")
    ),
    case!(
        "ctrl-o zc then typing opens it again",
        TEXT,
        concat!(nest!(), "i<C-o>2jX<Esc>")
    ),
    case!(
        "ctrl-o motion then typing",
        TEXT,
        concat!(nest!(), "2Gi<C-o>zcX<Esc>")
    ),
    case!(
        "ctrl-o dd on a fold",
        TEXT,
        concat!(nest!(), "i<C-o>j<C-o>ddX<Esc>")
    ),
    case!(
        "dot repeats an insert on a closed fold",
        TEXT,
        concat!(nest!(), "2GA;<Esc>zM4G.")
    ),
    case!(
        "dot repeats a change of a fold",
        TEXT,
        concat!(nest!(), "2GccX<Esc>9G.")
    ),
    case!(
        "dot repeats dd over folds",
        TEXT,
        concat!(nest!(), "ggddj.")
    ),
    case!(
        "a macro deletes folds",
        TEXT,
        concat!(nest!(), "qaddlq2G@a")
    ),
    case!(
        "undo brings a deleted fold back open or closed",
        TEXT,
        concat!(nest!(), "2Gddu")
    ),
    case!(
        "undo then redo of a deleted fold",
        TEXT,
        concat!(nest!(), "2Gddu<C-r>")
    ),
];
