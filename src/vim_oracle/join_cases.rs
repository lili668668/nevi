use super::OracleCase;

/// `J`, `gJ` and `:j` against the blanks, brackets and empty lines they meet.
pub(super) const JOIN_CASES: &[OracleCase] = &[
    OracleCase {
        name: "join adds no space after a trailing space",
        initial_text: "a \nb\n",
        keys: "J",
    },
    OracleCase {
        name: "join keeps two trailing spaces and adds none",
        initial_text: "a  \n  b\n",
        keys: "J",
    },
    OracleCase {
        name: "join adds no space after a trailing tab",
        initial_text: "\nlast\n",
        keys: "ij<Tab><Esc>J",
    },
    OracleCase {
        name: "a counted join adds no space after trailing spaces",
        initial_text: "a \nb \nc \nd\n",
        keys: "4J",
    },
    OracleCase {
        name: "join adds no space before a closing parenthesis",
        initial_text: "a\n   )\n",
        keys: "J",
    },
    OracleCase {
        name: "join of an empty line after a trailing space",
        initial_text: "a \n\nb\n",
        keys: "J",
    },
    OracleCase {
        name: "a counted join adds the space again after an empty line",
        initial_text: "a \n\nb\n",
        keys: "3J",
    },
    OracleCase {
        name: "join of a blank line onto text",
        initial_text: "ab \n   \n",
        keys: "J",
    },
    OracleCase {
        name: "join onto a line of blanks adds no space",
        initial_text: "   \nb\n",
        keys: "J",
    },
    OracleCase {
        name: "join keeps a no-break space at the start of the next line",
        initial_text: "a\n\u{a0}b\n",
        keys: "J",
    },
    OracleCase {
        name: "dot repeats a join after trailing spaces",
        initial_text: "a \nb\nc \nd\ne\n",
        keys: "Jj.",
    },
    OracleCase {
        name: "dot right after a join after trailing spaces",
        initial_text: "a \nb\nc \nd\ne\n",
        keys: "J.",
    },
    OracleCase {
        name: "undo and redo of a counted join over trailing spaces",
        initial_text: "a \n\nc\n",
        keys: "3Ju<C-r>",
    },
    OracleCase {
        name: "macro of a join after trailing spaces",
        initial_text: "a \nb\nc \nd\n",
        keys: "qqJjq@q",
    },
    OracleCase {
        name: "Visual join after trailing spaces",
        initial_text: "abcd \nb \nc\n",
        keys: "lllvjJ",
    },
    OracleCase {
        name: "ex command :j after trailing spaces",
        initial_text: "a \n  b \nc\n",
        keys: ":1,3j<CR>",
    },
    OracleCase {
        name: "the '[ mark after a join without a space",
        initial_text: "a \nbcd \nefg\n",
        keys: "3J0`[x",
    },
    OracleCase {
        name: "the '] mark after a join without a space",
        initial_text: "a \nbcd \nefg\n",
        keys: "3J0`]x",
    },
    OracleCase {
        name: "a mark in the joined text follows a join without a space",
        initial_text: "a \n  bcd\nz\n",
        keys: "jwmakJ`ax",
    },
    OracleCase {
        name: "a mark in an indent longer than the line above goes to column one",
        initial_text: "a\n     bcd\n",
        keys: "jlmakJ`ax",
    },
];
