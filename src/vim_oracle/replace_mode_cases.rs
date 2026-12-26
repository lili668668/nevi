use super::OracleCase;

/// The keys of Replace mode, and what Backspace restores after them.
pub(super) const REPLACE_MODE_CASES: &[OracleCase] = &[
    OracleCase {
        name: "Ctrl-V with a code replaces",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "llR<C-v>065<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-V literal keys replace",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "llR<C-v>x41<C-v><Tab>q<Esc>0.",
    },
    OracleCase {
        name: "Ctrl-R replaces with a register",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "ywllR<C-r>0<Esc>j0.",
    },
    OracleCase {
        name: "Ctrl-R replaces with a linewise register",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "yyllR<C-r>0<Esc>",
    },
    OracleCase {
        name: "Backspace restores what Ctrl-R replaced",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "ywllR<C-r><C-r>0<BS><BS><Esc>",
    },
    OracleCase {
        name: "Ctrl-Y replaces with the character above",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "j3R<C-y><Esc>",
    },
    OracleCase {
        name: "Ctrl-E replaces with the character below",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "j3R<C-e>z<Esc>j.",
    },
    OracleCase {
        name: "Ctrl-A replaces with the last inserted text",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "ihello<Esc>jllR<C-a><Esc>",
    },
    OracleCase {
        name: "Enter keeps the indent",
        initial_text: "    abc\n",
        keys: "0lllllR<CR><Esc>",
    },
    OracleCase {
        name: "Backspace restores replaced characters",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "llRab<BS><BS><BS><Esc>",
    },
    OracleCase {
        name: "Ctrl-W restores replaced words",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "wRabc def<C-w><Esc>",
    },
    OracleCase {
        name: "Ctrl-U restores the replaced line",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "wRabc def<C-u><Esc>",
    },
    OracleCase {
        name: "Ctrl-T shifts the line",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "wRab<C-t>cd<Esc>",
    },
    OracleCase {
        name: "Ctrl-D shifts the line back",
        initial_text: "    one two\n        three(four)\n\nfive  six\n",
        keys: "jfrRab<C-d>cd<Esc>",
    },
    OracleCase {
        name: "Tab replaces one character",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "llR<Tab>x<Esc>j.",
    },
    OracleCase {
        name: "Del deletes under the cursor",
        initial_text: "abcdef ghi\nsecond line here\nthird\n",
        keys: "llRa<Del>b<Esc>j0.",
    },
];
