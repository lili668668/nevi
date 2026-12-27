use super::OracleCase;

const DOS: &str = "one two\r\nsix\r\n\r\nten (a\r\nb) end.\r\n";
const PAIR: &str = "ab\r\ncd\r\n";
const BLANKS: &str = "a\r\n\r\n  \r\nb\r\n";
const MIXED: &str = "ab cd\r\nef\n";
const MIXED_BLANK: &str = "  \r\nx\n";

/// CRLF files, loaded as `dos` when every line ends in CRLF, and as `unix`
/// with CRs for characters otherwise (`:h file-formats`).
pub(super) const FILE_FORMAT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "crlf: end of line stops on the last character",
        initial_text: PAIR,
        keys: "j$x",
    },
    OracleCase {
        name: "crlf: last non-blank is the last character",
        initial_text: PAIR,
        keys: "g_x",
    },
    OracleCase {
        name: "crlf: word motions cross the line ends",
        initial_text: DOS,
        keys: "3wx2ex2bx",
    },
    OracleCase {
        name: "crlf: paragraph motion stops on the empty line",
        initial_text: DOS,
        keys: "d}",
    },
    OracleCase {
        name: "crlf: percent spans two lines",
        initial_text: DOS,
        keys: "Gk0f(d%",
    },
    OracleCase {
        name: "crlf: delete to the end of the line",
        initial_text: PAIR,
        keys: "lD",
    },
    OracleCase {
        name: "crlf: delete the last word",
        initial_text: DOS,
        keys: "wdw",
    },
    OracleCase {
        name: "crlf: change to the end of the line",
        initial_text: PAIR,
        keys: "lCzz<Esc>",
    },
    OracleCase {
        name: "crlf: find does not see the line end",
        initial_text: PAIR,
        keys: "f<CR>x",
    },
    OracleCase {
        name: "crlf: append at the end of the line",
        initial_text: PAIR,
        keys: "A!<Esc>j.",
    },
    OracleCase {
        name: "crlf: open a line below and above",
        initial_text: PAIR,
        keys: "onew<Esc>Oup<Esc>",
    },
    OracleCase {
        name: "crlf: Enter in Insert mode splits the line",
        initial_text: PAIR,
        keys: "a1<CR>2<Esc>",
    },
    OracleCase {
        name: "crlf: replace a character with a line break",
        initial_text: PAIR,
        keys: "$r<CR>",
    },
    OracleCase {
        name: "crlf: Replace mode goes on past the end of the line",
        initial_text: PAIR,
        keys: "Rxyzw<Esc>",
    },
    OracleCase {
        name: "crlf: a CR typed with CTRL-V is a character",
        initial_text: PAIR,
        keys: "A<C-v><C-m>z<Esc>0$x",
    },
    OracleCase {
        name: "crlf: put a yanked line",
        initial_text: PAIR,
        keys: "yyp",
    },
    OracleCase {
        name: "crlf: delete a line and put it back",
        initial_text: PAIR,
        keys: "ddp",
    },
    OracleCase {
        name: "crlf: put text yanked to the end of the line",
        initial_text: PAIR,
        keys: "y$$p",
    },
    OracleCase {
        name: "crlf: insert a named register of two lines",
        initial_text: PAIR,
        keys: "\"ayjGo<C-r>a<Esc>",
    },
    OracleCase {
        name: "crlf: join over blank lines",
        initial_text: BLANKS,
        keys: "4J",
    },
    OracleCase {
        name: "crlf: join without a space",
        initial_text: PAIR,
        keys: "gJ",
    },
    OracleCase {
        name: "crlf: Visual end of line takes the line break",
        initial_text: PAIR,
        keys: "lv$d",
    },
    OracleCase {
        name: "crlf: Visual lines indent",
        initial_text: PAIR,
        keys: "Vj>",
    },
    OracleCase {
        name: "crlf: block to the end of the lines",
        initial_text: PAIR,
        keys: "l<C-v>j$d",
    },
    OracleCase {
        name: "crlf: append after a block to the end of the lines",
        initial_text: PAIR,
        keys: "<C-v>j$Ax<Esc>",
    },
    OracleCase {
        name: "crlf: a macro appends to each line",
        initial_text: PAIR,
        keys: "qaA!<Esc>jq@a",
    },
    OracleCase {
        name: "crlf: search for a CR finds nothing",
        initial_text: PAIR,
        keys: "/\\r<CR>x",
    },
    OracleCase {
        name: "crlf: search anchored at the end of a line",
        initial_text: PAIR,
        keys: "/b$<CR>x",
    },
    OracleCase {
        name: "crlf: search across a line break",
        initial_text: PAIR,
        keys: "/b\\nc<CR>x",
    },
    OracleCase {
        name: "crlf: substitute at the end of every line",
        initial_text: PAIR,
        keys: ":%s/$/x/<CR>",
    },
    OracleCase {
        name: "crlf: substitute line breaks away",
        initial_text: PAIR,
        keys: ":%s/\\n//<CR>",
    },
    OracleCase {
        name: "crlf: substitute a CR finds nothing",
        initial_text: PAIR,
        keys: ":%s/\\r$//<CR>",
    },
    OracleCase {
        name: "crlf: substitute a line break with two",
        initial_text: PAIR,
        keys: ":%s/\\n/\\r\\r/<CR>",
    },
    OracleCase {
        name: "crlf: go counts two bytes for a line end",
        initial_text: PAIR,
        keys: "4go",
    },
    OracleCase {
        name: "crlf: go reaches the second line",
        initial_text: PAIR,
        keys: "5gox",
    },
    OracleCase {
        name: "crlf: go on an empty line",
        initial_text: BLANKS,
        keys: "5gox",
    },
    OracleCase {
        name: "crlf: go past the end",
        initial_text: PAIR,
        keys: "99go",
    },
    OracleCase {
        name: "crlf: go after fileformat unix counts one byte",
        initial_text: PAIR,
        keys: ":set ff=unix<CR>4go",
    },
    OracleCase {
        name: "crlf: go after fileformat dos counts two bytes",
        initial_text: "ab\ncd\n",
        keys: ":set fileformat=dos<CR>4go",
    },
    OracleCase {
        name: "crlf: fileformat unix leaves no CR behind",
        initial_text: PAIR,
        keys: ":set ff=unix<CR>j$x",
    },
    OracleCase {
        name: "crlf: a filter reads CRLF lines",
        initial_text: PAIR,
        keys: ":%!cat -v<CR>",
    },
    OracleCase {
        name: "crlf: command output with CRLF is read as lines",
        initial_text: "ab\ncd\n",
        keys: ":r !printf 'x\\r\\ny\\r\\n'<CR>",
    },
    OracleCase {
        name: "crlf: command output with mixed line ends keeps the CR",
        initial_text: PAIR,
        keys: ":r !printf 'x\\r\\ny\\n'<CR>",
    },
    OracleCase {
        name: "crlf: mixed file keeps a CR at the end of its line",
        initial_text: MIXED,
        keys: "$x",
    },
    OracleCase {
        name: "crlf: mixed file appends after the CR",
        initial_text: MIXED,
        keys: "A!<Esc>",
    },
    OracleCase {
        name: "crlf: mixed file word motions stop on the CR",
        initial_text: MIXED,
        keys: "wex",
    },
    OracleCase {
        name: "crlf: mixed file last non-blank is the CR",
        initial_text: MIXED,
        keys: "g_x",
    },
    OracleCase {
        name: "crlf: mixed file CR is not leading blank",
        initial_text: MIXED_BLANK,
        keys: "Ix<Esc>",
    },
    OracleCase {
        name: "crlf: mixed file search finds the CR",
        initial_text: MIXED,
        keys: "/\\r<CR>x",
    },
    OracleCase {
        name: "crlf: mixed file end of line anchor is after the CR",
        initial_text: MIXED,
        keys: "/d$<CR>x",
    },
    OracleCase {
        name: "crlf: mixed file substitute removes the CR",
        initial_text: MIXED,
        keys: ":%s/\\r$//<CR>",
    },
    OracleCase {
        name: "crlf: mixed file CR is two cells wide",
        initial_text: "a\r\nabcd\n",
        keys: "lljx",
    },
    OracleCase {
        name: "crlf: mixed file Insert CTRL-W takes a CR with the word",
        initial_text: MIXED,
        keys: "A<C-w><Esc>",
    },
    OracleCase {
        name: "crlf: mixed file join keeps the CR",
        initial_text: MIXED,
        keys: "J",
    },
    OracleCase {
        name: "crlf: a file whose first line ends in LF is not dos",
        initial_text: "a\nb\r\n",
        keys: "j$x",
    },
    OracleCase {
        name: "crlf: a CR without a line end after it stays",
        initial_text: "a\r\nb\r",
        keys: "j$x",
    },
    OracleCase {
        name: "crlf: only one CR of a double CR belongs to the line end",
        initial_text: "a\r\r\nb\r\n",
        keys: "$x",
    },
];
