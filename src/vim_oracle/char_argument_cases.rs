use super::OracleCase;

/// Tab, Enter and control keys as the character of `f`, `t` and `r`.
pub(super) const CHAR_ARGUMENT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "counted find of a tab",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "2f<Tab>x",
    },
    OracleCase {
        name: "backward find of a tab and repeats",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "$F<Tab>;,x",
    },
    OracleCase {
        name: "till a tab and repeat",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "t<Tab>;x",
    },
    OracleCase {
        name: "delete through a tab and dot",
        initial_text: "ab\tcd\tef\tgh\nxyz\nab\tcd\tef\tgh\nxyz\n",
        keys: "df<Tab>j0.",
    },
    OracleCase {
        name: "delete till a tab",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "dt<Tab>",
    },
    OracleCase {
        name: "change till a tab and dot",
        initial_text: "ab\tcd\tef\tgh\nij\tkl\n",
        keys: "ct<Tab>x<Esc>j0.",
    },
    OracleCase {
        name: "yank through a tab",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "yf<Tab>P",
    },
    OracleCase {
        name: "uppercase through a tab",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "gUf<Tab>",
    },
    OracleCase {
        name: "Ctrl+i is Tab as a find target",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "f<C-i>x",
    },
    OracleCase {
        name: "visual find of a tab",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "v2f<Tab>d",
    },
    OracleCase {
        name: "block find of a tab",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "<C-v>jf<Tab>d",
    },
    OracleCase {
        name: "replay a macro with tab targets",
        initial_text: "ab\tcd\tef\tgh\nxyz\n",
        keys: "qaf<Tab>rXq@a",
    },
    OracleCase {
        name: "failed find of a carriage return",
        initial_text: "abcd\n",
        keys: "f<CR>x",
    },
    OracleCase {
        name: "failed operator find drops the register",
        initial_text: "abcd\n",
        keys: "\"adf<CR>x\"ap",
    },
    OracleCase {
        name: "failed visual find of a carriage return",
        initial_text: "abcd\n",
        keys: "vf<CR>d",
    },
    OracleCase {
        name: "a find of a missing tab replaces the last find",
        initial_text: "abab\n",
        keys: "fbf<Tab>0;x",
    },
    OracleCase {
        name: "replace with a tab",
        initial_text: "abcdef\n",
        keys: "r<Tab>",
    },
    OracleCase {
        name: "counted replace with tabs and dot",
        initial_text: "abcdef\nuvwxyz\n",
        keys: "3r<Tab>j0.",
    },
    OracleCase {
        name: "counted replace with tabs past the line",
        initial_text: "abcdef\n",
        keys: "9r<Tab>",
    },
    OracleCase {
        name: "undo replace with a tab",
        initial_text: "abc\n",
        keys: "lr<Tab>u",
    },
    OracleCase {
        name: "replay a macro replacing with a tab",
        initial_text: "abcdef\n",
        keys: "qar<Tab>lq@a",
    },
    OracleCase {
        name: "replace with a control character",
        initial_text: "abcdef\n",
        keys: "0llr<C-a>0",
    },
    OracleCase {
        name: "Ctrl+j after r breaks the line",
        initial_text: "abcdef\n",
        keys: "0llr<C-j>",
    },
    OracleCase {
        name: "replace with a newline keeps the indent",
        initial_text: "    abc def\n",
        keys: "0wlr<CR>",
    },
    OracleCase {
        name: "replace with a newline inside the indent",
        initial_text: "    abc\n",
        keys: "0llr<CR>",
    },
    OracleCase {
        name: "replace with a newline before trailing blanks",
        initial_text: "    abc   \n",
        keys: "0fcr<CR>",
    },
    OracleCase {
        name: "counted replace with a newline keeps the indent",
        initial_text: "    abcde f\n",
        keys: "0fb3r<CR>",
    },
    OracleCase {
        name: "dot repeats an indented newline replace",
        initial_text: "    abc def\n    ghb ijk\n",
        keys: "0fbr<CR>j0w.",
    },
    OracleCase {
        name: "visual replace with a tab",
        initial_text: "abcdef\nuvwxyz\n",
        keys: "vllr<Tab>",
    },
    OracleCase {
        name: "linewise visual replace with a tab",
        initial_text: "abcdef\nuvwxyz\n",
        keys: "Vr<Tab>",
    },
    OracleCase {
        name: "block replace with a tab",
        initial_text: "abcdef\nuvwxyz\n",
        keys: "<C-v>jlr<Tab>",
    },
    OracleCase {
        name: "visual replace with carriage returns",
        initial_text: "abc\n\nxyz\n",
        keys: "vjjr<CR>",
    },
    OracleCase {
        name: "linewise visual replace with carriage returns",
        initial_text: "abc\n\nxyz\n",
        keys: "Vjjr<CR>",
    },
    OracleCase {
        name: "carriage return written by r is found by f",
        initial_text: "abcdef\n",
        keys: "lvr<CR>llvr<CR>0f<CR>;x",
    },
    OracleCase {
        name: "visual replace with a control character",
        initial_text: "abcdef\n",
        keys: "vlr<C-a>",
    },
    OracleCase {
        name: "cancelled visual replace keeps the selection",
        initial_text: "abcdef\n",
        keys: "vlr<BS>d",
    },
    OracleCase {
        name: "block replace with Enter splits lines",
        initial_text: "abcdef\nuvwxyz\n123\n",
        keys: "l<C-v>jlr<CR>",
    },
    OracleCase {
        name: "undo block replace with Enter",
        initial_text: "abcdef\nuvwxyz\n123\n",
        keys: "l<C-v>jlr<CR>u",
    },
    OracleCase {
        name: "block replace with Enter skips short lines",
        initial_text: "abcdef\nu\n123456\n",
        keys: "lll<C-v>jjr<CR>",
    },
    OracleCase {
        name: "block replace with Enter after dollar",
        initial_text: "abcdef\nuvw\n123456789\n",
        keys: "ll<C-v>j$r<CR>",
    },
    OracleCase {
        name: "block replace with Ctrl+j",
        initial_text: "abcdef\nuvwxyz\n",
        keys: "<C-v>jr<C-j>",
    },
    OracleCase {
        name: "tab after visual inner",
        initial_text: "abcdef\n",
        keys: "vi<Tab>",
    },
];
