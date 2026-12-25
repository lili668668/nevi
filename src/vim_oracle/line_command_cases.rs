use super::OracleCase;

const TEXT_0: &str = "one\n  two alpha\n\n    three\nfour beta\n  five\nsix alpha\n\tseven\n";
const TEXT_1: &str = "alpha one\n  beta two\nalpha three\ngamma\n  alpha four\nbeta five\ndelta\n";
const TEXT_2: &str = "alpha one\n  beta two\n\ngamma\n  alpha four\n";
const TEXT_3: &str =
    "b 10 apple\nA 2 Banana\n  c -3 cherry\n\nb 10 apple\n0x1F fig\n1.5e2 date\na 7 Apple\n";
const TEXT_4: &str = "d\nc\nb\na\n";
const TEXT_5: &str = "ddd\nccc\nbbb\naaa\n";
const TEXT_6: &str = "ddd\nccc\nbbb\naaa\neee\n";
const TEXT_7: &str = "za1\nya2\nxa0\n";
const TEXT_8: &str = "";

/// `:d` `:y` `:m` `:t` `:j` `:>` `:<` `:g` `:normal` `:sort` and `:r`.
pub(super) const LINE_COMMAND_CASES: &[OracleCase] = &[
    OracleCase {
        name: "line command: the cursor after :d",
        initial_text: TEXT_0,
        keys: "5Gllll:d<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :d",
        initial_text: TEXT_0,
        keys: "5Gllll:d<CR>u",
    },
    OracleCase {
        name: "line command: redo of :d",
        initial_text: TEXT_0,
        keys: "5Gllll:d<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: '[ and '] after :d",
        initial_text: TEXT_0,
        keys: "5Gllll:d<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2d",
        initial_text: TEXT_0,
        keys: "5Gllll:2d<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :d 3",
        initial_text: TEXT_0,
        keys: "5Gllll:d 3<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :d 3",
        initial_text: TEXT_0,
        keys: "5Gllll:d 3<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :d 3",
        initial_text: TEXT_0,
        keys: "5Gllll:d 3<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,4d",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4d<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: redo of :2,4d",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4d<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: the cursor after :$d",
        initial_text: TEXT_0,
        keys: "5Gllll:$d<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :$d",
        initial_text: TEXT_0,
        keys: "5Gllll:$d<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :$d",
        initial_text: TEXT_0,
        keys: "5Gllll:$d<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :%d",
        initial_text: TEXT_0,
        keys: "5Gllll:%d<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :1,3d x",
        initial_text: TEXT_0,
        keys: "5Gllll:1,3d x<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :1,3d x",
        initial_text: TEXT_0,
        keys: "5Gllll:1,3d x<CR>u",
    },
    OracleCase {
        name: "line command: redo of :1,3d x",
        initial_text: TEXT_0,
        keys: "5Gllll:1,3d x<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: '[ and '] after :1,3d x",
        initial_text: TEXT_0,
        keys: "5Gllll:1,3d x<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :y",
        initial_text: TEXT_0,
        keys: "5Gllll:y<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,4y",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4y<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :2,4y",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4y<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :2,4y",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4y<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :d a",
        initial_text: TEXT_0,
        keys: "5Gllll:d a<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: redo of :d a",
        initial_text: TEXT_0,
        keys: "5Gllll:d a<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: the cursor after :d _",
        initial_text: TEXT_0,
        keys: "5Gllll:d _<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :d _",
        initial_text: TEXT_0,
        keys: "5Gllll:d _<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :d _",
        initial_text: TEXT_0,
        keys: "5Gllll:d _<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :8d",
        initial_text: TEXT_0,
        keys: "5Gllll:8d<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :7,8d",
        initial_text: TEXT_0,
        keys: "5Gllll:7,8d<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :7,8d",
        initial_text: TEXT_0,
        keys: "5Gllll:7,8d<CR>u",
    },
    OracleCase {
        name: "line command: redo of :7,8d",
        initial_text: TEXT_0,
        keys: "5Gllll:7,8d<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: '[ and '] after :7,8d",
        initial_text: TEXT_0,
        keys: "5Gllll:7,8d<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :m0",
        initial_text: TEXT_0,
        keys: "5Gllll:m0<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :m$",
        initial_text: TEXT_0,
        keys: "5Gllll:m$<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :m$",
        initial_text: TEXT_0,
        keys: "5Gllll:m$<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :m$",
        initial_text: TEXT_0,
        keys: "5Gllll:m$<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,3m6",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m6<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: redo of :2,3m6",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m6<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: the cursor after :2,3m$",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m$<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :2,3m$",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m$<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :2,3m$",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m$<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :8m0",
        initial_text: TEXT_0,
        keys: "5Gllll:8m0<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,3m1",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m1<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :2,3m1",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m1<CR>u",
    },
    OracleCase {
        name: "line command: redo of :2,3m1",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m1<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: '[ and '] after :2,3m1",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m1<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,3m3",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m3<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :m.",
        initial_text: TEXT_0,
        keys: "5Gllll:m.<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :m.",
        initial_text: TEXT_0,
        keys: "5Gllll:m.<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :m.",
        initial_text: TEXT_0,
        keys: "5Gllll:m.<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,3m2",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m2<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: redo of :2,3m2",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3m2<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: the cursor after :5,6m2",
        initial_text: TEXT_0,
        keys: "5Gllll:5,6m2<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :5,6m2",
        initial_text: TEXT_0,
        keys: "5Gllll:5,6m2<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :5,6m2",
        initial_text: TEXT_0,
        keys: "5Gllll:5,6m2<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :t0",
        initial_text: TEXT_0,
        keys: "5Gllll:t0<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :t$",
        initial_text: TEXT_0,
        keys: "5Gllll:t$<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :t$",
        initial_text: TEXT_0,
        keys: "5Gllll:t$<CR>u",
    },
    OracleCase {
        name: "line command: redo of :t$",
        initial_text: TEXT_0,
        keys: "5Gllll:t$<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: '[ and '] after :t$",
        initial_text: TEXT_0,
        keys: "5Gllll:t$<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :t.",
        initial_text: TEXT_0,
        keys: "5Gllll:t.<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,3t6",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3t6<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :2,3t6",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3t6<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :2,3t6",
        initial_text: TEXT_0,
        keys: "5Gllll:2,3t6<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :co 0",
        initial_text: TEXT_0,
        keys: "5Gllll:co 0<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: redo of :co 0",
        initial_text: TEXT_0,
        keys: "5Gllll:co 0<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: the cursor after :copy2",
        initial_text: TEXT_0,
        keys: "5Gllll:copy2<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :copy2",
        initial_text: TEXT_0,
        keys: "5Gllll:copy2<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :copy2",
        initial_text: TEXT_0,
        keys: "5Gllll:copy2<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :j",
        initial_text: TEXT_0,
        keys: "5Gllll:j<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :j!",
        initial_text: TEXT_0,
        keys: "5Gllll:j!<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :j!",
        initial_text: TEXT_0,
        keys: "5Gllll:j!<CR>u",
    },
    OracleCase {
        name: "line command: redo of :j!",
        initial_text: TEXT_0,
        keys: "5Gllll:j!<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: '[ and '] after :j!",
        initial_text: TEXT_0,
        keys: "5Gllll:j!<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,4j",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4j<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :j 3",
        initial_text: TEXT_0,
        keys: "5Gllll:j 3<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :j 3",
        initial_text: TEXT_0,
        keys: "5Gllll:j 3<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :j 3",
        initial_text: TEXT_0,
        keys: "5Gllll:j 3<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,4j!",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4j!<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: redo of :2,4j!",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4j!<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: the cursor after :3,3j",
        initial_text: TEXT_0,
        keys: "5Gllll:3,3j<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :3,3j",
        initial_text: TEXT_0,
        keys: "5Gllll:3,3j<CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :3,3j",
        initial_text: TEXT_0,
        keys: "5Gllll:3,3j<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :$j",
        initial_text: TEXT_0,
        keys: "5Gllll:$j<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :8j",
        initial_text: TEXT_0,
        keys: "5Gllll:8j<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :8j",
        initial_text: TEXT_0,
        keys: "5Gllll:8j<CR>u",
    },
    OracleCase {
        name: "line command: redo of :8j",
        initial_text: TEXT_0,
        keys: "5Gllll:8j<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: '[ and '] after :8j",
        initial_text: TEXT_0,
        keys: "5Gllll:8j<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :>",
        initial_text: TEXT_0,
        keys: "5Gllll:><CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :<lt>",
        initial_text: TEXT_0,
        keys: "5Gllll:<lt><CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :<lt>",
        initial_text: TEXT_0,
        keys: "5Gllll:<lt><CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :<lt>",
        initial_text: TEXT_0,
        keys: "5Gllll:<lt><CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :>>",
        initial_text: TEXT_0,
        keys: "5Gllll:>><CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: redo of :>>",
        initial_text: TEXT_0,
        keys: "5Gllll:>><CR>u<C-r>",
    },
    OracleCase {
        name: "line command: the cursor after :2,4>",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4><CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :2,4>",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4><CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :2,4>",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4><CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :2,4<lt>",
        initial_text: TEXT_0,
        keys: "5Gllll:2,4<lt><CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :> 3",
        initial_text: TEXT_0,
        keys: "5Gllll:> 3<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :> 3",
        initial_text: TEXT_0,
        keys: "5Gllll:> 3<CR>u",
    },
    OracleCase {
        name: "line command: redo of :> 3",
        initial_text: TEXT_0,
        keys: "5Gllll:> 3<CR>u<C-r>",
    },
    OracleCase {
        name: "line command: '[ and '] after :> 3",
        initial_text: TEXT_0,
        keys: "5Gllll:> 3<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :>>> 2",
        initial_text: TEXT_0,
        keys: "5Gllll:>>> 2<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :%>",
        initial_text: TEXT_0,
        keys: "5Gllll:%><CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :%>",
        initial_text: TEXT_0,
        keys: "5Gllll:%><CR>u",
    },
    OracleCase {
        name: "line command: '[ and '] after :%>",
        initial_text: TEXT_0,
        keys: "5Gllll:%><CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "line command: the cursor after :3>",
        initial_text: TEXT_0,
        keys: "5Gllll:3><CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: redo of :3>",
        initial_text: TEXT_0,
        keys: "5Gllll:3><CR>u<C-r>",
    },
    OracleCase {
        name: "line command: d reg paste, 2G:d<CR>Gp",
        initial_text: TEXT_0,
        keys: "2G:d<CR>Gp",
    },
    OracleCase {
        name: "line command: d named paste, :2,3d a<CR>G\"ap",
        initial_text: TEXT_0,
        keys: ":2,3d a<CR>G\"ap",
    },
    OracleCase {
        name: "line command: d numbered, :2,3d<CR>G\"1p",
        initial_text: TEXT_0,
        keys: ":2,3d<CR>G\"1p",
    },
    OracleCase {
        name: "line command: y paste, :2,4y<CR>Gp",
        initial_text: TEXT_0,
        keys: ":2,4y<CR>Gp",
    },
    OracleCase {
        name: "line command: y reg zero, :2,3y<CR>G\"0p",
        initial_text: TEXT_0,
        keys: ":2,3y<CR>G\"0p",
    },
    OracleCase {
        name: "line command: y append, :2y a<CR>:3y A<CR>G\"ap",
        initial_text: TEXT_0,
        keys: ":2y a<CR>:3y A<CR>G\"ap",
    },
    OracleCase {
        name: "line command: d jump, 5G:2d<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "5G:2d<CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: d jump ctrl o, 5G:2d<CR><C-o>ix<Esc>",
        initial_text: TEXT_0,
        keys: "5G:2d<CR><C-o>ix<Esc>",
    },
    OracleCase {
        name: "line command: shift jump, 5G:2><CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "5G:2><CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: yank no jump, gg5G:2y<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:2y<CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: move jump, gg5G:2m4<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:2m4<CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: copy jump, gg5G:2t4<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:2t4<CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: join jump, gg5G:2j<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:2j<CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: normal jump, gg5G:2norm Ax<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:2norm Ax<CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: sub jump, gg5G:2s/a/b/<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:2s/a/b/<CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: global jump, gg5G:g/seven/d<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:g/seven/d<CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: sort jump, gg5G:1,3sort<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:1,3sort<CR>''ix<Esc>",
    },
    OracleCase {
        name: "line command: dot after d, j:d<CR>.",
        initial_text: TEXT_0,
        keys: "j:d<CR>.",
    },
    OracleCase {
        name: "line command: dot after x d, x:2d<CR>j.",
        initial_text: TEXT_0,
        keys: "x:2d<CR>j.",
    },
    OracleCase {
        name: "line command: dot after move, x:2m$<CR>gg.",
        initial_text: TEXT_0,
        keys: "x:2m$<CR>gg.",
    },
    OracleCase {
        name: "line command: bar d d, :2d|d<CR>",
        initial_text: TEXT_0,
        keys: ":2d|d<CR>",
    },
    OracleCase {
        name: "line command: bar error stops, :9d|1d<CR>",
        initial_text: TEXT_0,
        keys: ":9d|1d<CR>",
    },
    OracleCase {
        name: "line command: bar second error, :1d|zzz<CR>",
        initial_text: TEXT_0,
        keys: ":1d|zzz<CR>",
    },
    OracleCase {
        name: "line command: bar y p, :2y|3d<CR>p",
        initial_text: TEXT_0,
        keys: ":2y|3d<CR>p",
    },
    OracleCase {
        name: "line command: undo of :2d|3d",
        initial_text: TEXT_0,
        keys: "5G:2d|3d<CR>u",
    },
    OracleCase {
        name: "line command: bar goto, :3|d<CR>",
        initial_text: TEXT_0,
        keys: ":3|d<CR>",
    },
    OracleCase {
        name: "line command: bar goto goto, :3|+1<CR>ix<Esc>",
        initial_text: TEXT_0,
        keys: ":3|+1<CR>ix<Esc>",
    },
    OracleCase {
        name: "line command: atcolon, 2G:d<CR>@:",
        initial_text: TEXT_0,
        keys: "2G:d<CR>@:",
    },
    OracleCase {
        name: "line command: atcolon count, 2G:d<CR>2@:",
        initial_text: TEXT_0,
        keys: "2G:d<CR>2@:",
    },
    OracleCase {
        name: "line command: atat, 2G:d<CR>@:@@",
        initial_text: TEXT_0,
        keys: "2G:d<CR>@:@@",
    },
    OracleCase {
        name: "line command: atcolon range, 2G:.,+1>><CR>3j@:",
        initial_text: TEXT_0,
        keys: "2G:.,+1>><CR>3j@:",
    },
    OracleCase {
        name: "line command: atcolon goto, 2G:+2<CR>@:ix<Esc>",
        initial_text: TEXT_0,
        keys: "2G:+2<CR>@:ix<Esc>",
    },
    OracleCase {
        name: "line command: macro with ex, qa:d<CR>jq@a",
        initial_text: TEXT_0,
        keys: "qa:d<CR>jq@a",
    },
    OracleCase {
        name: "line command: macro stops, qa:9,10d<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:9,10d<CR>xq2G@a",
    },
    OracleCase {
        name: "line command: m into itself, qa:2,4m3<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:2,4m3<CR>xq2G@a",
    },
    OracleCase {
        name: "line command: m bad dest, qa:2m99<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:2m99<CR>xq2G@a",
    },
    OracleCase {
        name: "line command: y zero count, qa:y 0<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:y 0<CR>xq2G@a",
    },
    OracleCase {
        name: "line command: d bang, qa:d!<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:d!<CR>xq2G@a",
    },
    OracleCase {
        name: "line command: move no address, qa:m<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:m<CR>xq2G@a",
    },
    OracleCase {
        name: "line command: join last, qaG:j<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qaG:j<CR>xq2G@a",
    },
    OracleCase {
        name: "line command: mark d, 3Gma6Gmb:2,4d<CR>'bix<Esc>",
        initial_text: TEXT_0,
        keys: "3Gma6Gmb:2,4d<CR>'bix<Esc>",
    },
    OracleCase {
        name: "line command: mark d lost, 3Gma:2,4d<CR>'aix<Esc>",
        initial_text: TEXT_0,
        keys: "3Gma:2,4d<CR>'aix<Esc>",
    },
    OracleCase {
        name: "line command: mark m, 3Gma:3m$<CR>gg'aix<Esc>",
        initial_text: TEXT_0,
        keys: "3Gma:3m$<CR>gg'aix<Esc>",
    },
    OracleCase {
        name: "line command: mark m others, 5Gma:2m6<CR>gg'aix<Esc>",
        initial_text: TEXT_0,
        keys: "5Gma:2m6<CR>gg'aix<Esc>",
    },
    OracleCase {
        name: "line command: mark m up, 5Gma:6m1<CR>gg'aix<Esc>",
        initial_text: TEXT_0,
        keys: "5Gma:6m1<CR>gg'aix<Esc>",
    },
    OracleCase {
        name: "line command: mark m moved up, 6Gllma:6m1<CR>gg`aix<Esc>",
        initial_text: TEXT_0,
        keys: "6Gllma:6m1<CR>gg`aix<Esc>",
    },
    OracleCase {
        name: "line command: mark m block, 3Gma4Gmb:3,4m0<CR>gg'bix<Esc>",
        initial_text: TEXT_0,
        keys: "3Gma4Gmb:3,4m0<CR>gg'bix<Esc>",
    },
    OracleCase {
        name: "line command: undo of :3m$",
        initial_text: TEXT_0,
        keys: "3Gma:3m$<CR>ugg'aix<Esc>",
    },
    OracleCase {
        name: "line command: redo of :3m$",
        initial_text: TEXT_0,
        keys: "3Gma:3m$<CR>u<C-r>gg'aix<Esc>",
    },
    OracleCase {
        name: "line command: mark t, 5Gma:2,3t0<CR>gg'aix<Esc>",
        initial_text: TEXT_0,
        keys: "5Gma:2,3t0<CR>gg'aix<Esc>",
    },
    OracleCase {
        name: "line command: mark j, 3Gllma:2,3j<CR>gg`aix<Esc>",
        initial_text: TEXT_0,
        keys: "3Gllma:2,3j<CR>gg`aix<Esc>",
    },
    OracleCase {
        name: "line command: mark j after, 5Gma:2,3j<CR>gg'aix<Esc>",
        initial_text: TEXT_0,
        keys: "5Gma:2,3j<CR>gg'aix<Esc>",
    },
    OracleCase {
        name: "line command: mark shift, 3Gllma:2,4><CR>gg`aix<Esc>",
        initial_text: TEXT_0,
        keys: "3Gllma:2,4><CR>gg`aix<Esc>",
    },
    OracleCase {
        name: "line command: visual marks after d, jVj<Esc>gg:4d<CR>gvd",
        initial_text: TEXT_0,
        keys: "jVj<Esc>gg:4d<CR>gvd",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/d",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/d<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/alpha/d",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/d<CR>u",
    },
    OracleCase {
        name: "global: redo of :g/alpha/d",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/d<CR>u<C-r>",
    },
    OracleCase {
        name: "global: the cursor after :v/alpha/d",
        initial_text: TEXT_1,
        keys: "4Gll:v/alpha/d<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: the cursor after :g!/alpha/d",
        initial_text: TEXT_1,
        keys: "4Gll:g!/alpha/d<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g!/alpha/d",
        initial_text: TEXT_1,
        keys: "4Gll:g!/alpha/d<CR>u",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/d x",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/d x<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: redo of :g/alpha/d x",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/d x<CR>u<C-r>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/d A",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/d A<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/alpha/d A",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/d A<CR>u",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/s/a/A/g",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/s/a/A/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: the cursor after :g/a/s//x/g",
        initial_text: TEXT_1,
        keys: "4Gll:g/a/s//x/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/a/s//x/g",
        initial_text: TEXT_1,
        keys: "4Gll:g/a/s//x/g<CR>u",
    },
    OracleCase {
        name: "global: redo of :g/a/s//x/g",
        initial_text: TEXT_1,
        keys: "4Gll:g/a/s//x/g<CR>u<C-r>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/norm A;",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/norm A;<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/norm Ix",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/norm Ix<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/alpha/norm Ix",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/norm Ix<CR>u",
    },
    OracleCase {
        name: "global: the cursor after :g/^/m0",
        initial_text: TEXT_1,
        keys: "4Gll:g/^/m0<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: redo of :g/^/m0",
        initial_text: TEXT_1,
        keys: "4Gll:g/^/m0<CR>u<C-r>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/m$",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/m$<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/alpha/m$",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/m$<CR>u",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/t$",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/t$<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: the cursor after :g/beta/t.",
        initial_text: TEXT_1,
        keys: "4Gll:g/beta/t.<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/beta/t.",
        initial_text: TEXT_1,
        keys: "4Gll:g/beta/t.<CR>u",
    },
    OracleCase {
        name: "global: redo of :g/beta/t.",
        initial_text: TEXT_1,
        keys: "4Gll:g/beta/t.<CR>u<C-r>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/j",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/j<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: the cursor after :g/a/.,+1j",
        initial_text: TEXT_1,
        keys: "4Gll:g/a/.,+1j<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/a/.,+1j",
        initial_text: TEXT_1,
        keys: "4Gll:g/a/.,+1j<CR>u",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/>",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/><CR>ix<Esc>",
    },
    OracleCase {
        name: "global: redo of :g/alpha/>",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/><CR>u<C-r>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/<lt>",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/<lt><CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/alpha/<lt>",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/<lt><CR>u",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/y A",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/y A<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: the cursor after :g#alpha#d",
        initial_text: TEXT_1,
        keys: "4Gll:g#alpha#d<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g#alpha#d",
        initial_text: TEXT_1,
        keys: "4Gll:g#alpha#d<CR>u",
    },
    OracleCase {
        name: "global: redo of :g#alpha#d",
        initial_text: TEXT_1,
        keys: "4Gll:g#alpha#d<CR>u<C-r>",
    },
    OracleCase {
        name: "global: the cursor after :2,4g/alpha/d",
        initial_text: TEXT_1,
        keys: "4Gll:2,4g/alpha/d<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/+1d",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/+1d<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/alpha/+1d",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/+1d<CR>u",
    },
    OracleCase {
        name: "global: the cursor after :g/a/d|j",
        initial_text: TEXT_1,
        keys: "4Gll:g/a/d|j<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: redo of :g/a/d|j",
        initial_text: TEXT_1,
        keys: "4Gll:g/a/d|j<CR>u<C-r>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/s/zz/y/",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/s/zz/y/<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/alpha/s/zz/y/",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/s/zz/y/<CR>u",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/g/three/d",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/g/three/d<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/s/one/1/|s/three/3/",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/s/one/1/|s/three/3/<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/alpha/s/one/1/|s/three/3/",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/s/one/1/|s/three/3/<CR>u",
    },
    OracleCase {
        name: "global: redo of :g/alpha/s/one/1/|s/three/3/",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/s/one/1/|s/three/3/<CR>u<C-r>",
    },
    OracleCase {
        name: "global: the cursor after :g/beta/norm dd",
        initial_text: TEXT_1,
        keys: "4Gll:g/beta/norm dd<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: the cursor after :g/alpha/norm yyp",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/norm yyp<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: undo of :g/alpha/norm yyp",
        initial_text: TEXT_1,
        keys: "4Gll:g/alpha/norm yyp<CR>u",
    },
    OracleCase {
        name: "global: the cursor after :g/a/-1d",
        initial_text: TEXT_1,
        keys: "4Gll:g/a/-1d<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: redo of :g/a/-1d",
        initial_text: TEXT_1,
        keys: "4Gll:g/a/-1d<CR>u<C-r>",
    },
    OracleCase {
        name: "global: d x paste, :g/alpha/d x<CR>G\"xp",
        initial_text: TEXT_1,
        keys: ":g/alpha/d x<CR>G\"xp",
    },
    OracleCase {
        name: "global: yank A paste, :g/alpha/y A<CR>G\"ap",
        initial_text: TEXT_1,
        keys: ":g/alpha/y A<CR>G\"ap",
    },
    OracleCase {
        name: "global: empty pattern, /beta<CR>:g//d<CR>",
        initial_text: TEXT_1,
        keys: "/beta<CR>:g//d<CR>",
    },
    OracleCase {
        name: "global: pattern sets search, :g/beta/s/a/a/<CR>ggnix<Esc>",
        initial_text: TEXT_1,
        keys: ":g/beta/s/a/a/<CR>ggnix<Esc>",
    },
    OracleCase {
        name: "global: sub uses g pattern, :g/beta/s//B/<CR>",
        initial_text: TEXT_1,
        keys: ":g/beta/s//B/<CR>",
    },
    OracleCase {
        name: "global: no match, qa:g/zz/d<CR>xq3G@a",
        initial_text: TEXT_1,
        keys: "qa:g/zz/d<CR>xq3G@a",
    },
    OracleCase {
        name: "global: v all, qa:v/a/d<CR>xq3G@a",
        initial_text: TEXT_1,
        keys: "qa:v/a/d<CR>xq3G@a",
    },
    OracleCase {
        name: "global: error stops, :g/alpha/zzz<CR>",
        initial_text: TEXT_1,
        keys: ":g/alpha/zzz<CR>",
    },
    OracleCase {
        name: "global: error in macro, qa:g/alpha/zzz<CR>xq3G@a",
        initial_text: TEXT_1,
        keys: "qa:g/alpha/zzz<CR>xq3G@a",
    },
    OracleCase {
        name: "global: nested range, :g/alpha/1,2g/a/d<CR>",
        initial_text: TEXT_1,
        keys: ":g/alpha/1,2g/a/d<CR>",
    },
    OracleCase {
        name: "global: g missing, qa:g<CR>xq3G@a",
        initial_text: TEXT_1,
        keys: "qa:g<CR>xq3G@a",
    },
    OracleCase {
        name: "global: dot after g norm, :g/alpha/norm A;<CR>G.",
        initial_text: TEXT_1,
        keys: ":g/alpha/norm A;<CR>G.",
    },
    OracleCase {
        name: "global: jump after g, gg5G:g/delta/d<CR><C-o>ix<Esc>",
        initial_text: TEXT_1,
        keys: "gg5G:g/delta/d<CR><C-o>ix<Esc>",
    },
    OracleCase {
        name: "global: jump after g quote, gg4G:g/beta/norm Ax<CR>''ix<Esc>",
        initial_text: TEXT_1,
        keys: "gg4G:g/beta/norm Ax<CR>''ix<Esc>",
    },
    OracleCase {
        name: "global: mark adjust, 4Gma:g/alpha/d<CR>'aix<Esc>",
        initial_text: TEXT_1,
        keys: "4Gma:g/alpha/d<CR>'aix<Esc>",
    },
    OracleCase {
        name: "global: atcolon g, :g/alpha/norm A!<CR>@:",
        initial_text: TEXT_1,
        keys: ":g/alpha/norm A!<CR>@:",
    },
    OracleCase {
        name: "global: g in macro, qa:g/alpha/norm A!<CR>jq@a",
        initial_text: TEXT_1,
        keys: "qa:g/alpha/norm A!<CR>jq@a",
    },
    OracleCase {
        name: "global: g with marks cmd, :g/beta/norm ma<CR>gg'aix<Esc>",
        initial_text: TEXT_1,
        keys: ":g/beta/norm ma<CR>gg'aix<Esc>",
    },
    OracleCase {
        name: "global: g norm insert lines, :g/alpha/norm onew<CR>",
        initial_text: TEXT_1,
        keys: ":g/alpha/norm onew<CR>",
    },
    OracleCase {
        name: "global: g delete following, :g/alpha/.,+1d<CR>",
        initial_text: TEXT_1,
        keys: ":g/alpha/.,+1d<CR>",
    },
    OracleCase {
        name: "global: g move next, :g/alpha/m+1<CR>",
        initial_text: TEXT_1,
        keys: ":g/alpha/m+1<CR>",
    },
    OracleCase {
        name: "global: g copy, :g/alpha/copy 0<CR>",
        initial_text: TEXT_1,
        keys: ":g/alpha/copy 0<CR>",
    },
    OracleCase {
        name: "global: g bare range, :g/alpha/3<CR>ix<Esc>",
        initial_text: TEXT_1,
        keys: ":g/alpha/3<CR>ix<Esc>",
    },
    OracleCase {
        name: "global: g substitute newline, :g/alpha/s/$/\\r/<CR>",
        initial_text: TEXT_1,
        keys: ":g/alpha/s/$/\\r/<CR>",
    },
    OracleCase {
        name: "global: g join newline, :g/alpha/s/\\n/ /<CR>",
        initial_text: TEXT_1,
        keys: ":g/alpha/s/\\n/ /<CR>",
    },
    OracleCase {
        name: "ex command: the cursor after :norm x",
        initial_text: TEXT_2,
        keys: "2Gll:norm x<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :norm x",
        initial_text: TEXT_2,
        keys: "2Gll:norm x<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :norm x",
        initial_text: TEXT_2,
        keys: "2Gll:norm x<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :norm Ax",
        initial_text: TEXT_2,
        keys: "2Gll:norm Ax<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :%norm x",
        initial_text: TEXT_2,
        keys: "2Gll:%norm x<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :%norm x",
        initial_text: TEXT_2,
        keys: "2Gll:%norm x<CR>u",
    },
    OracleCase {
        name: "ex command: the cursor after :%norm ox",
        initial_text: TEXT_2,
        keys: "2Gll:%norm ox<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :%norm ox",
        initial_text: TEXT_2,
        keys: "2Gll:%norm ox<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :%norm dd",
        initial_text: TEXT_2,
        keys: "2Gll:%norm dd<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :%norm dd",
        initial_text: TEXT_2,
        keys: "2Gll:%norm dd<CR>u",
    },
    OracleCase {
        name: "ex command: the cursor after :1,3norm Ax",
        initial_text: TEXT_2,
        keys: "2Gll:1,3norm Ax<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :norm! dd",
        initial_text: TEXT_2,
        keys: "2Gll:norm! dd<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :norm! dd",
        initial_text: TEXT_2,
        keys: "2Gll:norm! dd<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :norm! dd",
        initial_text: TEXT_2,
        keys: "2Gll:norm! dd<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :norm d",
        initial_text: TEXT_2,
        keys: "2Gll:norm d<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :norm i",
        initial_text: TEXT_2,
        keys: "2Gll:norm i<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :norm i",
        initial_text: TEXT_2,
        keys: "2Gll:norm i<CR>u",
    },
    OracleCase {
        name: "ex command: the cursor after :norm v",
        initial_text: TEXT_2,
        keys: "2Gll:norm v<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :norm v",
        initial_text: TEXT_2,
        keys: "2Gll:norm v<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :norm :s/a/0/",
        initial_text: TEXT_2,
        keys: "2Gll:norm :s/a/0/<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :norm :s/a/0/",
        initial_text: TEXT_2,
        keys: "2Gll:norm :s/a/0/<CR>u",
    },
    OracleCase {
        name: "ex command: the cursor after :norm :s/a/0/<C-v>",
        initial_text: TEXT_2,
        keys: "2Gll:norm :s/a/0/<C-v><CR>x<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :%norm fax",
        initial_text: TEXT_2,
        keys: "2Gll:%norm fax<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :%norm fax",
        initial_text: TEXT_2,
        keys: "2Gll:%norm fax<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :%norm fax",
        initial_text: TEXT_2,
        keys: "2Gll:%norm fax<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :%norm 2x",
        initial_text: TEXT_2,
        keys: "2Gll:%norm 2x<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :norm yyp",
        initial_text: TEXT_2,
        keys: "2Gll:norm yyp<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :norm yyp",
        initial_text: TEXT_2,
        keys: "2Gll:norm yyp<CR>u",
    },
    OracleCase {
        name: "ex command: the cursor after :4,$norm >>",
        initial_text: TEXT_2,
        keys: "2Gll:4,$norm >><CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :4,$norm >>",
        initial_text: TEXT_2,
        keys: "2Gll:4,$norm >><CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :norm Ax|y",
        initial_text: TEXT_2,
        keys: "2Gll:norm Ax|y<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :norm Ax|y",
        initial_text: TEXT_2,
        keys: "2Gll:norm Ax|y<CR>u",
    },
    OracleCase {
        name: "ex command: the cursor after :nor x",
        initial_text: TEXT_2,
        keys: "2Gll:nor x<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :norma x",
        initial_text: TEXT_2,
        keys: "2Gll:norma x<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :norma x",
        initial_text: TEXT_2,
        keys: "2Gll:norma x<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :norma x",
        initial_text: TEXT_2,
        keys: "2Gll:norma x<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :norm ma",
        initial_text: TEXT_2,
        keys: "2Gll:norm ma<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :1,5norm A.",
        initial_text: TEXT_2,
        keys: "2Gll:1,5norm A.<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :1,5norm A.",
        initial_text: TEXT_2,
        keys: "2Gll:1,5norm A.<CR>u",
    },
    OracleCase {
        name: "ex command: the cursor after :norm /alpha<C-v>",
        initial_text: TEXT_2,
        keys: "2Gll:norm /alpha<C-v><CR>x<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :norm /alpha<C-v>",
        initial_text: TEXT_2,
        keys: "2Gll:norm /alpha<C-v><CR>x<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :3norm x",
        initial_text: TEXT_2,
        keys: "2Gll:3norm x<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :3norm x",
        initial_text: TEXT_2,
        keys: "2Gll:3norm x<CR>u",
    },
    OracleCase {
        name: "ex command: the cursor after :norm ddu",
        initial_text: TEXT_2,
        keys: "2Gll:norm ddu<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :%norm J",
        initial_text: TEXT_2,
        keys: "2Gll:%norm J<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :%norm J",
        initial_text: TEXT_2,
        keys: "2Gll:%norm J<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :%norm J",
        initial_text: TEXT_2,
        keys: "2Gll:%norm J<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: norm range past, qa:2,9norm x<CR>xq2G@a",
        initial_text: TEXT_2,
        keys: "qa:2,9norm x<CR>xq2G@a",
    },
    OracleCase {
        name: "ex command: norm no arg, qa:norm<CR>xq2G@a",
        initial_text: TEXT_2,
        keys: "qa:norm<CR>xq2G@a",
    },
    OracleCase {
        name: "ex command: norm in macro, qa:norm Ax<CR>jq2@a",
        initial_text: TEXT_2,
        keys: "qa:norm Ax<CR>jq2@a",
    },
    OracleCase {
        name: "ex command: at in norm, qaA!<Esc>q:%norm @a<CR>",
        initial_text: TEXT_2,
        keys: "qaA!<Esc>q:%norm @a<CR>",
    },
    OracleCase {
        name: "ex command: norm calls norm macro, qa:norm Ay<C-v><CR>q:%norm @a<CR>",
        initial_text: TEXT_2,
        keys: "qa:norm Ay<C-v><CR>q:%norm @a<CR>",
    },
    OracleCase {
        name: "ex command: dot after norm, 2G:norm Ax<CR>G.",
        initial_text: TEXT_2,
        keys: "2G:norm Ax<CR>G.",
    },
    OracleCase {
        name: "ex command: dot after norm x, 2G:norm x<CR>4G.",
        initial_text: TEXT_2,
        keys: "2G:norm x<CR>4G.",
    },
    OracleCase {
        name: "ex command: dot after norm unfinished, 2G:norm Ox<CR>5G.",
        initial_text: TEXT_2,
        keys: "2G:norm Ox<CR>5G.",
    },
    OracleCase {
        name: "ex command: norm failing aborts line, qa:%norm fax0rZ<CR>q",
        initial_text: TEXT_2,
        keys: "qa:%norm fax0rZ<CR>q",
    },
    OracleCase {
        name: "ex command: norm undo one step, j:%norm Ax<CR>u",
        initial_text: TEXT_2,
        keys: "j:%norm Ax<CR>u",
    },
    OracleCase {
        name: "ex command: norm leading space, j:norm  x<CR>",
        initial_text: TEXT_2,
        keys: "j:norm  x<CR>",
    },
    OracleCase {
        name: "ex command: norm register, j:norm \"ayy<CR>G\"ap",
        initial_text: TEXT_2,
        keys: "j:norm \"ayy<CR>G\"ap",
    },
    OracleCase {
        name: "ex command: norm count, j:norm 3l<CR>x",
        initial_text: TEXT_2,
        keys: "j:norm 3l<CR>x",
    },
    OracleCase {
        name: "ex command: norm column, 2Gll:norm x<CR>",
        initial_text: TEXT_2,
        keys: "2Gll:norm x<CR>",
    },
    OracleCase {
        name: "ex command: norm range column, 2Gll:1,2norm x<CR>",
        initial_text: TEXT_2,
        keys: "2Gll:1,2norm x<CR>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort",
        initial_text: TEXT_3,
        keys: "6Gll:sort<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort!",
        initial_text: TEXT_3,
        keys: "6Gll:sort!<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :sort!",
        initial_text: TEXT_3,
        keys: "6Gll:sort!<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :sort!",
        initial_text: TEXT_3,
        keys: "6Gll:sort!<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :%sort",
        initial_text: TEXT_3,
        keys: "6Gll:%sort<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :%sort",
        initial_text: TEXT_3,
        keys: "6Gll:%sort<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :2,4sort",
        initial_text: TEXT_3,
        keys: "6Gll:2,4sort<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :2,4sort",
        initial_text: TEXT_3,
        keys: "6Gll:2,4sort<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :2,4sort",
        initial_text: TEXT_3,
        keys: "6Gll:2,4sort<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort i",
        initial_text: TEXT_3,
        keys: "6Gll:sort i<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort u",
        initial_text: TEXT_3,
        keys: "6Gll:sort u<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :sort u",
        initial_text: TEXT_3,
        keys: "6Gll:sort u<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :sort u",
        initial_text: TEXT_3,
        keys: "6Gll:sort u<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort n",
        initial_text: TEXT_3,
        keys: "6Gll:sort n<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort! n",
        initial_text: TEXT_3,
        keys: "6Gll:sort! n<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :sort! n",
        initial_text: TEXT_3,
        keys: "6Gll:sort! n<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :sort! n",
        initial_text: TEXT_3,
        keys: "6Gll:sort! n<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort x",
        initial_text: TEXT_3,
        keys: "6Gll:sort x<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :sort x",
        initial_text: TEXT_3,
        keys: "6Gll:sort x<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort o",
        initial_text: TEXT_3,
        keys: "6Gll:sort o<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :sort o",
        initial_text: TEXT_3,
        keys: "6Gll:sort o<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :sort o",
        initial_text: TEXT_3,
        keys: "6Gll:sort o<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort b",
        initial_text: TEXT_3,
        keys: "6Gll:sort b<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort f",
        initial_text: TEXT_3,
        keys: "6Gll:sort f<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :sort f",
        initial_text: TEXT_3,
        keys: "6Gll:sort f<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :sort f",
        initial_text: TEXT_3,
        keys: "6Gll:sort f<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: '[ and '] after :sort f",
        initial_text: TEXT_3,
        keys: "6Gll:sort f<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort /a/",
        initial_text: TEXT_3,
        keys: "6Gll:sort /a/<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort /a/ r",
        initial_text: TEXT_3,
        keys: "6Gll:sort /a/ r<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :sort /a/ r",
        initial_text: TEXT_3,
        keys: "6Gll:sort /a/ r<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :sort /a/ r",
        initial_text: TEXT_3,
        keys: "6Gll:sort /a/ r<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort r /a/",
        initial_text: TEXT_3,
        keys: "6Gll:sort r /a/<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :sort r /a/",
        initial_text: TEXT_3,
        keys: "6Gll:sort r /a/<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort ir /A./",
        initial_text: TEXT_3,
        keys: "6Gll:sort ir /A./<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :sort ir /A./",
        initial_text: TEXT_3,
        keys: "6Gll:sort ir /A./<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :sort ir /A./",
        initial_text: TEXT_3,
        keys: "6Gll:sort ir /A./<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort u i",
        initial_text: TEXT_3,
        keys: "6Gll:sort u i<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sor",
        initial_text: TEXT_3,
        keys: "6Gll:sor<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :sor",
        initial_text: TEXT_3,
        keys: "6Gll:sor<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :sor",
        initial_text: TEXT_3,
        keys: "6Gll:sor<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: '[ and '] after :sor",
        initial_text: TEXT_3,
        keys: "6Gll:sor<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort /zzz/",
        initial_text: TEXT_3,
        keys: "6Gll:sort /zzz/<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :sort /\\d\\+/ n",
        initial_text: TEXT_3,
        keys: "6Gll:sort /\\d\\+/ n<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :sort /\\d\\+/ n",
        initial_text: TEXT_3,
        keys: "6Gll:sort /\\d\\+/ n<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :sort /\\d\\+/ n",
        initial_text: TEXT_3,
        keys: "6Gll:sort /\\d\\+/ n<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: sort cursor inside, 3Gll:2,4sort<CR>u",
        initial_text: TEXT_4,
        keys: "3Gll:2,4sort<CR>u",
    },
    OracleCase {
        name: "ex command: sort cursor above, 1Gll:2,4sort<CR>u",
        initial_text: TEXT_5,
        keys: "1Gll:2,4sort<CR>u",
    },
    OracleCase {
        name: "ex command: sort cursor below, 4Gll:1,2sort<CR>u",
        initial_text: TEXT_5,
        keys: "4Gll:1,2sort<CR>u",
    },
    OracleCase {
        name: "ex command: sort cursor far, 5Gll:1,2sort<CR>u",
        initial_text: TEXT_6,
        keys: "5Gll:1,2sort<CR>u",
    },
    OracleCase {
        name: "ex command: sort search pattern, /a<CR>:sort //<CR>",
        initial_text: TEXT_7,
        keys: "/a<CR>:sort //<CR>",
    },
    OracleCase {
        name: "ex command: sort bad, qa:sort q<CR>xq2G@a",
        initial_text: TEXT_2,
        keys: "qa:sort q<CR>xq2G@a",
    },
    OracleCase {
        name: "ex command: sort unclosed, qa:sort /x<CR>xq2G@a",
        initial_text: TEXT_2,
        keys: "qa:sort /x<CR>xq2G@a",
    },
    OracleCase {
        name: "ex command: sort two numbers, qa:sort nx<CR>xq2G@a",
        initial_text: TEXT_2,
        keys: "qa:sort nx<CR>xq2G@a",
    },
    OracleCase {
        name: "ex command: sort bar, j:sort|d<CR>",
        initial_text: TEXT_2,
        keys: "j:sort|d<CR>",
    },
    OracleCase {
        name: "ex command: the cursor after :r src/vim_oracle/fixtures/read_lines.txt",
        initial_text: TEXT_2,
        keys: "2Gll:r src/vim_oracle/fixtures/read_lines.txt<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :r src/vim_oracle/fixtures/read_lines.txt",
        initial_text: TEXT_2,
        keys: "2Gll:r src/vim_oracle/fixtures/read_lines.txt<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :r src/vim_oracle/fixtures/read_lines.txt",
        initial_text: TEXT_2,
        keys: "2Gll:r src/vim_oracle/fixtures/read_lines.txt<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :0r src/vim_oracle/fixtures/read_lines.txt",
        initial_text: TEXT_2,
        keys: "2Gll:0r src/vim_oracle/fixtures/read_lines.txt<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :$r src/vim_oracle/fixtures/read_lines.txt",
        initial_text: TEXT_2,
        keys: "2Gll:$r src/vim_oracle/fixtures/read_lines.txt<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :$r src/vim_oracle/fixtures/read_lines.txt",
        initial_text: TEXT_2,
        keys: "2Gll:$r src/vim_oracle/fixtures/read_lines.txt<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :$r src/vim_oracle/fixtures/read_lines.txt",
        initial_text: TEXT_2,
        keys: "2Gll:$r src/vim_oracle/fixtures/read_lines.txt<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: '[ and '] after :$r src/vim_oracle/fixtures/read_lines.txt",
        initial_text: TEXT_2,
        keys: "2Gll:$r src/vim_oracle/fixtures/read_lines.txt<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :2r src/vim_oracle/fixtures/read_lines.txt",
        initial_text: TEXT_2,
        keys: "2Gll:2r src/vim_oracle/fixtures/read_lines.txt<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :r src/vim_oracle/fixtures/read_empty.txt",
        initial_text: TEXT_2,
        keys: "2Gll:r src/vim_oracle/fixtures/read_empty.txt<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :r src/vim_oracle/fixtures/read_empty.txt",
        initial_text: TEXT_2,
        keys: "2Gll:r src/vim_oracle/fixtures/read_empty.txt<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :r src/vim_oracle/fixtures/read_empty.txt",
        initial_text: TEXT_2,
        keys: "2Gll:r src/vim_oracle/fixtures/read_empty.txt<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :r src/vim_oracle/fixtures/read_no_eol.txt",
        initial_text: TEXT_2,
        keys: "2Gll:r src/vim_oracle/fixtures/read_no_eol.txt<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :r src/vim_oracle/fixtures/read_no_eol.txt",
        initial_text: TEXT_2,
        keys: "2Gll:r src/vim_oracle/fixtures/read_no_eol.txt<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :r !printf 'p\\n  q\\n'",
        initial_text: TEXT_2,
        keys: "2Gll:r !printf 'p\\n  q\\n'<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :r !printf 'p\\n  q\\n'",
        initial_text: TEXT_2,
        keys: "2Gll:r !printf 'p\\n  q\\n'<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :r !printf 'p\\n  q\\n'",
        initial_text: TEXT_2,
        keys: "2Gll:r !printf 'p\\n  q\\n'<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :0r !printf 'p\\n'",
        initial_text: TEXT_2,
        keys: "2Gll:0r !printf 'p\\n'<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :r!printf p",
        initial_text: TEXT_2,
        keys: "2Gll:r!printf p<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :r!printf p",
        initial_text: TEXT_2,
        keys: "2Gll:r!printf p<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :r!printf p",
        initial_text: TEXT_2,
        keys: "2Gll:r!printf p<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: '[ and '] after :r!printf p",
        initial_text: TEXT_2,
        keys: "2Gll:r!printf p<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :r !false",
        initial_text: TEXT_2,
        keys: "2Gll:r !false<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :r !true",
        initial_text: TEXT_2,
        keys: "2Gll:r !true<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :r !true",
        initial_text: TEXT_2,
        keys: "2Gll:r !true<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :r !true",
        initial_text: TEXT_2,
        keys: "2Gll:r !true<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: r missing, qa:r /nope/nothing<CR>xq2G@a",
        initial_text: TEXT_2,
        keys: "qa:r /nope/nothing<CR>xq2G@a",
    },
    OracleCase {
        name: "ex command: r bar, j:r src/vim_oracle/fixtures/read_lines.txt|d<CR>",
        initial_text: TEXT_2,
        keys: "j:r src/vim_oracle/fixtures/read_lines.txt|d<CR>",
    },
    OracleCase {
        name: "ex command: r past, qa:99r src/vim_oracle/fixtures/read_lines.txt<CR>xq2G@a",
        initial_text: TEXT_2,
        keys: "qa:99r src/vim_oracle/fixtures/read_lines.txt<CR>xq2G@a",
    },
    OracleCase {
        name: "ex command: r empty buffer, :r src/vim_oracle/fixtures/read_lines.txt<CR>ix<Esc>",
        initial_text: TEXT_8,
        keys: ":r src/vim_oracle/fixtures/read_lines.txt<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :%!sort",
        initial_text: TEXT_2,
        keys: "2Gll:%!sort<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :%!sort",
        initial_text: TEXT_2,
        keys: "2Gll:%!sort<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :2,4!sort",
        initial_text: TEXT_2,
        keys: "2Gll:2,4!sort<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :2,4!sort",
        initial_text: TEXT_2,
        keys: "2Gll:2,4!sort<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :2,4!sort",
        initial_text: TEXT_2,
        keys: "2Gll:2,4!sort<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :2!tr a-z A-Z",
        initial_text: TEXT_2,
        keys: "2Gll:2!tr a-z A-Z<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :%!wc -l",
        initial_text: TEXT_2,
        keys: "2Gll:%!wc -l<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :%!wc -l",
        initial_text: TEXT_2,
        keys: "2Gll:%!wc -l<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :%!wc -l",
        initial_text: TEXT_2,
        keys: "2Gll:%!wc -l<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: '[ and '] after :%!wc -l",
        initial_text: TEXT_2,
        keys: "2Gll:%!wc -l<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :%!cat",
        initial_text: TEXT_2,
        keys: "2Gll:%!cat<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :2,3!false",
        initial_text: TEXT_2,
        keys: "2Gll:2,3!false<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :2,3!false",
        initial_text: TEXT_2,
        keys: "2Gll:2,3!false<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :2,3!false",
        initial_text: TEXT_2,
        keys: "2Gll:2,3!false<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :%!printf 'z\\ny\\n'",
        initial_text: TEXT_2,
        keys: "2Gll:%!printf 'z\\ny\\n'<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :%!printf 'z\\ny\\n'",
        initial_text: TEXT_2,
        keys: "2Gll:%!printf 'z\\ny\\n'<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: the cursor after :%!true",
        initial_text: TEXT_2,
        keys: "2Gll:%!true<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :%!true",
        initial_text: TEXT_2,
        keys: "2Gll:%!true<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :%!true",
        initial_text: TEXT_2,
        keys: "2Gll:%!true<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :1,2!cat; echo err >&2",
        initial_text: TEXT_2,
        keys: "2Gll:1,2!cat; echo err >&2<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :2,3!sort -r",
        initial_text: TEXT_2,
        keys: "2Gll:2,3!sort -r<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :2,3!sort -r",
        initial_text: TEXT_2,
        keys: "2Gll:2,3!sort -r<CR>u",
    },
    OracleCase {
        name: "ex command: redo of :2,3!sort -r",
        initial_text: TEXT_2,
        keys: "2Gll:2,3!sort -r<CR>u<C-r>",
    },
    OracleCase {
        name: "ex command: '[ and '] after :2,3!sort -r",
        initial_text: TEXT_2,
        keys: "2Gll:2,3!sort -r<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :%!head -n 1",
        initial_text: TEXT_2,
        keys: "2Gll:%!head -n 1<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :.!tr a-z A-Z",
        initial_text: TEXT_2,
        keys: "2Gll:.!tr a-z A-Z<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: undo of :.!tr a-z A-Z",
        initial_text: TEXT_2,
        keys: "2Gll:.!tr a-z A-Z<CR>u",
    },
    OracleCase {
        name: "ex command: '[ and '] after :.!tr a-z A-Z",
        initial_text: TEXT_2,
        keys: "2Gll:.!tr a-z A-Z<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "ex command: the cursor after :.,+2!cat -n",
        initial_text: TEXT_2,
        keys: "2Gll:.,+2!cat -n<CR>ix<Esc>",
    },
    OracleCase {
        name: "ex command: redo of :.,+2!cat -n",
        initial_text: TEXT_2,
        keys: "2Gll:.,+2!cat -n<CR>u<C-r>",
    },
];
