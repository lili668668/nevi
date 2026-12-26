use super::OracleCase;

/// `p`, `P`, `gp`, `gP`, `]p` and `[p` over a Visual selection. Later keys
/// read back registers and marks through the text and the cursor.
pub(super) const VISUAL_PUT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "lines into the middle of a line split it",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wviwp",
    },
    OracleCase {
        name: "lines over the start of a line leave an empty half",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0viwp",
    },
    OracleCase {
        name: "lines over the end of a line leave an empty half",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wwviwp",
    },
    OracleCase {
        name: "lines over a whole line without its break",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0vg_p",
    },
    OracleCase {
        name: "lines over a selection with the line break",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wv$p",
    },
    OracleCase {
        name: "lines over a selection across lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wvjp",
    },
    OracleCase {
        name: "lines over an empty line",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy6G0vp",
    },
    OracleCase {
        name: "lines over the last line and its break",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yyG0v$p",
    },
    OracleCase {
        name: "several indented lines put the cursor on the first nonblank",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "2G0Vjy4G0wviwp",
    },
    OracleCase {
        name: "P puts lines inside a line too",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wviwP",
    },
    OracleCase {
        name: "visual gp leaves the cursor after put lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wviwgp",
    },
    OracleCase {
        name: "visual gP leaves the cursor after put lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wviwgP",
    },
    OracleCase {
        name: "visual gp leaves the cursor after put characters",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0wviwgp",
    },
    OracleCase {
        name: "visual gp after put characters spanning lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "2Gwvjy4G0wviwgp",
    },
    OracleCase {
        name: "visual P keeps the unnamed register",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0wviwPG0$p",
    },
    OracleCase {
        name: "visual gP does not keep the unnamed register",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0wviwgPG0$p",
    },
    OracleCase {
        name: "visual bracket put does not keep the unnamed register",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0wviw[PG0$p",
    },
    OracleCase {
        name: "visual gp from a named register",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "\"ayiw4G0wviw\"agpG0$p",
    },
    OracleCase {
        name: "visual put from an appended register",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "\"ayiwj\"Ayiw4G0wviw\"agpG0$p",
    },
    OracleCase {
        name: "visual gp from the black hole register",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0wviw\"_gpG0$p",
    },
    OracleCase {
        name: "visual gp from an empty register only deletes",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0wviw\"zgpG0$p",
    },
    OracleCase {
        name: "visual bracket put from a numbered register",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiwjdd4G0wviw\"1]pG0$p",
    },
    OracleCase {
        name: "visual gp over lines goes to the line after",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0Vgp",
    },
    OracleCase {
        name: "visual gp over the last line stays on it",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yyG0Vgp",
    },
    OracleCase {
        name: "visual gp over every line stops at the last character",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiwggVGgp",
    },
    OracleCase {
        name: "charwise text ending in a break keeps it over lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "4G0v$yjVp",
    },
    OracleCase {
        name: "angle mark after a visual put is the start of the new text",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wviwp`<lt>",
    },
    OracleCase {
        name: "angle mark after a visual put is the end of the new text",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wviwp`>",
    },
    OracleCase {
        name: "bracket mark after a visual put is the start of the new text",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0wviwp`[",
    },
    OracleCase {
        name: "gv after a visual put selects the new text",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0wviwpgvd",
    },
    OracleCase {
        name: "gv after lines into a line stays characterwise",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wviwpgvd",
    },
    OracleCase {
        name: "gv after a linewise visual put selects the new lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "2G0Vjy4G0Vpgvd<Esc>0",
    },
    OracleCase {
        name: "one undo takes back a visual gp",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wviwgpu",
    },
    OracleCase {
        name: "one undo takes back lines put over a block",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0w<C-v>jlpu",
    },
    OracleCase {
        name: "redo of lines put over a block",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0w<C-v>jlpu<C-r>",
    },
    OracleCase {
        name: "visual bracket put shifts lines to the indent of the split line",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "2G0Vjy4G0wviw]p",
    },
    OracleCase {
        name: "visual bracket put above behaves like below inside a line",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "2G0Vjy4G0wviw[p",
    },
    OracleCase {
        name: "visual bracket put over lines takes the next line's indent",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy3G0V]P",
    },
    OracleCase {
        name: "visual bracket put of lines over lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "2G0Vjy4G0V]p",
    },
    OracleCase {
        name: "visual bracket put of characters spanning lines over lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "2Gwvjy4G0V[P",
    },
    OracleCase {
        name: "visual bracket put of characters",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0wviw]p",
    },
    OracleCase {
        name: "block put of characters ends on the last one",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0w<C-v>jlp",
    },
    OracleCase {
        name: "block gp of characters",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yiw4G0w<C-v>jlgp",
    },
    OracleCase {
        name: "block put of lines goes below the cursor line",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0w<C-v>jlp",
    },
    OracleCase {
        name: "block P of lines goes above the block",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0w<C-v>jlP",
    },
    OracleCase {
        name: "block gp of lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0w<C-v>jlgp",
    },
    OracleCase {
        name: "block gP of lines",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0w<C-v>jlgP",
    },
    OracleCase {
        name: "block P of lines below a line the block ended",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy4G0wwl<C-v>j$P",
    },
    OracleCase {
        name: "block bracket put takes the cursor line's indent",
        initial_text: "XX yy\n  ind one\n    ind two\none two three\nalpha beta\n\nlast line\n",
        keys: "yy2G0w<C-v>jl]p",
    },
    OracleCase {
        name: "block put skips lines that end before the block",
        initial_text: "abcdef\ng\n\nmnopqr\n",
        keys: "yiwll<C-v>3jlp",
    },
    OracleCase {
        name: "a linewise put over the only line of an emptied buffer",
        initial_text: "abc\n",
        keys: "yy:%d<CR>Vp",
    },
    OracleCase {
        name: "a charwise selection over an emptied buffer",
        initial_text: "abc\n\ndef\n",
        keys: "yy:%d<CR>vp",
    },
    OracleCase {
        name: "a block over an emptied buffer",
        initial_text: "abc\n",
        keys: "yy:%d<CR><C-v>p",
    },
    OracleCase {
        name: "a counted linewise put into an empty buffer",
        initial_text: "\n",
        keys: "yyVG3p",
    },
    OracleCase {
        name: "undo after a put into an emptied buffer",
        initial_text: "abc\n\ndef\n",
        keys: "ggVGyggVGdVpu",
    },
    OracleCase {
        name: "deleting in an emptied buffer keeps the registers",
        initial_text: "abc\ndef\n",
        keys: "yl:%d<CR>ddp",
    },
    OracleCase {
        name: "Visual delete in an emptied buffer keeps the registers",
        initial_text: "abc\ndef\n",
        keys: "yl:%d<CR>Vdp",
    },
    OracleCase {
        name: "the last inserted text before any insert keeps the selection",
        initial_text: "    abc def\nsecond line\nthird\n",
        keys: "wlvll\".px",
    },
    OracleCase {
        name: "the last inserted text before any insert keeps the block",
        initial_text: "    abc def\nsecond line\nthird\n",
        keys: "wl<C-v>j\".px",
    },
    OracleCase {
        name: "the last inserted text before any insert empties whole lines",
        initial_text: "    abc def\nsecond line\nthird\n",
        keys: "wlVj\".pj",
    },
    OracleCase {
        name: "adjusting a put whose last line is empty indents the rest of the line",
        initial_text: "x\n\n    abc def\n  ghi\nlast\n",
        keys: "ggv$yjj0w]p",
    },
    OracleCase {
        name: "adjusting a Visual put whose last line is empty",
        initial_text: "x\n\n    abc def\n  ghi\nlast\n",
        keys: "ggv$yjj0wvll]p",
    },
    OracleCase {
        name: "adjusting a counted put whose last line is empty",
        initial_text: "x\n\n    abc def\n  ghi\nlast\n",
        keys: "ggvjyjj0w2]p",
    },
    OracleCase {
        name: "adjusting a block put whose last line is empty",
        initial_text: "x\n\n    abc def\n  ghi\nlast\n",
        keys: "ggv$yjj0w<C-v>jl]p",
    },
    OracleCase {
        name: "a linewise put of an empty register goes to column one",
        initial_text: "  abcdefgh\n    ijklmnop\n      qrstuvwx\n  yz\n",
        keys: "j5lVj\"zp",
    },
    OracleCase {
        name: "undoing a repeated linewise put of an empty register",
        initial_text: "  abcdefgh\n    ijklmnop\n      qrstuvwx\n  yz\n",
        keys: "4lVjp.u",
    },
];
