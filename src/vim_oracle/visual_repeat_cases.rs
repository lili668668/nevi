use super::OracleCase;

/// `.` after a Visual change: the operator again, on a selection of the same
/// size at the cursor (:h visual-repeat).
pub(super) const VISUAL_REPEAT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "characterwise delete takes the same width",
        initial_text: "alpha beta gamma\none two three\n",
        keys: "vlldw.",
    },
    OracleCase {
        name: "a count is ignored",
        initial_text: "abcdefghijklmnop\n",
        keys: "0vld3..",
    },
    OracleCase {
        name: "a count before a linewise repeat is ignored",
        initial_text: "1\n2\n3\n4\n5\n6\n7\n8\n",
        keys: "Vjd2.",
    },
    OracleCase {
        name: "a shorter line gives up its line break",
        initial_text: "abcdefgh\nab\ncd\n",
        keys: "0v3ldj0.",
    },
    OracleCase {
        name: "a change on an empty line takes the line break",
        initial_text: "abcdefgh\n\nxyz\n",
        keys: "0v3lcQ<Esc>j.",
    },
    OracleCase {
        name: "the last line has no line break to give",
        initial_text: "abcdefgh\nxyz\n",
        keys: "0v3ldG$.",
    },
    OracleCase {
        name: "wide characters count their screen columns",
        initial_text: "中文字abc\nabcdefgh\n",
        keys: "0vldj0.",
    },
    OracleCase {
        name: "a width is laid over wide characters by screen column",
        initial_text: "中文字abc\nabcdefgh\n",
        keys: "j0vlldk0.",
    },
    OracleCase {
        name: "over several lines it ends on the same column",
        initial_text: "abcdef\nefghij\nqrstuvw\nmnop\nyz\n",
        keys: "0vjd2j$.",
    },
    OracleCase {
        name: "over several lines it stops at the end of the file",
        initial_text: "abcd\nefgh\nijkl\nmnop\nqrst\n",
        keys: "0lvjjdG0.",
    },
    OracleCase {
        name: "clamped to one line with the cursor past the end column",
        initial_text: "abcd\nefgh\nijkl\nmnop\nqrst\n",
        keys: "0vjdG$.",
    },
    OracleCase {
        name: "linewise takes as many lines",
        initial_text: "1\n2\n3\n4\n5\n6\n7\n8\n",
        keys: "Vjd.",
    },
    OracleCase {
        name: "linewise near the end of the file",
        initial_text: "1\n2\n3\n4\n5\n",
        keys: "V2jdG.",
    },
    OracleCase {
        name: "linewise in an emptied buffer",
        initial_text: "1\n2\n",
        keys: "ggVGd.",
    },
    OracleCase {
        name: "linewise keeps the column the repeat was typed in",
        initial_text: "abcdef\nabcdef\nabcdefgh\n\nabcdefgh\nabcdef\n",
        keys: "Vjdl.",
    },
    OracleCase {
        name: "D on a characterwise selection repeats on lines",
        initial_text: "abcdef\nghijkl\nmnopqr\n",
        keys: "lvlDj.",
    },
    OracleCase {
        name: "X over two lines",
        initial_text: "abcdef\nghijkl\nmnopqr\nstuvwx\n",
        keys: "lvjXj.",
    },
    OracleCase {
        name: "C on a characterwise selection",
        initial_text: "abcdef\nghijkl\nmnopqr\n",
        keys: "lvlCZ<Esc>j.",
    },
    OracleCase {
        name: "R over two lines",
        initial_text: "abcdef\nghijkl\nmnopqr\nstuvwx\n",
        keys: "lvjRZ<Esc>j.",
    },
    OracleCase {
        name: "Del",
        initial_text: "abcdef\nghijkl\n",
        keys: "lvl<Del>j.",
    },
    OracleCase {
        name: "s with its typed text",
        initial_text: "abcdef\nghijkl\n",
        keys: "lvlsZ<Esc>j.",
    },
    OracleCase {
        name: "change across lines",
        initial_text: "abcdef\nghijkl\nmnopqr\nstuvwx\n",
        keys: "lvjcZ<Esc>j.",
    },
    OracleCase {
        name: "toggle case",
        initial_text: "abcd\nefgh\n",
        keys: "vl~j0.",
    },
    OracleCase {
        name: "upper case",
        initial_text: "abc def\nghi jkl\n",
        keys: "viwUj0.",
    },
    OracleCase {
        name: "lower case",
        initial_text: "ABC DEF\nGHI JKL\n",
        keys: "viwuj0.",
    },
    OracleCase {
        name: "gU",
        initial_text: "abc def\nghi jkl\n",
        keys: "viwgUj0.",
    },
    OracleCase {
        name: "gu",
        initial_text: "ABC DEF\nGHI JKL\n",
        keys: "viwguj0.",
    },
    OracleCase {
        name: "replace across lines",
        initial_text: "abcdef\nghijkl\nmnopqr\nstuvwx\n",
        keys: "lvjrxj0.",
    },
    OracleCase {
        name: "replace with a line break",
        initial_text: "abcdef\nghijkl\n",
        keys: "lvlr<CR>j0.",
    },
    OracleCase {
        name: "join counts the selected lines",
        initial_text: "a\nb\nc\nd\ne\nf\ng\nh\n",
        keys: "V2jJj.",
    },
    OracleCase {
        name: "join of a one-line selection",
        initial_text: "a\nb\nc\nd\ne\n",
        keys: "vJ.",
    },
    OracleCase {
        name: "gJ",
        initial_text: "a\n  b\nc\n  d\ne\n",
        keys: "vjgJj.",
    },
    OracleCase {
        name: "a selection made with a text object",
        initial_text: "abcdefgh xx\nabc xx\n",
        keys: "viwdj.",
    },
    OracleCase {
        name: "a selection made with a find",
        initial_text: "abcdef\nxxxxxxx\n",
        keys: "vfcdj0.",
    },
    OracleCase {
        name: "a selection with its ends swapped",
        initial_text: "abcdefgh\nabcdefgh\n",
        keys: "lvllohdj0.",
    },
    OracleCase {
        name: "a selection made with a search",
        initial_text: "abcdef\nabcdef\n",
        keys: "v/c<CR>dj0.",
    },
    OracleCase {
        name: "$ keeps running to the line end",
        initial_text: "abcd\nefghijkl\nmnopqrstu\n",
        keys: "lv$dj0.",
    },
    OracleCase {
        name: "$ over several lines",
        initial_text: "abcd\nefg\nhijklmn\nopqrstuvw\nxyz\n",
        keys: "lvj$dj0l.",
    },
    OracleCase {
        name: "V after $",
        initial_text: "abcd\nefgh\nijkl\nmnop\n",
        keys: "V$dj.",
    },
    OracleCase {
        name: "block takes the same lines and columns",
        initial_text: "abcdefgh\nijklmnop\nqrstuvwx\n",
        keys: "<C-v>jld3.",
    },
    OracleCase {
        name: "block over short lines",
        initial_text: "abcd\nefgh\nijkl\nm\nqrstu\n",
        keys: "<C-v>jlldjj0.",
    },
    OracleCase {
        name: "block near the end of the file",
        initial_text: "abcd\nefgh\nijkl\nmnop\nqrst\n",
        keys: "<C-v>2jldG0.",
    },
    OracleCase {
        name: "block with $ takes every line to its end",
        initial_text: "abcd\nefgh\nij\nklmnopq\nrstuvwxyz\n",
        keys: "<C-v>j$djj0l.",
    },
    OracleCase {
        name: "block repeated after a $ motion runs to the line ends",
        initial_text: "abcdefg\nefghijk\nij\nmnopqrstu\n",
        keys: "<C-v>jldjj0l$.",
    },
    OracleCase {
        name: "block insert",
        initial_text: "abcd\nefgh\nijkl\nmnop\n",
        keys: "<C-v>jIZ<Esc>jj0l.",
    },
    OracleCase {
        name: "block append past short lines",
        initial_text: "abcd\nefgh\nijkl\nm\nqrst\n",
        keys: "<C-v>jlAZ<Esc>jj0l.",
    },
    OracleCase {
        name: "block change",
        initial_text: "abcd\nefgh\nijkl\nmnop\nqrst\n",
        keys: "<C-v>jlcZZ<Esc>jj0.",
    },
    OracleCase {
        name: "block C",
        initial_text: "abcdefgh\nefghijkl\nmnop\nqrst\nuvw\n",
        keys: "l<C-v>jCZ<Esc>jj0.",
    },
    OracleCase {
        name: "block D",
        initial_text: "abcdefgh\nefghijkl\nmnop\nqrst\nuvw\n",
        keys: "l<C-v>jDj0.",
    },
    OracleCase {
        name: "block replace",
        initial_text: "abcd\nefgh\nijkl\nmnop\n",
        keys: "<C-v>jlrxjj0l.",
    },
    OracleCase {
        name: "p repeats as a delete into the unnamed register",
        initial_text: "X\nabcdef ghi\njklmnop\n",
        keys: "yljviwpj0.0p",
    },
    OracleCase {
        name: "P repeats as a delete into the black hole",
        initial_text: "X\nabcdef ghi\njklmnop\n",
        keys: "yljviwPj0.0p",
    },
    OracleCase {
        name: "gp repeats as a delete",
        initial_text: "X\nabcdef ghi\njklmnop\n",
        keys: "yljviwgpj0.0p",
    },
    OracleCase {
        name: "gP keeps what its repeat deletes",
        initial_text: "X\nabcdef ghi\njklmnop\n",
        keys: "yljviwgPj0.0p",
    },
    OracleCase {
        name: "]p repeats as a delete",
        initial_text: "X\nabcdef ghi\njklmnop\n",
        keys: "yljviw]pj0.0p",
    },
    OracleCase {
        name: "]P keeps what its repeat deletes",
        initial_text: "X\nabcdef ghi\njklmnop\n",
        keys: "yljviw]Pj0.0p",
    },
    OracleCase {
        name: "[p keeps what its repeat deletes",
        initial_text: "X\nabcdef ghi\njklmnop\n",
        keys: "yljviw[pj0.0p",
    },
    OracleCase {
        name: "[P keeps what its repeat deletes",
        initial_text: "X\nabcdef ghi\njklmnop\n",
        keys: "yljviw[Pj0.0p",
    },
    OracleCase {
        name: "a put from a named register repeats into the unnamed one",
        initial_text: "X\nabcdef ghi\njklmnop\n",
        keys: "\"ayljviw\"apj0.0p",
    },
    OracleCase {
        name: "linewise put repeats as a linewise delete",
        initial_text: "X\nabc\ndef\nghi\njkl\n",
        keys: "yyjVpj.p",
    },
    OracleCase {
        name: "block put repeats as a block delete",
        initial_text: "X\nabcd\nefgh\nijkl\nmnop\n",
        keys: "ylj<C-v>jlpjj0.",
    },
    OracleCase {
        name: "a named register is written again",
        initial_text: "abcdefgh\nijklmnop\n",
        keys: "vl\"adj0.0\"aP",
    },
    OracleCase {
        name: "a yank leaves the last change alone",
        initial_text: "abcdef\nabcdef\n",
        keys: "xvlyj0.",
    },
    OracleCase {
        name: "an abandoned selection leaves the last change alone",
        initial_text: "abcdef\nabcdef\n",
        keys: "xvlo<Esc>j0.",
    },
    OracleCase {
        name: "a failed find leaves the last change alone",
        initial_text: "abcdef\nabcdef\n",
        keys: "xvfz<Esc>j0.",
    },
    OracleCase {
        name: "a cancelled replace leaves the last change alone",
        initial_text: "abcdef\nabcdef\n",
        keys: "xviwr<Esc><Esc>j0.",
    },
    OracleCase {
        name: "repeating twice",
        initial_text: "abcdefghij\n",
        keys: "vld..",
    },
    OracleCase {
        name: "one undo takes back a repeat",
        initial_text: "abcdef\nabcdef\n",
        keys: "vldj03l.u",
    },
    OracleCase {
        name: "one undo takes back a repeated change",
        initial_text: "abcdef\nabcdef\n",
        keys: "vlcZ<Esc>j0.u",
    },
    OracleCase {
        name: "redo of an undone repeat",
        initial_text: "abcdef\nabcdef\n",
        keys: "vldj0.u<C-r>",
    },
    OracleCase {
        name: "gv does not see the repeat",
        initial_text: "abcdefgh\nabcdefgh\n",
        keys: "vldj0.gv<Esc>",
    },
    OracleCase {
        name: "the '< mark does not see the repeat",
        initial_text: "abcdefgh\nabcdefgh\n",
        keys: "vldj0.`<lt>",
    },
    OracleCase {
        name: "a repeat inside a macro",
        initial_text: "abcdefgh\nabcdefgh\nabcdefgh\nabcdefgh\nabcdefgh\n",
        keys: "qqvldj0.qj0@q",
    },
    OracleCase {
        name: "a Visual change played by a macro is the last change",
        initial_text: "abcd efgh ijkl mnop\n",
        keys: "qqvlcZ<Esc>wq@q.",
    },
    OracleCase {
        name: "a Visual change made after i_CTRL-O",
        initial_text: "abcdefgh\nabcdefgh\n",
        keys: "i<C-o>vld<Esc>j0.",
    },
    OracleCase {
        name: "insert CTRL-E repeats the characters it copied",
        initial_text: "XY\nabcdef\nPQRSTU\n",
        keys: "j0vlc<C-e><C-e><Esc>j0.",
    },
];
