use super::OracleCase;

/// `i_CTRL-O`: one Normal command, then typing goes on.
pub(super) const ONE_COMMAND_CASES: &[OracleCase] = &[
    OracleCase {
        name: "Ctrl-O in the middle of a line stays where it is",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-o>lZ<Esc>",
    },
    OracleCase {
        name: "Ctrl-O then a motion left types one cell left",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-o>hZ<Esc>",
    },
    OracleCase {
        name: "Ctrl-O at the end of a line keeps the cursor behind it",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "A<C-o>mmZ<Esc>",
    },
    OracleCase {
        name: "Ctrl-O before an insert starts it in place",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-o>iQ<Esc>",
    },
    OracleCase {
        name: "dot as the Ctrl-O command repeats the change before the insert",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "xi<C-o>.Z<Esc>",
    },
    OracleCase {
        name: "Ctrl-O dw goes on typing where the word was",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "wi<C-o>dwZ<Esc>",
    },
    OracleCase {
        name: "a count before an operator after Ctrl-O",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "i<C-o>2dwZ<Esc>",
    },
    OracleCase {
        name: "Ctrl-O p leaves the cursor behind the put text",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "ywA <C-o>pZ<Esc>",
    },
    OracleCase {
        name: "Ctrl-O u undoes and goes on typing",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "xlli<C-o>uZ<Esc>",
    },
    OracleCase {
        name: "Ctrl-O with a search",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "i<C-o>/line<CR>Z<Esc>",
    },
    OracleCase {
        name: "Ctrl-O with an Ex command",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "lli<C-o>:s/o/0/<CR>Z<Esc>",
    },
    OracleCase {
        name: "Ctrl-O with normal keys typed by an Ex command",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-o>:normal x<CR>Z<Esc>",
    },
    OracleCase {
        name: "a failing Ctrl-O command goes on typing",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "i<C-o>hZ<Esc>",
    },
    OracleCase {
        name: "Esc as the Ctrl-O command goes on typing",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-o><Esc>Z<Esc>",
    },
    OracleCase {
        name: "a Visual command after Ctrl-O comes back to Insert",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "i<C-o>vlAX<Esc>Z<Esc>",
    },
    OracleCase {
        name: "leaving Visual mode after Ctrl-O comes back to Insert",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "i<C-o>v<Esc>iM<Esc>",
    },
    OracleCase {
        name: "a Visual change after Ctrl-O ends in Normal mode",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "i<C-o>vlcX<Esc>x",
    },
    OracleCase {
        name: "o as the Ctrl-O command opens a line",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lli<C-o>oZ<Esc>",
    },
    OracleCase {
        name: "undo steps around Ctrl-O",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lliAB<C-o>wCD<Esc>u",
    },
    OracleCase {
        name: "both undo steps around Ctrl-O",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lliAB<C-o>wCD<Esc>uu",
    },
    OracleCase {
        name: "gi after Ctrl-O goes back to where typing stopped",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lliAB<C-o>wCD<Esc>0gix<Esc>",
    },
    OracleCase {
        name: "dot after Ctrl-O repeats what was typed after it",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "lliAB<C-o>wCD<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-O in Replace mode comes back to Replace mode",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "R<C-o>lZ<Esc>",
    },
    OracleCase {
        name: "dot after Ctrl-O in Replace mode",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "R<C-o>lXY<Esc>j0.",
    },
    OracleCase {
        name: "a macro over Ctrl-O",
        initial_text: "abc def\nxyz\n",
        keys: "qai<C-o>$Z<Esc>qj0@a",
    },
    OracleCase {
        name: "a macro over a failing Ctrl-O command",
        initial_text: "abc def\nxyz\n",
        keys: "qai<C-o><Esc>Z<Esc>qj0@a",
    },
    OracleCase {
        name: "a macro played as the Ctrl-O command",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "qaxqi<C-o>@aZ<Esc>",
    },
];
