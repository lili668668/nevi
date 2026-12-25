use super::OracleCase;

const TEXT_0: &str = "  one\ntwo alpha\n\n    three\nfour beta\n  five\nsix alpha\nseven\n";
const TEXT_1: &str = "a a\na a\na a\na a\n";
const TEXT_2: &str = "1\n2\n3\n4\n";
const TEXT_3: &str = "one\ntwo\nthree\nfour\n";
const TEXT_4: &str = "a a a\na a a\na a a\n";
const TEXT_5: &str = "1\n2\n3\n4\n5\n";
const TEXT_6: &str = "a a\na a\na a\n";
const TEXT_7: &str = "abc\ndef\nghi\n";
const TEXT_8: &str = "a a a\na a a\na a a\na a a\n";
const TEXT_9: &str = "1\n2\n3\n4\n5\n6\n";
const TEXT_10: &str = "a a\nx\nx\n";
const TEXT_11: &str = "a a\nx\na a\na a\n";
const TEXT_12: &str = "a a\na a\n";
const TEXT_13: &str = "  a a\n  a a\n  a a\n  a a\n";

/// Ranges: where each address leads, `{n}:`, and `:` in Visual mode.
pub(super) const EX_RANGE_CASES: &[OracleCase] = &[
    OracleCase {
        name: "range: 3Gll:5<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:5<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:$<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:$<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:+2<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:+2<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:-<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:-<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:.+1<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:.+1<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:0<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:0<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:99<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:99<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:$+1<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:$+1<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:2,4<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:2,4<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:4,2<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:4,2<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:,<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:,<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:;<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:;<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:2,<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:2,<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:,6<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:,6<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:1,2,3,5<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:1,2,3,5<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:2;+3<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:2;+3<CR>x",
    },
    OracleCase {
        name: "range: 3Gll: : 5<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll: : 5<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:5 2<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:5 2<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:.++<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:.++<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:-9<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:-9<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:/beta/<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:/beta/<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:?alpha?<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:?alpha?<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:/alpha/+1<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:/alpha/+1<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:/alpha//alpha/<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:/alpha//alpha/<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:%<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:%<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:*<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:*<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:zz<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:zz<CR>x",
    },
    OracleCase {
        name: "range: 3Gll:5foo<CR>x",
        initial_text: TEXT_0,
        keys: "3Gll:5foo<CR>x",
    },
    OracleCase {
        name: "range: bare mark, 3Gmagg:'a<CR>x",
        initial_text: TEXT_0,
        keys: "3Gmagg:'a<CR>x",
    },
    OracleCase {
        name: "range: bare unset mark, j:'z<CR>x",
        initial_text: TEXT_0,
        keys: "j:'z<CR>x",
    },
    OracleCase {
        name: "range: bare visual, 2GVj<Esc>gg:'<lt>,'><CR>x",
        initial_text: TEXT_0,
        keys: "2GVj<Esc>gg:'<lt>,'><CR>x",
    },
    OracleCase {
        name: "range: bare jump list, 3Gll:6<CR><C-o>x",
        initial_text: TEXT_0,
        keys: "3Gll:6<CR><C-o>x",
    },
    OracleCase {
        name: "range: bare quote after, 3Gll:6<CR>''x",
        initial_text: TEXT_0,
        keys: "3Gll:6<CR>''x",
    },
    OracleCase {
        name: "range: search sets pattern, gg:/alpha/<CR>ggnx",
        initial_text: TEXT_0,
        keys: "gg:/alpha/<CR>ggnx",
    },
    OracleCase {
        name: "range: search missing, j:/zzz/<CR>x",
        initial_text: TEXT_0,
        keys: "j:/zzz/<CR>x",
    },
    OracleCase {
        name: "range: count colon, 2G3:d<CR>",
        initial_text: TEXT_0,
        keys: "2G3:d<CR>",
    },
    OracleCase {
        name: "range: count colon one, 2G1:d<CR>",
        initial_text: TEXT_0,
        keys: "2G1:d<CR>",
    },
    OracleCase {
        name: "range: count colon bare, 2G3:<CR>x",
        initial_text: TEXT_0,
        keys: "2G3:<CR>x",
    },
    OracleCase {
        name: "range: count colon past end, G3:<CR>x",
        initial_text: TEXT_0,
        keys: "G3:<CR>x",
    },
    OracleCase {
        name: "range: leaving the prompt of llvj:<Esc>x",
        initial_text: TEXT_0,
        keys: "llvj:<Esc>x",
    },
    OracleCase {
        name: "range: visual colon ctrl c, llvj:<C-c>x",
        initial_text: TEXT_0,
        keys: "llvj:<C-c>x",
    },
    OracleCase {
        name: "range: visual colon backspace, llVj:<BS><BS><BS><BS><BS><BS><BS><BS>x",
        initial_text: TEXT_0,
        keys: "llVj:<BS><BS><BS><BS><BS><BS><BS><BS>x",
    },
    OracleCase {
        name: "range: visual colon gv, lvj:<Esc>gvd",
        initial_text: TEXT_0,
        keys: "lvj:<Esc>gvd",
    },
    OracleCase {
        name: "range: visual colon s, jvj:s/a/X/<CR>",
        initial_text: TEXT_0,
        keys: "jvj:s/a/X/<CR>",
    },
    OracleCase {
        name: "range: visual block colon, j<C-v>jjl:s/o/X/<CR>",
        initial_text: TEXT_0,
        keys: "j<C-v>jjl:s/o/X/<CR>",
    },
    OracleCase {
        name: "range: visual colon goto, llVj:<CR>x",
        initial_text: TEXT_0,
        keys: "llVj:<CR>x",
    },
    OracleCase {
        name: "range: visual colon reversed, 5Glvkk:d<CR>",
        initial_text: TEXT_0,
        keys: "5Glvkk:d<CR>",
    },
    OracleCase {
        name: "range: ex d zero, j:0d<CR>",
        initial_text: TEXT_0,
        keys: "j:0d<CR>",
    },
    OracleCase {
        name: "range: ex d zero two, 3G:0,2d<CR>",
        initial_text: TEXT_0,
        keys: "3G:0,2d<CR>",
    },
    OracleCase {
        name: "range: ex d past, j:9d<CR>x",
        initial_text: TEXT_0,
        keys: "j:9d<CR>x",
    },
    OracleCase {
        name: "range: ex d past big, j:99d<CR>x",
        initial_text: TEXT_0,
        keys: "j:99d<CR>x",
    },
    OracleCase {
        name: "range: ex d minus, j:-9d<CR>x",
        initial_text: TEXT_0,
        keys: "j:-9d<CR>x",
    },
    OracleCase {
        name: "range: ex d dot num, :.3d<CR>",
        initial_text: TEXT_0,
        keys: ":.3d<CR>",
    },
    OracleCase {
        name: "range: ex d space, j:2 3d<CR>",
        initial_text: TEXT_0,
        keys: "j:2 3d<CR>",
    },
    OracleCase {
        name: "range: ex d all, :%d<CR>",
        initial_text: TEXT_0,
        keys: ":%d<CR>",
    },
    OracleCase {
        name: "range: ex d colons, j:::2d<CR>",
        initial_text: TEXT_0,
        keys: "j:::2d<CR>",
    },
    OracleCase {
        name: "range: ex d comma, 3G:5,d<CR>",
        initial_text: TEXT_0,
        keys: "3G:5,d<CR>",
    },
    OracleCase {
        name: "range: ex d semi, 3G:;5d<CR>",
        initial_text: TEXT_0,
        keys: "3G:;5d<CR>",
    },
    OracleCase {
        name: "range: ex quit bang trailing, j:q!x<CR>x",
        initial_text: TEXT_0,
        keys: "j:q!x<CR>x",
    },
    OracleCase {
        name: "range: ex noh range, j:5noh<CR>x",
        initial_text: TEXT_0,
        keys: "j:5noh<CR>x",
    },
    OracleCase {
        name: "range: ex bad command after range, j:5foo<CR>x",
        initial_text: TEXT_0,
        keys: "j:5foo<CR>x",
    },
    OracleCase {
        name: "range: ex semicolon search, gg:/alpha/;+1d<CR>",
        initial_text: TEXT_0,
        keys: "gg:/alpha/;+1d<CR>",
    },
    OracleCase {
        name: "range: ex two searches, gg:/two/,/beta/d<CR>",
        initial_text: TEXT_0,
        keys: "gg:/two/,/beta/d<CR>",
    },
    OracleCase {
        name: "range: ex mark range, 2Gma5Gmbgg:'a,'bd<CR>",
        initial_text: TEXT_0,
        keys: "2Gma5Gmbgg:'a,'bd<CR>",
    },
    OracleCase {
        name: "range: ex range in macro stops, qa:9d<CR>xq3G@a",
        initial_text: TEXT_0,
        keys: "qa:9d<CR>xq3G@a",
    },
    OracleCase {
        name: "range: ex unset mark in macro, qa:'z<CR>xq3G@a",
        initial_text: TEXT_0,
        keys: "qa:'z<CR>xq3G@a",
    },
    OracleCase {
        name: "range: ex missing pattern in macro, qa:/zzz/<CR>xq3G@a",
        initial_text: TEXT_0,
        keys: "qa:/zzz/<CR>xq3G@a",
    },
    OracleCase {
        name: "range: ex good range in macro, qa:+1<CR>xq3G@a",
        initial_text: TEXT_0,
        keys: "qa:+1<CR>xq3G@a",
    },
    OracleCase {
        name: "range: ex goto same line in macro, qa:3<CR>xq3G@a",
        initial_text: TEXT_0,
        keys: "qa:3<CR>xq3G@a",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise, :s/a/b/<CR>jVj@:",
        initial_text: TEXT_1,
        keys: ":s/a/b/<CR>jVj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon charwise, :s/a/b/<CR>jvj@:",
        initial_text: TEXT_1,
        keys: ":s/a/b/<CR>jvj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon block, :s/a/b/<CR>j<C-v>j@:",
        initial_text: TEXT_1,
        keys: ":s/a/b/<CR>j<C-v>j@:",
    },
    OracleCase {
        name: "colon from Visual mode: at at linewise, :s/a/b/<CR>@:jVj@@",
        initial_text: TEXT_1,
        keys: ":s/a/b/<CR>@:jVj@@",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise with range, :1s/a/b/<CR>jVj@:",
        initial_text: TEXT_1,
        keys: ":1s/a/b/<CR>jVj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise with visual range, V:s/a/b/<CR>jjVj@:",
        initial_text: TEXT_1,
        keys: "V:s/a/b/<CR>jjVj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise goto, :1<CR>jVj@:",
        initial_text: TEXT_2,
        keys: ":1<CR>jVj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon charwise goto, :2<CR>ggwvl@:",
        initial_text: TEXT_3,
        keys: ":2<CR>ggwvl@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon count, :s/a/b/<CR>jVj2@:",
        initial_text: TEXT_4,
        keys: ":s/a/b/<CR>jVj2@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise delete, :d<CR>jVj@:",
        initial_text: TEXT_5,
        keys: ":d<CR>jVj@:",
    },
    OracleCase {
        name: "colon from Visual mode: undo of :s/a/b/",
        initial_text: TEXT_6,
        keys: ":s/a/b/<CR>jVj@:u",
    },
    OracleCase {
        name: "colon from Visual mode: ampersand visual, :s/a/b/<CR>jVj:&<CR>",
        initial_text: TEXT_6,
        keys: ":s/a/b/<CR>jVj:&<CR>",
    },
    OracleCase {
        name: "colon from Visual mode: ampersand visual flags, :s/a/b/<CR>jVj:&&<CR>",
        initial_text: TEXT_6,
        keys: ":s/a/b/<CR>jVj:&&<CR>",
    },
    OracleCase {
        name: "colon from Visual mode: ampersand key visual, :s/a/b/<CR>jVj&",
        initial_text: TEXT_6,
        keys: ":s/a/b/<CR>jVj&",
    },
    OracleCase {
        name: "colon from Visual mode: visual block colon, j<C-v>j:s/a/b/<CR>",
        initial_text: TEXT_1,
        keys: "j<C-v>j:s/a/b/<CR>",
    },
    OracleCase {
        name: "colon from Visual mode: visual colon escape, vj:s/a/b/<Esc>",
        initial_text: TEXT_6,
        keys: "vj:s/a/b/<Esc>",
    },
    OracleCase {
        name: "colon from Visual mode: visual colon escape gv, lvj:<Esc>gvd",
        initial_text: TEXT_7,
        keys: "lvj:<Esc>gvd",
    },
    OracleCase {
        name: "colon from Visual mode: at colon charwise count, :s/a/b/<CR>jvj2@:",
        initial_text: TEXT_8,
        keys: ":s/a/b/<CR>jvj2@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon charwise count delete, :d<CR>jvj2@:",
        initial_text: TEXT_9,
        keys: ":d<CR>jvj2@:",
    },
    OracleCase {
        name: "colon from Visual mode: at at charwise, :s/a/b/<CR>@:jvj@@",
        initial_text: TEXT_8,
        keys: ":s/a/b/<CR>@:jvj@@",
    },
    OracleCase {
        name: "colon from Visual mode: at colon charwise error, :1s/a/b/<CR>jvj@:",
        initial_text: TEXT_10,
        keys: ":1s/a/b/<CR>jvj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon charwise then colon, :s/a/b/<CR>jvj@:G@:",
        initial_text: TEXT_1,
        keys: ":s/a/b/<CR>jvj@:G@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise then at normal, :s/a/b/<CR>jV@:G@@",
        initial_text: TEXT_8,
        keys: ":s/a/b/<CR>jV@:G@@",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise error, :s/a/b/<CR>jVj@:",
        initial_text: TEXT_11,
        keys: ":s/a/b/<CR>jVj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise no previous, Vj@:",
        initial_text: TEXT_12,
        keys: "Vj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise count, :s/a/b/<CR>jV2@:",
        initial_text: TEXT_8,
        keys: ":s/a/b/<CR>jV2@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise count two lines, :s/a/b/<CR>jVj2@:",
        initial_text: TEXT_8,
        keys: ":s/a/b/<CR>jVj2@:",
    },
    OracleCase {
        name: "colon from Visual mode: undo of :s/a/b/ from :s/a/b/<CR>jvj2@:u",
        initial_text: TEXT_8,
        keys: ":s/a/b/<CR>jvj2@:u",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise undo two, :s/a/b/<CR>jVj@:uu",
        initial_text: TEXT_1,
        keys: ":s/a/b/<CR>jVj@:uu",
    },
    OracleCase {
        name: "colon from Visual mode: at at nothing before, :1<CR>wvl@@d",
        initial_text: TEXT_12,
        keys: ":1<CR>wvl@@d",
    },
    OracleCase {
        name: "colon from Visual mode: the cursor after :s/a/b/",
        initial_text: TEXT_13,
        keys: ":s/a/b/<CR>jllVj@:",
    },
    OracleCase {
        name: "colon from Visual mode: the cursor after :s/a/b/ from :s/a/b/<CR>jllvj@:",
        initial_text: TEXT_13,
        keys: ":s/a/b/<CR>jllvj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise from bottom, :s/a/b/<CR>jjVk@:",
        initial_text: TEXT_1,
        keys: ":s/a/b/<CR>jjVk@:",
    },
    OracleCase {
        name: "colon from Visual mode: typed visual then number, :1s/a/b/<CR>jVj:1s/a/b/<CR>",
        initial_text: TEXT_1,
        keys: ":1s/a/b/<CR>jVj:1s/a/b/<CR>",
    },
    OracleCase {
        name: "colon from Visual mode: typed visual then number only, jVj:1<CR>",
        initial_text: TEXT_1,
        keys: "jVj:1<CR>",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise range 4, :4s/a/b/<CR>ggjVj@:",
        initial_text: TEXT_1,
        keys: ":4s/a/b/<CR>ggjVj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise percent, :%s/a/b/<CR>ggjVj@:",
        initial_text: TEXT_1,
        keys: ":%s/a/b/<CR>ggjVj@:",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise typed visual, V:s/a/b/<CR>jjVj@:u",
        initial_text: TEXT_1,
        keys: "V:s/a/b/<CR>jjVj@:u",
    },
    OracleCase {
        name: "colon from Visual mode: typed visual percent, ggjVj:%s/a/b/<CR>",
        initial_text: TEXT_1,
        keys: "ggjVj:%s/a/b/<CR>",
    },
    OracleCase {
        name: "colon from Visual mode: at colon linewise gv, :s/a/b/<CR>jVj@:gvd",
        initial_text: TEXT_1,
        keys: ":s/a/b/<CR>jVj@:gvd",
    },
    OracleCase {
        name: "colon from Visual mode: at at after visual at, :s/a/b/<CR>jVj@:G@@",
        initial_text: TEXT_1,
        keys: ":s/a/b/<CR>jVj@:G@@",
    },
];
