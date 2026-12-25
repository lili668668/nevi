use super::OracleCase;

/// Marks and other remembered positions follow their text when lines are added
/// or removed (`:h mark-motions`), verified against real Neovim. Each case
/// jumps back to a position, or reselects, after an edit that moved it.
pub(super) const MARK_ADJUST_CASES: &[OracleCase] = &[
    OracleCase {
        name: "mark follows its line after a delete above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "jmbkdd`bx",
    },
    OracleCase {
        name: "mark follows its line after a line is opened above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "jmbkO<Esc>`bx",
    },
    OracleCase {
        name: "gv after deleting a charwise selection takes what is left",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "vjdgvd",
    },
    OracleCase {
        name: "gv after deleting a linewise selection takes what is left",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "Vjdgvd",
    },
    OracleCase {
        name: "mark below three deleted lines moves up",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "6G0llma2G03dd`ax",
    },
    OracleCase {
        name: "mark on a deleted line is gone and the jump fails",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0ddG0`axx",
    },
    OracleCase {
        name: "line jump to a deleted mark fails too",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0ddG0'ax",
    },
    OracleCase {
        name: "jump to a deleted mark stops a macro",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "qq`axq2G0llmadd4G0@qx",
    },
    OracleCase {
        name: "mark below the cursor moves down after o",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma2G0o<Esc>`ax",
    },
    OracleCase {
        name: "mark above the cursor stays after o",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "2G0llma2G0o<Esc>`ax",
    },
    OracleCase {
        name: "mark on the cursor line moves down after O",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0O<Esc>`ax",
    },
    OracleCase {
        name: "marks move down after O on the first line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "1G0llma1G0O<Esc>`ax",
    },
    OracleCase {
        name: "mark follows a put of lines below",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma1G0yy2Gp`ax",
    },
    OracleCase {
        name: "mark follows a put of lines above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma1G0yy3G0P`ax",
    },
    OracleCase {
        name: "mark follows a counted put of lines",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "5G0llma1G0yy3G03P`ax",
    },
    OracleCase {
        name: "mark follows a counted open line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "5G0llma3G03Ox<Esc>`ax",
    },
    OracleCase {
        name: "mark follows open line on an empty line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma2G0O<Esc>o<Esc>`ax",
    },
    OracleCase {
        name: "a deleted mark does not come back with a put",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0ddPG0`ax",
    },
    OracleCase {
        name: "swapping two lines loses the mark of the deleted one",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "2G0llma3G0llmb2G0ddpG0`ax`bx",
    },
    OracleCase {
        name: "insert Enter before a mark leaves it on the first part",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0li<CR><Esc>`ax",
    },
    OracleCase {
        name: "insert Enter after a mark leaves it where it was",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G04li<CR><Esc>`ax",
    },
    OracleCase {
        name: "insert Enter at column zero leaves the mark on the new empty line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0i<CR><Esc>`ax",
    },
    OracleCase {
        name: "insert Enter moves the marks below",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "5G0llma3G02li<CR>x<CR><Esc>`ax",
    },
    OracleCase {
        name: "replacing with Enter leaves the mark on the first part",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma4G0llmb3G0r<CR>G0`bx`ax",
    },
    OracleCase {
        name: "Replace mode Enter moves the marks below",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma3G0R<CR><Esc>`ax",
    },
    OracleCase {
        name: "backspace over a line break takes the mark to the joined line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0i<BS><Esc>G0`ax",
    },
    OracleCase {
        name: "backspace onto an empty line keeps the marks of both",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma4G0llmb3G0O<Esc>4G0i<BS><Esc>G0`ax`bx",
    },
    OracleCase {
        name: "J takes the mark of the joined line past the indent",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma3G0J1G0`ax",
    },
    OracleCase {
        name: "J puts a mark in the removed indent where the line begins",
        initial_text: "a1\nb2\nc3 xyz\n    d4abc\ne5\n",
        keys: "4G0lmaj0llmb3G0J1G0`ax",
    },
    OracleCase {
        name: "counted J takes every joined mark along",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma5G0llmb6G0llmc3G04J1G0`ax`bx`cx",
    },
    OracleCase {
        name: "gJ takes the mark of the joined line with its indent",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma3G0gJ1G0`ax",
    },
    OracleCase {
        name: "gJ of an empty line keeps the marks of both",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0ma4G0llmb3G0ddOx<Esc>3G0DgJ1G0`bx",
    },
    OracleCase {
        name: "visual J takes the mark of the joined line along",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma3G0VjJ1G0`ax",
    },
    OracleCase {
        name: "cc keeps the mark of the changed line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0ccxyzw<Esc>1G0`ax",
    },
    OracleCase {
        name: "a counted cc keeps only the first mark",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma4G0llmb6G0llmc3G02ccxyzw<Esc>1G0`ax`cx`bx",
    },
    OracleCase {
        name: "cj keeps the mark of the first line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma5G0llmb3G0cjxyzw<Esc>1G0`ax`bx",
    },
    OracleCase {
        name: "changing a linewise selection keeps the first mark",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma5G0llmb3G0Vjcxyzw<Esc>1G0`ax`bx",
    },
    OracleCase {
        name: "charwise delete keeps the mark of the first line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0vjd1G0`ax",
    },
    OracleCase {
        name: "charwise delete moves the mark of the last line to the first",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0lllllma3G0lllvjd1G0`ax",
    },
    OracleCase {
        name: "charwise delete loses the marks of the middle lines",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma5G0llmb3G0vjjdG0`bx`ax",
    },
    OracleCase {
        name: "charwise delete from column zero keeps the first mark",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma4G0llmb3G0v$d1G0`ax`bx",
    },
    OracleCase {
        name: "charwise delete of an empty line joins its marks",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0ma4G0llmb3G0DvdG0`ax`bx",
    },
    OracleCase {
        name: "charwise change over lines moves the last mark",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0lllllma3G0lllvjcZ<Esc>1G0`ax",
    },
    OracleCase {
        name: "charwise put of several lines moves the marks below",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma1G0vjy3G0llp`ax",
    },
    OracleCase {
        name: "charwise put of a whole line keeps the mark of the split line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma4G0llmb1G0v$y3G0P1G0`ax`bx",
    },
    OracleCase {
        name: "x keeps the column of a mark",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0x`ax",
    },
    OracleCase {
        name: "block delete keeps the columns of marks",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0<C-v>jld1G0`ax",
    },
    OracleCase {
        name: "indenting keeps the column of a mark",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0>>1G0`ax",
    },
    OracleCase {
        name: "visual put of lines loses the marks of the replaced lines",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma5G0llmb1G0yy3G0VpG0`bx`ax",
    },
    OracleCase {
        name: "visual put inside a line moves the marks below",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma1G0yy3G0vp`ax",
    },
    OracleCase {
        name: "undo of a line delete brings the mark back",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0ddu1G0`ax",
    },
    OracleCase {
        name: "redo of a line delete loses the mark again",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0llma3G0ddu<C-r>G0`ax",
    },
    OracleCase {
        name: "undo of a join puts the mark back",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma3G0Ju1G0`ax",
    },
    OracleCase {
        name: "redo of a join takes the mark along again",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma3G0Ju<C-r>1G0`ax",
    },
    OracleCase {
        name: "undo of a charwise delete brings back its marks",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llma5G0llmb3G0vjjdu1G0`ax`bx",
    },
    OracleCase {
        name: "undo of an opened line loses a mark set on it",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "2G0oxyz<Esc>llmauG0`ax",
    },
    OracleCase {
        name: "undo returns a mark moved afterwards to where it was",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "5G0llma3G0dd1G0llmau1G0`ax",
    },
    OracleCase {
        name: "undo keeps a mark set afterwards on another line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0dd4G0llmau1G0`ax",
    },
    OracleCase {
        name: "undo returns a mark that was deleted by name",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "5G0llma3G0dd:delmarks a<CR>u1G0`ax",
    },
    OracleCase {
        name: "undo of a counted put moves the marks back",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "5G0llma1G0yy3G03pu1G0`ax",
    },
    OracleCase {
        name: "last insert mark follows a delete above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0Ax<Esc>1G0dd`^x",
    },
    OracleCase {
        name: "last insert mark is gone with its line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0Ax<Esc>3G0dd1G0`^x",
    },
    OracleCase {
        name: "gi follows a delete above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0lix<Esc>1G0ddgiQ<Esc>",
    },
    OracleCase {
        name: "gi inserts at the cursor when its line is gone",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0Ax<Esc>3G0ddkgiQ<Esc>",
    },
    OracleCase {
        name: "gi inserts at the cursor without an earlier insert",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "j0lgiQ<Esc>",
    },
    OracleCase {
        name: "gv follows a line opened above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "jlvjl<Esc>ggOx<Esc>gvd",
    },
    OracleCase {
        name: "gv follows a delete above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "jlvjl<Esc>ggddgvd",
    },
    OracleCase {
        name: "gv shrinks with a line deleted inside",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "jlvjj<Esc>3G0ddgvd",
    },
    OracleCase {
        name: "gv starts where a deleted first line was",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "jlvjj<Esc>2G0ddgvd",
    },
    OracleCase {
        name: "gv of deleted lines takes the line in their place",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "jlvjj<Esc>2G03ddgvd",
    },
    OracleCase {
        name: "gv grows with a line opened inside",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "jlvj<Esc>2G0oz<Esc>gvd",
    },
    OracleCase {
        name: "gv fails when its start is past the end",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "6G0Vjdgvx",
    },
    OracleCase {
        name: "visual start mark follows a delete above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0Vj<Esc>1G0dd`<lt>x",
    },
    OracleCase {
        name: "exact visual end mark follows a join",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0jllv<Esc>3G0J1G0`>x",
    },
    OracleCase {
        name: "undo of a delete above brings gv back",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "jlvj<Esc>ggddugvd",
    },
    OracleCase {
        name: "undo of a visual put brings back the replaced selection",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "1G0yy3G0vjpugvd",
    },
    OracleCase {
        name: "undo of a linewise visual put brings back the selection",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "1G0yy3G0Vjpugvd",
    },
    OracleCase {
        name: "dot repeat of a visual delete moves the gv selection",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "5G0vll<Esc>1G0Vd.0gvd",
    },
    OracleCase {
        name: "Ctrl-o follows lines inserted above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G06G01G0Ox<Esc><C-o>x",
    },
    OracleCase {
        name: "Ctrl-o twice follows lines inserted above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G06G01G0Ox<Esc><C-o><C-o>x",
    },
    OracleCase {
        name: "Ctrl-i follows lines inserted above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G06G01G0Ox<Esc><C-o><C-o><C-i>x",
    },
    OracleCase {
        name: "backtick backtick follows lines inserted above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G01G0Ox<Esc>``x",
    },
    OracleCase {
        name: "previous position is gone with its line",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G01G03jddkk``x",
    },
    OracleCase {
        name: "Ctrl-o goes to the newer column after a join",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0l1G02jJ1G0<C-o>x",
    },
    OracleCase {
        name: "g; follows lines inserted above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0ix<Esc>1G0Oy<Esc>g;g;x",
    },
    OracleCase {
        name: "g; follows lines deleted above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0ix<Esc>5G0iz<Esc>1G0ddg;g;x",
    },
    OracleCase {
        name: "g; follows a join",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "4G0llxgg0Oq<Esc>4G0Jg;g;g;x",
    },
    OracleCase {
        name: "last change mark stays on the line opened above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "3G0ix<Esc>1G0Oy<Esc>`.x",
    },
    OracleCase {
        name: "a macro jumps back to its mark after inserting above",
        initial_text: "aaa one\n  bbb two\nccc three\n  ddd four\neee five\nfff six\nggg seven\n",
        keys: "qqmagg0Ox<Esc>`axj0q3G0@q",
    },
];
