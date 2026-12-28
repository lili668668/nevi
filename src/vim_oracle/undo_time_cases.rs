use super::OracleCase;

const TEXT: &str = "one two three\nfour five six\nseven eight\nnine ten eleven\nlast one\n";

const fn case(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: TEXT,
        keys,
    }
}

/// `g-` and `g+` go through the states of the text in the order they were
/// made, across the branches of the undo tree (`:h undo-tree`).
pub(super) const UNDO_TIME_CASES: &[OracleCase] = &[
    case("g- reaches a branch that u has left", "iab<Esc>uocd<Esc>g-"),
    case(
        "g+ comes back from the older branch",
        "iab<Esc>uocd<Esc>g-g+",
    ),
    case("g- takes a count", "iab<Esc>uocd<Esc>2g-"),
    case("a count past the oldest state ends there", "xwxwx99g-"),
    case("a count past the newest state ends there", "xwxwx99g-99g+"),
    case("g- with no history leaves everything", "wg-"),
    case("g+ at the newest state leaves everything", "xwg+"),
    case(
        "u after g- follows the branch g- went to",
        "iab<Esc>uocd<Esc>g-u",
    ),
    case(
        "Ctrl-R after g- and u goes back along that branch",
        "iab<Esc>uocd<Esc>g-u<C-r>",
    ),
    case("a change after g- starts another branch", "xuwxug-Pg-g-g+"),
    case("g- goes through every branch in turn", "xuwxujxug-g-g-"),
    case("g+ goes through every branch in turn", "xuwxujxu9g-g+g+"),
    case("g- keeps curswant for j", "$xg-j"),
    case("u after g- takes curswant from the cursor", "$xg-xuj"),
    case("k on the first line keeps the column g- left", "x~~g-k"),
    case("u after dd comes back to the curswant column", "$xg-ddu"),
    case("yy after g- goes to the curswant column", "$xg-yy"),
    case("u after >> comes back to the curswant column", "$xg->>u"),
    case("g- sets the change marks of the step", "jwdwGg-`[iZ<Esc>"),
    case("g- sets the last change mark", "jwdwGg-`.iZ<Esc>"),
    case("g- puts the marks back", "jjmaggddg-'aiZ<Esc>"),
    case("g- sets the previous context mark", "jwxGg-''iZ<Esc>"),
    case("CTRL-G u makes a state of its own", "iab<C-g>ucd<Esc>g-"),
    case(
        "moving in Insert mode makes a state of its own",
        "iab<Right>cd<Esc>g-",
    ),
    case("an operator that changed nothing is a state", "xwgUiwg-"),
    case("a yank is not a state", "xyyg-"),
    case("g- is not what dot repeats", "xxg-."),
    case("a macro can travel in time", "xwxqqg-q@q"),
    case("a change from a macro is one state", "qqxjxq@qg-"),
    case("a dot repeat is one state", "dwj.g-"),
    case("g- after a linewise put", "yyjpg-"),
    case("g- through a join and a substitute", "J:s/o/0/g<CR>2g-g+"),
    case("g- in Visual mode fails", "xvg-d"),
    case("g- after an operator fails", "xdg-x"),
];
