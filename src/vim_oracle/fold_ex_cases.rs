use super::OracleCase;

const TEXT: &str = "alpha one\nbeta two\n  gamma three\ndelta four\n  eps five\nzeta six\n  eta seven\ntheta eight\n  iota nine\nkappa ten\nlambda eleven\n";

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

macro_rules! case {
    ($name:literal, $text:expr, $keys:expr) => {
        OracleCase {
            name: $name,
            initial_text: $text,
            keys: $keys,
        }
    };
}

/// `:fold`, `:foldopen` and `:foldclose` (`:h :fold`), verified against real Neovim.
pub(super) const FOLD_COMMAND_CASES: &[OracleCase] = &[
    case!(
        "fold on a range makes a closed fold",
        TEXT,
        ":2,4fold<CR>jj"
    ),
    case!(
        "fold without a range makes a one line fold",
        TEXT,
        "3G:fold<CR>zjj"
    ),
    case!("fold in the shortest abbreviation", TEXT, ":2,4fo<CR>j"),
    case!(
        "fold leaves the cursor where it was",
        TEXT,
        "6G:2,4fold<CR>"
    ),
    case!(
        "fold with the cursor inside the range",
        TEXT,
        "3G:2,4fold<CR>"
    ),
    case!("fold leaves foldenable off", TEXT, "zn:2,4fold<CR>"),
    case!(
        "fold while disabled is kept for later",
        TEXT,
        "zn:2,4fold<CR>zN"
    ),
    case!("fold on a selection", TEXT, "2GV2j:fold<CR>"),
    case!("fold on the whole file", TEXT, ":%fold<CR>j"),
    case!("fold on the last line", TEXT, ":$fold<CR>Gzd"),
    case!(
        "fold inside an open fold nests",
        TEXT,
        ":2,6fold<CR>zo:3,4fold<CR>zM2Gzojzo"
    ),
    case!(
        "fold around a closed fold takes it whole",
        TEXT,
        ":3,4fold<CR>:2,3fold<CR>zo"
    ),
    case!(
        "fold on a closed fold line nests the same lines",
        TEXT,
        ":2,4fold<CR>3G:fold<CR>zo"
    ),
    case!(
        "fold twice on one range",
        TEXT,
        ":2,4fold<CR>:2,4fold<CR>zozj"
    ),
    case!("fold with a bar after it", TEXT, ":2,4fold|5,6fold<CR>j"),
    case!("fold with a backwards range fails", TEXT, ":4,2fold<CR>"),
    case!(
        "fold with a range past the end fails",
        TEXT,
        ":4,99fold<CR>"
    ),
    case!(
        "foldopen opens one level",
        TEXT,
        ":2,7fold<CR>:3,5fold<CR>2G:foldopen<CR>"
    ),
    case!(
        "foldopen twice opens the nested fold",
        TEXT,
        ":3,5fold<CR>:2,7fold<CR>2G:foldo<CR>:foldo<CR>"
    ),
    case!(
        "foldopen with a bang opens all levels",
        TEXT,
        ":3,5fold<CR>:2,7fold<CR>2G:foldopen!<CR>"
    ),
    case!(
        "foldclose closes one level",
        TEXT,
        ":2,7fold<CR>zR:3,5fold<CR>zR4G:foldclose<CR>"
    ),
    case!(
        "foldclose twice closes outward",
        TEXT,
        ":2,7fold<CR>zR:3,5fold<CR>zR4G:foldc<CR>:foldc<CR>"
    ),
    case!(
        "foldclose with a bang closes all levels",
        TEXT,
        ":2,7fold<CR>zR:3,5fold<CR>zR4G:foldc!<CR>zo"
    ),
    case!(
        "foldopen over a range",
        TEXT,
        ":2,3fold<CR>:5,6fold<CR>:8,9fold<CR>:2,6foldopen<CR>"
    ),
    case!(
        "foldclose over the whole file",
        TEXT,
        ":2,3fold<CR>:5,6fold<CR>zR:%foldclose<CR>"
    ),
    case!(
        "foldopen one level of each fold in a range",
        TEXT,
        ":3,4fold<CR>:2,5fold<CR>:8,9fold<CR>:7,10fold<CR>:%foldopen<CR>"
    ),
    case!(
        "foldclose does not turn folding on",
        TEXT,
        ":2,3fold<CR>zn:2foldclose<CR>"
    ),
    case!(
        "foldclose while disabled counts when enabled again",
        TEXT,
        ":2,3fold<CR>zRzn:2foldclose<CR>zN"
    ),
    case!(
        "foldopen keeps the cursor line",
        TEXT,
        ":2,4fold<CR>3G:foldopen<CR>"
    ),
    case!(
        "foldopen where there is no fold fails",
        TEXT,
        concat!(one!(), "8G:foldopen<CR>x")
    ),
    case!(
        "foldclose where there is no fold fails",
        TEXT,
        concat!(one!(), "8G:foldclose<CR>x")
    ),
];

/// Ex ranges take closed folds whole, verified against real Neovim.
pub(super) const FOLD_RANGE_CASES: &[OracleCase] = &[
    case!(
        "delete on a closed fold takes all of it",
        TEXT,
        concat!(one!(), "3G:d<CR>")
    ),
    case!(
        "delete addressed inside a closed fold",
        TEXT,
        concat!(one!(), ":5d<CR>")
    ),
    case!(
        "delete over two addresses in folds",
        TEXT,
        concat!(one!(), ":5,8d<CR>")
    ),
    case!(
        "delete count starts from the end of the fold",
        TEXT,
        concat!(one!(), ":5d 2<CR>")
    ),
    case!(
        "yank of a fold line yanks the fold",
        TEXT,
        concat!(one!(), ":4y<CR>Gp")
    ),
    case!(
        "substitute on a fold line covers the fold",
        TEXT,
        concat!(one!(), ":5s/ /_/<CR>")
    ),
    case!(
        "substitute without a range in a closed fold",
        TEXT,
        concat!(one!(), "4G:s/ /_/<CR>")
    ),
    case!(
        "repeated substitute covers the fold",
        TEXT,
        concat!(one!(), ":1s/ /_/<CR>:5&<CR>")
    ),
    case!(
        "move takes the closed fold with it",
        TEXT,
        concat!(one!(), ":5m0<CR>")
    ),
    case!(
        "move to the end with the fold",
        TEXT,
        concat!(one!(), ":2m$<CR>")
    ),
    case!(
        "the destination of a move is not extended",
        TEXT,
        concat!(one!(), ":1m4<CR>")
    ),
    case!(
        "copy takes the whole fold",
        TEXT,
        concat!(one!(), ":5t$<CR>")
    ),
    case!(
        "join of a fold line joins the fold",
        TEXT,
        concat!(one!(), ":5j<CR>")
    ),
    case!(
        "join with a count after a fold",
        TEXT,
        concat!(one!(), ":5j 2<CR>")
    ),
    case!("shift of a closed fold", TEXT, concat!(one!(), "4G:><CR>")),
    case!(
        "sort of a fold line sorts the fold",
        TEXT,
        concat!(one!(), ":5sort<CR>")
    ),
    case!(
        "a filter on a fold line filters the fold",
        TEXT,
        concat!(one!(), ":5!sort -r<CR>")
    ),
    case!(
        "read on a fold line puts below the fold",
        TEXT,
        concat!(one!(), ":5r!echo hi<CR>")
    ),
    case!(
        "global with a one line range covers the fold",
        TEXT,
        concat!(one!(), ":5g/ /d<CR>")
    ),
    case!(
        "the commands a global runs take single lines",
        TEXT,
        concat!(one!(), ":g/five/d<CR>")
    ),
    case!(
        "a global substitute on a fold line stays on it",
        TEXT,
        concat!(one!(), ":g/five/s/ /_/<CR>")
    ),
    case!(
        "normal with one address runs on that line",
        TEXT,
        concat!(one!(), ":5normal A!<CR>")
    ),
    case!(
        "normal with two addresses runs on the fold",
        TEXT,
        concat!(one!(), ":5,5normal A!<CR>")
    ),
    case!(
        "a normal command still sees the fold",
        TEXT,
        concat!(one!(), ":5normal dd<CR>")
    ),
    case!(
        "an offset in the first address is plain",
        TEXT,
        concat!(one!(), ":5+1d<CR>")
    ),
    case!(
        "a bare offset in the first address is plain",
        TEXT,
        concat!(one!(), "3G:+2d<CR>")
    ),
    case!(
        "a dot offset is plain",
        TEXT,
        concat!(one!(), "3G:.+1d<CR>")
    ),
    case!(
        "an offset after a comma counts from the fold end",
        TEXT,
        concat!(one!(), "3G:,+2d<CR>")
    ),
    case!(
        "a number with an offset after a comma",
        TEXT,
        concat!(one!(), ":2,3+1d<CR>")
    ),
    case!(
        "an offset after a semicolon counts from the fold end",
        TEXT,
        concat!(one!(), ":4;+1d<CR>")
    ),
    case!(
        "a minus offset after a semicolon",
        TEXT,
        concat!(one!(), ":4;-1d<CR>")
    ),
    case!(
        "a semicolon and a number",
        TEXT,
        concat!(one!(), ":4;9d<CR>")
    ),
    case!(
        "a semicolon and a search skips the fold",
        TEXT,
        concat!(one!(), ":4;/ /d<CR>")
    ),
    case!(
        "a search address into a fold",
        TEXT,
        concat!(one!(), ":/five/d<CR>")
    ),
    case!(
        "two search addresses",
        TEXT,
        concat!(one!(), ":/two/,/five/d<CR>")
    ),
    case!(
        "a search address with an offset",
        TEXT,
        concat!(one!(), ":/five/+1d<CR>")
    ),
    case!(
        "a goto with two addresses is not extended",
        TEXT,
        concat!(one!(), ":1,4<CR>")
    ),
    case!(
        "a goto into a closed fold leaves it closed",
        TEXT,
        concat!(one!(), ":5<CR>")
    ),
    case!(
        "a goto by offset from a fold",
        TEXT,
        concat!(one!(), "3G:+1<CR>")
    ),
    case!(
        "a range from a fold line to the end",
        TEXT,
        concat!(one!(), ":6,$d<CR>")
    ),
    case!(
        "line zero to a fold line",
        TEXT,
        concat!(one!(), ":0,4d<CR>")
    ),
    case!(
        "a backwards range is checked before the folds",
        TEXT,
        concat!(one!(), ":5,4d<CR>")
    ),
    case!(
        "delete with a register",
        TEXT,
        concat!(one!(), "3G:d a<CR>G\"ap")
    ),
    case!(
        "a filter operator on a fold line names that line",
        TEXT,
        concat!(one!(), "3G!!sort -r<CR>")
    ),
    case!(
        "a filter motion from a fold counts its end twice and fails",
        TEXT,
        concat!(one!(), "3G!jsort -r<CR>")
    ),
    case!(
        "a filter to the end of the buffer from a fold",
        TEXT,
        concat!(one!(), "3G!Gsort -r<CR>")
    ),
    case!(
        "a count before the colon from a fold line",
        TEXT,
        concat!(one!(), "3G2:s/ /_/<CR>")
    ),
    case!(
        "a delete past the end goes to the last closed fold",
        TEXT,
        concat!(one!(), ":7,11d<CR>")
    ),
    case!(
        "a normal delete of the last line under a fold",
        TEXT,
        concat!(one!(), "zE:9,10fold<CR>Gdd")
    ),
    case!(
        "a global delete of the last line under a fold",
        TEXT,
        concat!(one!(), "zE:9,10fold<CR>:g/lambda/d<CR>")
    ),
    case!(
        "delete on a nested closed fold takes the outer one",
        TEXT,
        concat!(nest!(), ":4d<CR>")
    ),
    case!(
        "delete over adjacent closed folds",
        TEXT,
        concat!(nest!(), ":7,9d<CR>")
    ),
    case!(
        "substitute over a range with two folds",
        TEXT,
        concat!(nest!(), ":2,9s/ /_/<CR>")
    ),
    case!(
        "a global over all closed folds",
        TEXT,
        concat!(nest!(), ":g/i/d<CR>")
    ),
    case!(
        "a filter operator between two folds",
        TEXT,
        concat!(nest!(), "2G!3jsort -r<CR>")
    ),
    case!(
        "an inverted global with folds",
        TEXT,
        concat!(nest!(), ":v/five/s/ /_/<CR>")
    ),
];

/// `:folddoopen` and `:folddoclosed` (`:h :folddoopen`), verified against real Neovim.
pub(super) const FOLD_DO_CASES: &[OracleCase] = &[
    case!(
        "folddoopen runs on the lines outside closed folds",
        TEXT,
        concat!(nest!(), ":folddoopen s/ /_/<CR>")
    ),
    case!(
        "folddoclosed runs on the lines in closed folds",
        TEXT,
        concat!(nest!(), ":folddoclosed s/ /_/<CR>")
    ),
    case!(
        "folddoopen in the shortest abbreviation",
        TEXT,
        concat!(nest!(), ":foldd d<CR>")
    ),
    case!(
        "folddoclosed in the shortest abbreviation",
        TEXT,
        concat!(nest!(), ":folddoc d<CR>")
    ),
    case!(
        "folddoclosed with a range",
        TEXT,
        concat!(nest!(), ":1,4folddoclosed s/ /_/<CR>")
    ),
    case!(
        "folddoopen with a range ending in a fold",
        TEXT,
        concat!(nest!(), ":1,4folddoopen s/ /_/<CR>")
    ),
    case!(
        "folddoclosed with normal",
        TEXT,
        concat!(nest!(), ":folddoclosed normal A!<CR>")
    ),
    case!(
        "folddo is one undo step",
        TEXT,
        concat!(nest!(), ":folddoclosed s/ /_/<CR>u")
    ),
    case!(
        "folddoopen with a bar in its command",
        TEXT,
        concat!(nest!(), ":folddoopen s/ /_/|s/a/A/<CR>")
    ),
    case!(
        "folddoclosed without folds does nothing",
        TEXT,
        ":folddoclosed d<CR>x"
    ),
    case!(
        "folddoopen without folds runs on every line",
        TEXT,
        ":folddoopen s/ /_/<CR>"
    ),
];
