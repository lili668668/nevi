use super::OracleCase;

const TEXT: &str = "alpha one\nbeta two\n  gamma three\ndelta four\n  eps five\nzeta six\n  eta seven\ntheta eight\n  iota nine\nkappa ten\nlambda eleven\n";
const SHORT: &str = "alpha one\nbeta two\n  gamma three\ndelta four\n  eps five\nzeta six\n  eta seven\ntheta eight\n";

const BRACED: &str = "alpha one {\n    beta two;\n  gamma three;\ndelta four;\n  eps five;\nzeta six;\n  eta seven;\ntheta eight;\n}\n";

macro_rules! case {
    ($name:literal, $text:expr, $keys:expr) => {
        OracleCase {
            name: $name,
            initial_text: $text,
            keys: $keys,
        }
    };
}

/// Folds at the edges of the buffer and of each other, verified against real Neovim.
pub(super) const FOLD_EDGE_CASES: &[OracleCase] = &[
    case!("everything folded, down", TEXT, ":%fold<CR>jx"),
    case!("everything folded, down by a count", TEXT, ":%fold<CR>3jx"),
    case!(
        "everything folded, to the end and up",
        TEXT,
        ":%fold<CR>Gkx"
    ),
    case!("everything folded, the last line", TEXT, ":%fold<CR>G$x"),
    case!("everything folded, dd twice", TEXT, ":%fold<CR>jdd."),
    case!(
        "everything folded, a put after a yank",
        TEXT,
        ":%fold<CR>jyyp"
    ),
    case!(
        "everything folded, a put before a yank",
        TEXT,
        ":%fold<CR>GyyP"
    ),
    case!(
        "everything folded, a line opened below",
        TEXT,
        ":%fold<CR>onew<Esc>"
    ),
    case!(
        "everything folded, a line opened above",
        TEXT,
        ":%fold<CR>GOnew<Esc>"
    ),
    case!("everything folded, an insert", TEXT, ":%fold<CR>jiX<Esc>"),
    case!("everything folded, a join", TEXT, ":%fold<CR>JJ"),
    case!("everything folded, a shift", TEXT, ":%fold<CR>j>>"),
    case!(
        "everything folded, a shift to the end",
        TEXT,
        ":%fold<CR>>G"
    ),
    case!(
        "everything folded, a delete to the end",
        TEXT,
        ":%fold<CR>jdG"
    ),
    case!(
        "everything folded, a delete to the start",
        TEXT,
        ":%fold<CR>GdggP"
    ),
    case!("everything folded, a change", TEXT, ":%fold<CR>jccX<Esc>"),
    case!(
        "everything folded, a selection of lines",
        TEXT,
        ":%fold<CR>jVjdG"
    ),
    case!(
        "everything folded, a charwise selection",
        TEXT,
        ":%fold<CR>jllvjd"
    ),
    case!(
        "everything folded, a word forward",
        TEXT,
        ":%fold<CR>wwwwwwx"
    ),
    case!(
        "everything folded, a paragraph forward",
        TEXT,
        ":%fold<CR>}x"
    ),
    case!("everything folded, a search", TEXT, ":%fold<CR>/eta<CR>x"),
    case!(
        "everything folded, a search back",
        TEXT,
        ":%fold<CR>G?beta<CR>x"
    ),
    case!("everything folded, the next fold", TEXT, ":%fold<CR>zjx"),
    case!("everything folded, two folds on", TEXT, ":%fold<CR>2zjx"),
    case!(
        "everything folded, the previous fold",
        TEXT,
        ":%fold<CR>Gzkx"
    ),
    case!(
        "everything folded, the end of the fold",
        TEXT,
        ":%fold<CR>j]zx"
    ),
    case!(
        "everything folded, the start of the fold",
        TEXT,
        ":%fold<CR>j[zx"
    ),
    case!(
        "everything folded, delete to the next fold",
        TEXT,
        ":%fold<CR>dzj"
    ),
    case!(
        "everything folded, open and close",
        TEXT,
        ":%fold<CR>jzojzcx"
    ),
    case!("everything folded, toggle twice", TEXT, ":%fold<CR>jzazax"),
    case!(
        "everything folded, delete the fold",
        TEXT,
        ":%fold<CR>jzdjx"
    ),
    case!(
        "everything folded, delete every fold",
        TEXT,
        ":%fold<CR>zEjx"
    ),
    case!(
        "everything folded, open all and close all",
        TEXT,
        ":%fold<CR>zRzMjx"
    ),
    case!(
        "everything folded, a command on each line",
        TEXT,
        ":%fold<CR>:g/a/s/a/A/<CR>"
    ),
    case!(
        "everything folded, a delete of everything",
        TEXT,
        ":%fold<CR>:%d<CR>"
    ),
    case!(
        "everything folded, a delete of a line",
        TEXT,
        ":%fold<CR>:2d<CR>"
    ),
    case!(
        "everything folded, a mark in a fold",
        TEXT,
        ":%fold<CR>Gmaggj'ax"
    ),
    case!(
        "everything folded, a normal command on every line",
        TEXT,
        ":%fold<CR>:%normal x<CR>"
    ),
    case!("everything folded, a macro", TEXT, ":%fold<CR>qqjxq2@q"),
    case!(
        "everything folded, a fold over the folds",
        TEXT,
        ":%fold<CR>ggzfGzojx"
    ),
    case!(
        "everything folded, a fold made with a search",
        TEXT,
        ":%fold<CR>zf/eta<CR>jx"
    ),
    case!(
        "everything folded, a fold made backwards",
        TEXT,
        ":%fold<CR>Gzf?gamma<CR>x"
    ),
    case!(
        "everything folded, a fold of a paragraph",
        TEXT,
        ":%fold<CR>zfapjx"
    ),
    case!("everything folded, a counted fold", TEXT, ":%fold<CR>3zFjx"),
    case!(
        "adjacent folds, down",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjx"
    ),
    case!(
        "adjacent folds, down by a count",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg3jx"
    ),
    case!(
        "adjacent folds, to the end and up",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggGkx"
    ),
    case!(
        "adjacent folds, the last line",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggG$x"
    ),
    case!(
        "adjacent folds, dd twice",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjdd."
    ),
    case!(
        "adjacent folds, a put after a yank",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjyyp"
    ),
    case!(
        "adjacent folds, a put before a yank",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggGyyP"
    ),
    case!(
        "adjacent folds, a line opened below",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggonew<Esc>"
    ),
    case!(
        "adjacent folds, a line opened above",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggGOnew<Esc>"
    ),
    case!(
        "adjacent folds, an insert",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjiX<Esc>"
    ),
    case!(
        "adjacent folds, a join",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggJJ"
    ),
    case!(
        "adjacent folds, a shift",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggj>>"
    ),
    case!(
        "adjacent folds, a shift to the end",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg>G"
    ),
    case!(
        "adjacent folds, a delete to the end",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjdG"
    ),
    case!(
        "adjacent folds, a delete to the start",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggGdggP"
    ),
    case!(
        "adjacent folds, a change",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjccX<Esc>"
    ),
    case!(
        "adjacent folds, a selection of lines",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjVjdG"
    ),
    case!(
        "adjacent folds, a charwise selection",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjllvjd"
    ),
    case!(
        "adjacent folds, a word forward",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggwwwwwwx"
    ),
    case!(
        "adjacent folds, a paragraph forward",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg}x"
    ),
    case!(
        "adjacent folds, a search",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg/eta<CR>x"
    ),
    case!(
        "adjacent folds, a search back",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggG?beta<CR>x"
    ),
    case!(
        "adjacent folds, the next fold",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggzjx"
    ),
    case!(
        "adjacent folds, two folds on",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg2zjx"
    ),
    case!(
        "adjacent folds, the previous fold",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggGzkx"
    ),
    case!(
        "adjacent folds, the end of the fold",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggj]zx"
    ),
    case!(
        "adjacent folds, the start of the fold",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggj[zx"
    ),
    case!(
        "adjacent folds, delete to the next fold",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggdzj"
    ),
    case!(
        "adjacent folds, open and close",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjzojzcx"
    ),
    case!(
        "adjacent folds, toggle twice",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjzazax"
    ),
    case!(
        "adjacent folds, delete the fold",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggjzdjx"
    ),
    case!(
        "adjacent folds, delete every fold",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggzEjx"
    ),
    case!(
        "adjacent folds, open all and close all",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggzRzMjx"
    ),
    case!(
        "adjacent folds, a command on each line",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg:g/a/s/a/A/<CR>"
    ),
    case!(
        "adjacent folds, a delete of everything",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg:%d<CR>"
    ),
    case!(
        "adjacent folds, a delete of a line",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg:2d<CR>"
    ),
    case!(
        "adjacent folds, a mark in a fold",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggGmaggj'ax"
    ),
    case!(
        "adjacent folds, a normal command on every line",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg:%normal x<CR>"
    ),
    case!(
        "adjacent folds, a macro",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggqqjxq2@q"
    ),
    case!(
        "adjacent folds, a fold over the folds",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggggzfGzojx"
    ),
    case!(
        "adjacent folds, a fold made with a search",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggzf/eta<CR>jx"
    ),
    case!(
        "adjacent folds, a fold made backwards",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggGzf?gamma<CR>x"
    ),
    case!(
        "adjacent folds, a fold of a paragraph",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>ggzfapjx"
    ),
    case!(
        "adjacent folds, a counted fold",
        TEXT,
        ":2,3fold<CR>:4,5fold<CR>:6,7fold<CR>gg3zFjx"
    ),
    case!(
        "folds at both ends, down",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjx"
    ),
    case!(
        "folds at both ends, down by a count",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg3jx"
    ),
    case!(
        "folds at both ends, to the end and up",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggGkx"
    ),
    case!(
        "folds at both ends, the last line",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggG$x"
    ),
    case!(
        "folds at both ends, dd twice",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjdd."
    ),
    case!(
        "folds at both ends, a put after a yank",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjyyp"
    ),
    case!(
        "folds at both ends, a put before a yank",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggGyyP"
    ),
    case!(
        "folds at both ends, a line opened below",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggonew<Esc>"
    ),
    case!(
        "folds at both ends, a line opened above",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggGOnew<Esc>"
    ),
    case!(
        "folds at both ends, an insert",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjiX<Esc>"
    ),
    case!(
        "folds at both ends, a join",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggJJ"
    ),
    case!(
        "folds at both ends, a shift",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggj>>"
    ),
    case!(
        "folds at both ends, a shift to the end",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg>G"
    ),
    case!(
        "folds at both ends, a delete to the end",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjdG"
    ),
    case!(
        "folds at both ends, a delete to the start",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggGdggP"
    ),
    case!(
        "folds at both ends, a change",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjccX<Esc>"
    ),
    case!(
        "folds at both ends, a selection of lines",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjVjdG"
    ),
    case!(
        "folds at both ends, a charwise selection",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjllvjd"
    ),
    case!(
        "folds at both ends, a word forward",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggwwwwwwx"
    ),
    case!(
        "folds at both ends, a paragraph forward",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg}x"
    ),
    case!(
        "folds at both ends, a search",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg/eta<CR>x"
    ),
    case!(
        "folds at both ends, a search back",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggG?beta<CR>x"
    ),
    case!(
        "folds at both ends, the next fold",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggzjx"
    ),
    case!(
        "folds at both ends, two folds on",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg2zjx"
    ),
    case!(
        "folds at both ends, the previous fold",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggGzkx"
    ),
    case!(
        "folds at both ends, the end of the fold",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggj]zx"
    ),
    case!(
        "folds at both ends, the start of the fold",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggj[zx"
    ),
    case!(
        "folds at both ends, delete to the next fold",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggdzj"
    ),
    case!(
        "folds at both ends, open and close",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjzojzcx"
    ),
    case!(
        "folds at both ends, toggle twice",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjzazax"
    ),
    case!(
        "folds at both ends, delete the fold",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggjzdjx"
    ),
    case!(
        "folds at both ends, delete every fold",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggzEjx"
    ),
    case!(
        "folds at both ends, open all and close all",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggzRzMjx"
    ),
    case!(
        "folds at both ends, a command on each line",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg:g/a/s/a/A/<CR>"
    ),
    case!(
        "folds at both ends, a delete of everything",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg:%d<CR>"
    ),
    case!(
        "folds at both ends, a delete of a line",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg:2d<CR>"
    ),
    case!(
        "folds at both ends, a mark in a fold",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggGmaggj'ax"
    ),
    case!(
        "folds at both ends, a normal command on every line",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg:%normal x<CR>"
    ),
    case!(
        "folds at both ends, a macro",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggqqjxq2@q"
    ),
    case!(
        "folds at both ends, a fold over the folds",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggggzfGzojx"
    ),
    case!(
        "folds at both ends, a fold made with a search",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggzf/eta<CR>jx"
    ),
    case!(
        "folds at both ends, a fold made backwards",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggGzf?gamma<CR>x"
    ),
    case!(
        "folds at both ends, a fold of a paragraph",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>ggzfapjx"
    ),
    case!(
        "folds at both ends, a counted fold",
        TEXT,
        ":1,2fold<CR>:10,11fold<CR>gg3zFjx"
    ),
    case!("one line folds, down", TEXT, ":3fold<CR>:5fold<CR>ggjx"),
    case!(
        "one line folds, down by a count",
        TEXT,
        ":3fold<CR>:5fold<CR>gg3jx"
    ),
    case!(
        "one line folds, to the end and up",
        TEXT,
        ":3fold<CR>:5fold<CR>ggGkx"
    ),
    case!(
        "one line folds, the last line",
        TEXT,
        ":3fold<CR>:5fold<CR>ggG$x"
    ),
    case!(
        "one line folds, dd twice",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjdd."
    ),
    case!(
        "one line folds, a put after a yank",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjyyp"
    ),
    case!(
        "one line folds, a put before a yank",
        TEXT,
        ":3fold<CR>:5fold<CR>ggGyyP"
    ),
    case!(
        "one line folds, a line opened below",
        TEXT,
        ":3fold<CR>:5fold<CR>ggonew<Esc>"
    ),
    case!(
        "one line folds, a line opened above",
        TEXT,
        ":3fold<CR>:5fold<CR>ggGOnew<Esc>"
    ),
    case!(
        "one line folds, an insert",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjiX<Esc>"
    ),
    case!("one line folds, a join", TEXT, ":3fold<CR>:5fold<CR>ggJJ"),
    case!("one line folds, a shift", TEXT, ":3fold<CR>:5fold<CR>ggj>>"),
    case!(
        "one line folds, a shift to the end",
        TEXT,
        ":3fold<CR>:5fold<CR>gg>G"
    ),
    case!(
        "one line folds, a delete to the end",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjdG"
    ),
    case!(
        "one line folds, a delete to the start",
        TEXT,
        ":3fold<CR>:5fold<CR>ggGdggP"
    ),
    case!(
        "one line folds, a change",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjccX<Esc>"
    ),
    case!(
        "one line folds, a selection of lines",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjVjdG"
    ),
    case!(
        "one line folds, a charwise selection",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjllvjd"
    ),
    case!(
        "one line folds, a word forward",
        TEXT,
        ":3fold<CR>:5fold<CR>ggwwwwwwx"
    ),
    case!(
        "one line folds, a paragraph forward",
        TEXT,
        ":3fold<CR>:5fold<CR>gg}x"
    ),
    case!(
        "one line folds, a search",
        TEXT,
        ":3fold<CR>:5fold<CR>gg/eta<CR>x"
    ),
    case!(
        "one line folds, a search back",
        TEXT,
        ":3fold<CR>:5fold<CR>ggG?beta<CR>x"
    ),
    case!(
        "one line folds, the next fold",
        TEXT,
        ":3fold<CR>:5fold<CR>ggzjx"
    ),
    case!(
        "one line folds, two folds on",
        TEXT,
        ":3fold<CR>:5fold<CR>gg2zjx"
    ),
    case!(
        "one line folds, the previous fold",
        TEXT,
        ":3fold<CR>:5fold<CR>ggGzkx"
    ),
    case!(
        "one line folds, the end of the fold",
        TEXT,
        ":3fold<CR>:5fold<CR>ggj]zx"
    ),
    case!(
        "one line folds, the start of the fold",
        TEXT,
        ":3fold<CR>:5fold<CR>ggj[zx"
    ),
    case!(
        "one line folds, delete to the next fold",
        TEXT,
        ":3fold<CR>:5fold<CR>ggdzj"
    ),
    case!(
        "one line folds, open and close",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjzojzcx"
    ),
    case!(
        "one line folds, toggle twice",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjzazax"
    ),
    case!(
        "one line folds, delete the fold",
        TEXT,
        ":3fold<CR>:5fold<CR>ggjzdjx"
    ),
    case!(
        "one line folds, delete every fold",
        TEXT,
        ":3fold<CR>:5fold<CR>ggzEjx"
    ),
    case!(
        "one line folds, open all and close all",
        TEXT,
        ":3fold<CR>:5fold<CR>ggzRzMjx"
    ),
    case!(
        "one line folds, a command on each line",
        TEXT,
        ":3fold<CR>:5fold<CR>gg:g/a/s/a/A/<CR>"
    ),
    case!(
        "one line folds, a delete of everything",
        TEXT,
        ":3fold<CR>:5fold<CR>gg:%d<CR>"
    ),
    case!(
        "one line folds, a delete of a line",
        TEXT,
        ":3fold<CR>:5fold<CR>gg:2d<CR>"
    ),
    case!(
        "one line folds, a mark in a fold",
        TEXT,
        ":3fold<CR>:5fold<CR>ggGmaggj'ax"
    ),
    case!(
        "one line folds, a normal command on every line",
        TEXT,
        ":3fold<CR>:5fold<CR>gg:%normal x<CR>"
    ),
    case!(
        "one line folds, a macro",
        TEXT,
        ":3fold<CR>:5fold<CR>ggqqjxq2@q"
    ),
    case!(
        "one line folds, a fold over the folds",
        TEXT,
        ":3fold<CR>:5fold<CR>ggggzfGzojx"
    ),
    case!(
        "one line folds, a fold made with a search",
        TEXT,
        ":3fold<CR>:5fold<CR>ggzf/eta<CR>jx"
    ),
    case!(
        "one line folds, a fold made backwards",
        TEXT,
        ":3fold<CR>:5fold<CR>ggGzf?gamma<CR>x"
    ),
    case!(
        "one line folds, a fold of a paragraph",
        TEXT,
        ":3fold<CR>:5fold<CR>ggzfapjx"
    ),
    case!(
        "one line folds, a counted fold",
        TEXT,
        ":3fold<CR>:5fold<CR>gg3zFjx"
    ),
];

/// The column the cursor keeps and aims for on closed folds, verified against real Neovim.
pub(super) const FOLD_COLUMN_CASES: &[OracleCase] = &[
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>x",
        SHORT,
        "4Glllll:3,5fold<CR>x"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>dd",
        SHORT,
        "4Glllll:3,5fold<CR>dd"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>dl",
        SHORT,
        "4Glllll:3,5fold<CR>dl"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>X",
        SHORT,
        "4Glllll:3,5fold<CR>X"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>D",
        SHORT,
        "4Glllll:3,5fold<CR>D"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>dj",
        SHORT,
        "4Glllll:3,5fold<CR>dj"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>~",
        SHORT,
        "4Glllll:3,5fold<CR>~"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>dh",
        SHORT,
        "4Glllll:3,5fold<CR>dh"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>d$",
        SHORT,
        "4Glllll:3,5fold<CR>d$"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>dw",
        SHORT,
        "4Glllll:3,5fold<CR>dw"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>dk",
        SHORT,
        "4Glllll:3,5fold<CR>dk"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>d0",
        SHORT,
        "4Glllll:3,5fold<CR>d0"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>x.x",
        SHORT,
        "4Glllll:3,5fold<CR>x.x"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllzfj4Gllllx",
        SHORT,
        "3Gllzfj4Gllllx"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllzfjx",
        SHORT,
        "3Gllzfjx"
    ),
    case!(
        "the cursor column around closed folds, keys 8Gllzf3Gx",
        SHORT,
        "8Gllzf3Gx"
    ),
    case!(
        "the cursor column around closed folds, keys 8Gllzf?gamma<CR>x",
        SHORT,
        "8Gllzf?gamma<CR>x"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllzf/eta<CR>x",
        SHORT,
        "3Gllzf/eta<CR>x"
    ),
    case!(
        "the cursor column around closed folds, keys 8Gllzfkx",
        SHORT,
        "8Gllzfkx"
    ),
    case!(
        "the cursor column around closed folds, keys 5Gllzfkx",
        SHORT,
        "5Gllzfkx"
    ),
    case!(
        "the cursor column around closed folds, keys 8Gllzf3Gdd",
        SHORT,
        "8Gllzf3Gdd"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllzfj",
        SHORT,
        "3Gllzfj"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllzfjzo",
        SHORT,
        "3Gllzfjzo"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllzfjzoj",
        SHORT,
        "3Gllzfjzoj"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllzfjj",
        SHORT,
        "3Gllzfjj"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllzfjk",
        SHORT,
        "3Gllzfjk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gll:3,4fold<CR>k",
        SHORT,
        "3Gll:3,4fold<CR>k"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllllzfjk",
        SHORT,
        "3Gllllzfjk"
    ),
    case!(
        "the cursor column around closed folds, keys 3GllllVjzfk",
        SHORT,
        "3GllllVjzfk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllllzcx",
        SHORT,
        "3Gllllzcx"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllllzfjzojx",
        SHORT,
        "3Gllllzfjzojx"
    ),
    case!(
        "the cursor column around closed folds, keys 8Gllllzfkk",
        SHORT,
        "8Gllllzfkk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllllzfjzdj",
        SHORT,
        "3Gllllzfjzdj"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllllzfjzozck",
        SHORT,
        "3Gllllzfjzozck"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gll:3,4fold<CR>zok",
        SHORT,
        "3Gll:3,4fold<CR>zok"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllllzfjyyk",
        SHORT,
        "3Gllllzfjyyk"
    ),
    case!(
        "the cursor column around closed folds, keys 4Gllllzfkk",
        SHORT,
        "4Gllllzfkk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>yyk",
        SHORT,
        "3Gllll:3,5fold<CR>yyk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>yjk",
        SHORT,
        "3Gllll:3,5fold<CR>yjk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>yapjj",
        SHORT,
        "3Gllll:3,5fold<CR>yapjj"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>g_k",
        SHORT,
        "3Gllll:3,5fold<CR>g_k"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>5|k",
        SHORT,
        "3Gllll:3,5fold<CR>5|k"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>==k",
        BRACED,
        "3Gllll:3,5fold<CR>==k"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>gUUk",
        SHORT,
        "3Gllll:3,5fold<CR>gUUk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>Vyk",
        SHORT,
        "3Gllll:3,5fold<CR>Vyk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>V<Esc>k",
        SHORT,
        "3Gllll:3,5fold<CR>V<Esc>k"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>v<Esc>k",
        SHORT,
        "3Gllll:3,5fold<CR>v<Esc>k"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR><Esc>k",
        SHORT,
        "3Gllll:3,5fold<CR><Esc>k"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>ggjjk",
        SHORT,
        "3Gllll:3,5fold<CR>ggjjk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>Gkkk",
        SHORT,
        "3Gllll:3,5fold<CR>Gkkk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>mak",
        SHORT,
        "3Gllll:3,5fold<CR>mak"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>zzk",
        SHORT,
        "3Gllll:3,5fold<CR>zzk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>zozck",
        SHORT,
        "3Gllll:3,5fold<CR>zozck"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>yyxuk",
        SHORT,
        "3Gllll:3,5fold<CR>yyxuk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>:<CR>k",
        SHORT,
        "3Gllll:3,5fold<CR>:<CR>k"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>hk",
        SHORT,
        "3Gllll:3,5fold<CR>hk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>3|jkk",
        SHORT,
        "3Gllll:3,5fold<CR>3|jkk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>*k",
        SHORT,
        "3Gllll:3,5fold<CR>*k"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>V<Esc>gvk",
        SHORT,
        "3Gllll:3,5fold<CR>V<Esc>gvk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>fqk",
        SHORT,
        "3Gllll:3,5fold<CR>fqk"
    ),
    case!(
        "the cursor column around closed folds, keys 3Gllll:3,5fold<CR>zkk",
        SHORT,
        "3Gllll:3,5fold<CR>zkk"
    ),
    case!(
        "the cursor column around closed folds, keys :%fold<CR>wx",
        SHORT,
        ":%fold<CR>wx"
    ),
    case!(
        "the cursor column around closed folds, keys :%fold<CR>ex",
        SHORT,
        ":%fold<CR>ex"
    ),
    case!(
        "the cursor column around closed folds, keys :3,6fold<CR>3GWx",
        SHORT,
        ":3,6fold<CR>3GWx"
    ),
    case!(
        "the cursor column around closed folds, keys :3,6fold<CR>3GEx",
        SHORT,
        ":3,6fold<CR>3GEx"
    ),
    case!(
        "the cursor column around closed folds, keys :3,6fold<CR>gg$ww",
        SHORT,
        ":3,6fold<CR>gg$ww"
    ),
    case!(
        "the cursor column around closed folds, keys :3,6fold<CR>2G$2wx",
        SHORT,
        ":3,6fold<CR>2G$2wx"
    ),
    case!(
        "the cursor column around closed folds, keys :3,6fold<CR>3Gqqwjq",
        SHORT,
        ":3,6fold<CR>3Gqqwjq"
    ),
    case!(
        "the cursor column around closed folds, keys 4Glllll:3,5fold<CR>cl!<Esc>",
        SHORT,
        "4Glllll:3,5fold<CR>cl!<Esc>"
    ),
];
