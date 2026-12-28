use super::OracleCase;

/// `J`, `gJ` and `:j` against the blanks, brackets, empty lines and comment
/// leaders they meet.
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
    OracleCase {
        name: "join takes the comment leader off the joined line",
        initial_text: "// a\n// b\n",
        keys: "J",
    },
    OracleCase {
        name: "gJ takes the leader off and keeps the blank after it",
        initial_text: "// a\n// b\n",
        keys: "gJ",
    },
    OracleCase {
        name: "gJ takes the indent and leader of the joined line",
        initial_text: "x // a\n   //  b\n",
        keys: "gJ",
    },
    OracleCase {
        name: "a counted join takes every comment leader off",
        initial_text: "// a\n// b\n// c\n// d\n",
        keys: "4J",
    },
    OracleCase {
        name: "the leader stays when the line above is no comment",
        initial_text: "x = 1;\n// b\n",
        keys: "J",
    },
    OracleCase {
        name: "the leader goes after a comment that follows code",
        initial_text: "x = 1; // a\n// b\n",
        keys: "J",
    },
    OracleCase {
        name: "a counted join takes leaders from the first comment on",
        initial_text: "a\n// b\n// c\n",
        keys: "3J",
    },
    OracleCase {
        name: "a blank comment line adds nothing and the space comes with the next",
        initial_text: "// a\n//\n// b\n",
        keys: "3J",
    },
    OracleCase {
        name: "a blank comment joined first leaves one leader",
        initial_text: "//\n// b\n",
        keys: "J",
    },
    OracleCase {
        name: "join adds no space before a parenthesis behind a leader",
        initial_text: "// a\n// ) b\n",
        keys: "J",
    },
    OracleCase {
        name: "a three part comment keeps its end",
        initial_text: "/* a\n * b\n * c\n */\n",
        keys: "4J",
    },
    OracleCase {
        name: "a closed comment takes no leader from the next line",
        initial_text: "/* a */\n// b\n",
        keys: "J",
    },
    OracleCase {
        name: "a middle leader counts only at the start of a line",
        initial_text: "x * y * z\n// b\n",
        keys: "J",
    },
    OracleCase {
        name: "a greater-than sign in code reads as a quote leader",
        initial_text: "a > b\n> c\n",
        keys: "J",
    },
    OracleCase {
        name: "nested quote leaders go together",
        initial_text: "> > a\n> > b\n",
        keys: "J",
    },
    OracleCase {
        name: "only the nesting leader goes from a quoted comment",
        initial_text: "> // a\n> // b\n",
        keys: "J",
    },
    OracleCase {
        name: "a list dash goes like a leader after a comment",
        initial_text: "- a\n- b\n",
        keys: "J",
    },
    OracleCase {
        name: "a percent sign ending a line reads as a comment",
        initial_text: "100%\n// b\n",
        keys: "J",
    },
    OracleCase {
        name: "a slash pair in a url reads as a comment",
        initial_text: "see http://x\n# b\n",
        keys: "J",
    },
    OracleCase {
        name: "a third slash stays in text without a file type",
        initial_text: "/// a\n/// b\n",
        keys: "J",
    },
    OracleCase {
        name: "the cursor after joining comments",
        initial_text: "// aaa\n// bbb\n",
        keys: "llJx",
    },
    OracleCase {
        name: "a mark behind a removed leader moves with its text",
        initial_text: "// a\n// bcde\n",
        keys: "j$mak0J`ax",
    },
    OracleCase {
        name: "a mark in a removed leader goes to the join",
        initial_text: "// a\n// bcde\n",
        keys: "jlmakJ`ax",
    },
    OracleCase {
        name: "a mark behind a leader gJ removed moves with its text",
        initial_text: "// a\n  // bcd\n",
        keys: "j$makgJ`ax",
    },
    OracleCase {
        name: "the bracket marks of a counted comment join",
        initial_text: "// a\n// b\n// c\n",
        keys: "3Jgg`[x",
    },
    OracleCase {
        name: "dot joins the next comment line",
        initial_text: "// a\n// b\n// c\n// d\n",
        keys: "J.",
    },
    OracleCase {
        name: "undo and redo of a comment join",
        initial_text: "// a\n// b\n// c\n",
        keys: "3Ju<C-r>",
    },
    OracleCase {
        name: "a Visual join takes comment leaders off",
        initial_text: "// a\n// b\n// c\n",
        keys: "VjjJ",
    },
    OracleCase {
        name: "a Visual gJ takes comment leaders off",
        initial_text: "// a\n// b\n",
        keys: "VjgJ",
    },
    OracleCase {
        name: "Ex join takes comment leaders off",
        initial_text: "// a\n// b\n// c\n",
        keys: ":1,3j<CR>",
    },
    OracleCase {
        name: "Ex join with a bang takes comment leaders off",
        initial_text: "// a\n// b\n",
        keys: ":j!<CR>",
    },
    OracleCase {
        name: "a global join takes comment leaders off",
        initial_text: "// a\n// b\nq\n// a\n// c\n",
        keys: ":g/a/j<CR>",
    },
    OracleCase {
        name: "substituting line breaks away keeps the comment leaders",
        initial_text: "// a\n// b\n// c\n",
        keys: ":%s/\\n//<CR>",
    },
];
