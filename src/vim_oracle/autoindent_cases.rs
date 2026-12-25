use super::OracleCase;

/// Changes of whole lines and automatic indent, verified against real Neovim:
/// the new line keeps the first line's indent, and an indent nothing was typed
/// after is removed.
pub(super) const AUTOINDENT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "visual line c keeps a tab indent",
        initial_text: "\tabc\n\t\tdef\nghi\n",
        keys: "0VcX<Esc>",
    },
    OracleCase {
        name: "visual line c over two lines keeps the first indent",
        initial_text: "\tabc\n\t\tdef\nghi\n",
        keys: "0VjcX<Esc>",
    },
    OracleCase {
        name: "visual line c keeps mixed blanks",
        initial_text: "  \tabc\n def\nghi\n",
        keys: "0VcX<Esc>",
    },
    OracleCase {
        name: "visual line c keeps the indent of a line of blanks",
        initial_text: "      \n  def\nghi\n",
        keys: "0VcX<Esc>",
    },
    OracleCase {
        name: "visual line C keeps the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0VCX<Esc>",
    },
    OracleCase {
        name: "visual line s keeps the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0VsX<Esc>",
    },
    OracleCase {
        name: "visual line R keeps the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0VRX<Esc>",
    },
    OracleCase {
        name: "visual C keeps the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0vCX<Esc>",
    },
    OracleCase {
        name: "visual R over two lines keeps the first indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0vjRX<Esc>",
    },
    OracleCase {
        name: "visual block R keeps the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0<C-v>jRX<Esc>",
    },
    OracleCase {
        name: "dot repeats a linewise change with that line's indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0VjcX<Esc>j.",
    },
    OracleCase {
        name: "linewise change keeps the changed lines in the register",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0VjcX<Esc>p",
    },
    OracleCase {
        name: "escape after cc removes the indent",
        initial_text: "\tabc\n\t\tdef\nghi\n",
        keys: "0cc<Esc>",
    },
    OracleCase {
        name: "escape after a visual line change removes the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0Vc<Esc>",
    },
    OracleCase {
        name: "enter after cc leaves the first line empty",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0cc<CR>X<Esc>",
    },
    OracleCase {
        name: "escape after enter removes both indents",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0cc<CR><Esc>",
    },
    OracleCase {
        name: "escape after control t removes the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0cc<C-t><Esc>",
    },
    OracleCase {
        name: "escape after control o removes the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0cc<C-o>l<Esc>",
    },
    OracleCase {
        name: "escape after open below removes the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0o<Esc>",
    },
    OracleCase {
        name: "escape after open above removes the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0O<Esc>",
    },
    OracleCase {
        name: "escape after enter at the end of a line removes the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0A<CR><Esc>",
    },
    OracleCase {
        name: "counted open leaves every line empty",
        initial_text: "    abc\n        def\nghi\n",
        keys: "03o<Esc>",
    },
    OracleCase {
        name: "counted open with enter and text repeats both lines",
        initial_text: "    abc\n        def\nghi\n",
        keys: "02o<CR>q<Esc>",
    },
    OracleCase {
        name: "counted open above with enter and text repeats both lines",
        initial_text: "    abc\n        def\nghi\n",
        keys: "02O<CR>q<Esc>",
    },
    OracleCase {
        name: "moving down after cc removes the indent left behind",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0cc<Down><Esc>",
    },
    OracleCase {
        name: "moving up after open removes the indent left behind",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0o<Up><Esc>",
    },
    OracleCase {
        name: "moving left and back keeps the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0cc<Left><Right><Esc>",
    },
    OracleCase {
        name: "an arrow that cannot move keeps the indent unused",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0cc<Right><Esc>",
    },
    OracleCase {
        name: "typing and deleting keeps the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0ccx<BS><Esc>",
    },
    OracleCase {
        name: "redo of an open that typed nothing leaves the line empty",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0o<Esc>u<C-r>",
    },
    OracleCase {
        name: "undo of cc goes back to the column within the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0jlllccX<Esc>u",
    },
    OracleCase {
        name: "undo of cc from past the indent stops at the indent",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0j$ccX<Esc>u",
    },
    OracleCase {
        name: "redo of cc goes back to the same column",
        initial_text: "    abc\n        def\nghi\n",
        keys: "0jlccX<Esc>u<C-r>",
    },
    OracleCase {
        name: "undo of cj goes to the second line in the column",
        initial_text: "    abc\n        def\nghij klmn\n  opqrs tuv\nwx\n",
        keys: "0jllllllcjX<Esc>u",
    },
    OracleCase {
        name: "undo of ck goes to the second line in the column",
        initial_text: "    abc\n        def\nghij klmn\n  opqrs tuv\nwx\n",
        keys: "0jjlllllllckX<Esc>u",
    },
    OracleCase {
        name: "undo of a counted cc goes to the second line",
        initial_text: "    abc\n        def\nghij klmn\n  opqrs tuv\nwx\n",
        keys: "0jjlll2ccX<Esc>u",
    },
    OracleCase {
        name: "undo of c minus takes the column of its target",
        initial_text: "    abc\n        def\nghij klmn\n  opqrs tuv\nwx\n",
        keys: "0jj4lc-X<Esc>u",
    },
    OracleCase {
        name: "undo of a linewise text object change goes to the second line",
        initial_text: "    abc\n        def\nghij klmn\n  opqrs tuv\nwx\n",
        keys: "0jj7lcipX<Esc>u",
    },
    OracleCase {
        name: "undo of a visual line change goes to the second line",
        initial_text: "    abc\n        def\nghij klmn\n  opqrs tuv\nwx\n",
        keys: "0j3lVjcX<Esc>u",
    },
    OracleCase {
        name: "undo of an upward visual line change keeps the column",
        initial_text: "    abc\n        def\nghij klmn\n  opqrs tuv\nwx\n",
        keys: "0jj3lVkcX<Esc>u",
    },
    OracleCase {
        name: "undo of a dot repeated cj goes to the second line",
        initial_text: "    abc\n        def\nghij klmn\n  opqrs tuv\nwx\n",
        keys: "0j5lcjX<Esc>k.u",
    },
    OracleCase {
        name: "undo of a macro with cj goes to the second line",
        initial_text: "    abc\n        def\nghij klmn\n  opqrs tuv\nwx\n",
        keys: "0qacjX<Esc>qugg3l@au",
    },
];
