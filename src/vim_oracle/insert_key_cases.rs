use super::OracleCase;

/// The keys of Insert mode (:h ins-special-keys), and `CTRL-V` in prompts.
pub(super) const INSERT_KEY_CASES: &[OracleCase] = &[
    OracleCase {
        name: "Ctrl-V with a decimal code",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-v>065z<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-V with a hex code and a count",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "3i<C-v>x41<Esc>.",
    },
    OracleCase {
        name: "Ctrl-V with a Unicode code",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "A<C-v>u20ac<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-V with a long Unicode code",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "A<C-v>U0001f600<Esc>",
    },
    OracleCase {
        name: "Ctrl-V with an octal code",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "A<C-v>o101b<Esc>",
    },
    OracleCase {
        name: "Ctrl-V takes Tab, Esc and Enter literally",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-v><Tab>x<C-v><Esc>y<C-v><CR>z<Esc>",
    },
    OracleCase {
        name: "Ctrl-Q reads a code too",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-q>065<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-V in a substitute command",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: ":s/c/<C-v>065<CR>",
    },
    OracleCase {
        name: "Ctrl-V in a substitute pattern",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: ":s/<C-v>x62/Q<CR>",
    },
    OracleCase {
        name: "Ctrl-V in a search prompt",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "/<C-v>x65<CR>x",
    },
    OracleCase {
        name: "Ctrl-V code cut short by another key",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: ":s/c/<C-v>65q<CR>",
    },
    OracleCase {
        name: "Backspace with a count",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "3A<BS>xy<Esc>j.",
    },
    OracleCase {
        name: "Del under the cursor with a count",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "ll3i<Del>x<Esc>j0.",
    },
    OracleCase {
        name: "Del at the end of a line joins",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "A<Del>x<Esc>",
    },
    OracleCase {
        name: "Del in a block insert",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "ll<C-v>jI<Del>x<Esc>",
    },
    OracleCase {
        name: "Ctrl-W stops at the insert start",
        initial_text: "one two\n",
        keys: "3liab<C-w>c<Esc>",
    },
    OracleCase {
        name: "Ctrl-W goes on past the insert start once stopped",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jllifoo bar<C-w><C-w><C-w><C-w>x<Esc>",
    },
    OracleCase {
        name: "Ctrl-U stops at the insert start",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "4liX<C-u>Y<Esc>",
    },
    OracleCase {
        name: "Ctrl-U keeps the indent",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "cc <C-u><Esc>",
    },
    OracleCase {
        name: "Ctrl-U over the indent",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "jA<C-u><C-u><C-u>x<Esc>",
    },
    OracleCase {
        name: "Backspace over the indent goes back a shiftwidth",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "jI<BS>x<Esc>",
    },
    OracleCase {
        name: "Backspace after cc",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "cc<BS><Esc>",
    },
    OracleCase {
        name: "Tab goes to the next tab stop",
        initial_text: "abc\n",
        keys: "3li<Tab>c<Esc>",
    },
    OracleCase {
        name: "Tab stops are screen columns",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "llllllli<Tab>x<Esc>",
    },
    OracleCase {
        name: "Enter drops the blanks behind the cursor",
        initial_text: "ac def\n",
        keys: "la<CR><Esc>",
    },
    OracleCase {
        name: "Enter at the start of an indented line",
        initial_text: "    abc\n",
        keys: "0i<CR><Esc>",
    },
    OracleCase {
        name: "Enter inside the indent",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "j3|i<CR>x<Esc>",
    },
    OracleCase {
        name: "Ctrl-C leaves Insert mode after cc",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "cc<C-c>x",
    },
    OracleCase {
        name: "a count with o and Ctrl-D",
        initial_text: "      abc\n",
        keys: "02A<C-d>x<Esc>",
    },
    OracleCase {
        name: "Home and End move while typing",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<Home>x<End>y<Esc>",
    },
    OracleCase {
        name: "Ctrl-Home and Ctrl-End move while typing",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "jlli<C-Home>x<C-End>y<Esc>u",
    },
    OracleCase {
        name: "Ctrl-Left and Ctrl-Right move by words",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-Right>x<C-Left>y<Esc>",
    },
    OracleCase {
        name: "Shift-Left and Shift-Right move by words",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<S-Right>x<S-Left><S-Left>y<Esc>.",
    },
    OracleCase {
        name: "Insert switches to Replace mode and back",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<Insert>xy<Insert>z<Esc>j0.",
    },
    OracleCase {
        name: "Ctrl-R puts a yanked word",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "ywA<C-r>0<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-R puts a linewise register",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "yyA <C-r><C-r>0<Esc>",
    },
    OracleCase {
        name: "Ctrl-R Ctrl-O puts a linewise register",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "yyA <C-r><C-o>0<Esc>",
    },
    OracleCase {
        name: "Ctrl-R Ctrl-P fixes the indent",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "yjGo<C-r><C-p>0<Esc>",
    },
    OracleCase {
        name: "Ctrl-R indents typed lines",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "yjGo<C-r>0<Esc>",
    },
    OracleCase {
        name: "Ctrl-R with the search pattern",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "/line<CR>ggA<C-r>/<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-R with the last command",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: ":2<CR>A<C-r>:<Esc>",
    },
    OracleCase {
        name: "Ctrl-R with the last inserted text",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "ixy<Esc>jA<C-r>.<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-R with the small delete register",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "llxA<C-r>-<Esc>",
    },
    OracleCase {
        name: "Ctrl-A inserts the last inserted text",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "ihello<Esc>jA<C-a>!<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-G u starts a new undo step",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lliab<C-g>ucd<Esc>u",
    },
    OracleCase {
        name: "Ctrl-G j goes down to the insert column",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lliab<C-g>jcd<Esc>",
    },
    OracleCase {
        name: "Ctrl-G k goes up to the insert column",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "jlliab<C-g>kcd<Esc>",
    },
    OracleCase {
        name: "r Enter sets the caret mark",
        initial_text: "a1\nb2\nc3\nd4\n",
        keys: "2G0r<CR>5G0r<CR>gg0`^x",
    },
    OracleCase {
        name: "the caret mark after a counted o",
        initial_text: "a1\nb2\nc3\n",
        keys: "3o<Esc>gg`^ix<Esc>",
    },
    OracleCase {
        name: "Ctrl-H deletes like Backspace",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "3A<C-h>x<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-J breaks the line like Enter",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "A<C-j>x<Esc>",
    },
    OracleCase {
        name: "Ctrl-T indents the line while typing",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lliab<C-t>cd<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-W starts a new undo step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "A xy<C-w>z<Esc>u",
    },
    OracleCase {
        name: "Ctrl-U starts a new undo step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "A xy<C-u>z<Esc>u",
    },
    OracleCase {
        name: "Ctrl-W with nothing typed before it is one step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "A<C-w>z<Esc>u",
    },
    OracleCase {
        name: "each of two Ctrl-W is its own step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "A aa bb<C-w><C-w>z<Esc>uu",
    },
    OracleCase {
        name: "each of two Ctrl-U is its own step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "A aa<C-u><C-u>z<Esc>uu",
    },
    OracleCase {
        name: "undo after a counted insert with Ctrl-W",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "3Axy<C-w>z<Esc>u",
    },
    OracleCase {
        name: "undo after a counted o with Ctrl-W",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "2oxy<C-w>z<Esc>u",
    },
    OracleCase {
        name: "dot repeats an insert with Ctrl-W as one step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "A xy<C-w>z<Esc>j.uu",
    },
    OracleCase {
        name: "Ctrl-W in Replace mode starts a new undo step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "Rxy<C-w>z<Esc>u",
    },
    OracleCase {
        name: "Ctrl-U in a block insert starts a new undo step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "<C-v>jIab<C-u>z<Esc>u",
    },
    OracleCase {
        name: "Ctrl-W in a macro splits its undo step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "qaA xy<C-w>z<Esc>qj@au",
    },
    OracleCase {
        name: "Ctrl-W in normal splits its undo step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: ":normal A xy<C-v><C-w>z<CR>u",
    },
    OracleCase {
        name: "Ctrl-W in a global normal splits its undo step",
        initial_text: "one two\nsecond one\n",
        keys: ":g/o/normal A xy<C-v><C-w>z<CR>u",
    },
    OracleCase {
        name: "Ctrl-G u splits the undo step of a macro",
        initial_text: "one two\nsecond\n",
        keys: "qaA x<C-g>uy<Esc>qj@au",
    },
    OracleCase {
        name: "Ctrl-G u splits the undo step of a counted macro",
        initial_text: "a\nb\nc\n",
        keys: "qaA x<C-g>uy<Esc>jq2@au",
    },
    OracleCase {
        name: "Ctrl-G u splits the undo step of a command line",
        initial_text: "one two\nsecond\n",
        keys: ":normal A x<C-v><C-g>uy<CR>u",
    },
    OracleCase {
        name: "undo after Ctrl-W leaves the bracket mark at the deletion",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "A xy<C-w>z<Esc>gg`[x",
    },
    OracleCase {
        name: "Backspace does not start a new undo step",
        initial_text: "one two\nsecond line\n    third\n",
        keys: "A xy<BS>z<Esc>u",
    },
    OracleCase {
        name: "a recorded Enter typed from its register breaks the line",
        initial_text: "\n\n",
        keys: "qa:normal x<CR>jqGo<C-r>a<Esc>",
    },
    OracleCase {
        name: "Ctrl-R types a CR in a register as Enter",
        initial_text: "x\ry\n\nfoo bar\nlast\n",
        keys: "\"ay$jA<C-r>a<Esc>",
    },
    OracleCase {
        name: "Ctrl-R Ctrl-R keeps a CR in a register",
        initial_text: "x\ry\n\nfoo bar\nlast\n",
        keys: "\"ay$jA<C-r><C-r>a<Esc>",
    },
    OracleCase {
        name: "Ctrl-R Ctrl-O keeps a CR in a register",
        initial_text: "x\ry\n\nfoo bar\nlast\n",
        keys: "\"ay$jA<C-r><C-o>a<Esc>",
    },
    OracleCase {
        name: "Ctrl-R in Replace mode types a CR as Enter",
        initial_text: "x\ry\n\nfoo bar\nlast\n",
        keys: "\"ay$jjwR<C-r>a<Esc>",
    },
    OracleCase {
        name: "a counted insert types a CR from a register each time",
        initial_text: "x\ry\n\nfoo bar\nlast\n",
        keys: "\"ay$j3a<C-r>a<Esc>",
    },
    OracleCase {
        name: "dot types a CR from a register as Enter again",
        initial_text: "x\ry\n\nfoo bar\nlast\n",
        keys: "\"ay$jA<C-r>a<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-R of a whole line with a CR breaks it in two",
        initial_text: "x\ry\n\nfoo bar\nlast\n",
        keys: "yyjA<C-r>\"<Esc>",
    },
    OracleCase {
        name: "a CR and then a line break from a register are two breaks",
        initial_text: "ab\r\r\nzz\n",
        keys: "\"ayyjA<C-r>a<Esc>",
    },
    OracleCase {
        name: "the indent of an empty line between two CRs is taken away",
        initial_text: "x\r\ry\n\n    p\n",
        keys: "\"ay$jjA<C-r>a<Esc>",
    },
    OracleCase {
        name: "Ctrl-R of an expression with a CR breaks the line",
        initial_text: "\n\n",
        keys: "i<C-r>=\"a\\rb\"<CR><Esc>",
    },
    OracleCase {
        name: "the last insert put again after a CR from a register",
        initial_text: "x\ry\n\nfoo bar\nlast\n",
        keys: "\"ay$jA<C-r>a<Esc>j\".p",
    },
];
