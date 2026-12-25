use super::{OracleCase, SCREEN_POSITION_TEXT};

/// Visual-mode operator cases, verified against real Neovim: the case
/// operators in both spellings (`u`/`U`/`~` and `gu`/`gU`/`g~`), `r{char}`,
/// and `J`/`gJ`, across charwise, linewise, and blockwise selections. The
/// cursor position after each operator is part of the snapshot, so these
/// also pin where Vim leaves the cursor.
pub(super) const VISUAL_CASES: &[OracleCase] = &[
    OracleCase {
        name: "visual underscore deletes back to the first nonblank",
        initial_text: "  alpha\n",
        keys: "$v_d",
    },
    OracleCase {
        name: "visual counted underscore extends to the target line",
        initial_text: "alpha\n  beta\ngamma\n",
        keys: "v2_d",
    },
    OracleCase {
        name: "visual zero without a count selects back to column zero",
        initial_text: "  alpha\n",
        keys: "$v0d",
    },
    OracleCase {
        name: "visual count ending in zero extends horizontally",
        initial_text: "abcdefghijklmnop\n",
        keys: "v10ld",
    },
    // Case operators.
    OracleCase {
        name: "visual lowercase charwise",
        initial_text: "ABC DEF\n",
        keys: "lvlu",
    },
    OracleCase {
        name: "visual uppercase linewise",
        initial_text: "abc\ndef\nghi\n",
        keys: "jVjU",
    },
    OracleCase {
        name: "visual uppercase linewise from mid column",
        initial_text: "abc\ndef\n",
        keys: "lVjU",
    },
    OracleCase {
        name: "visual toggle case block",
        initial_text: "aBc\nDeF\nghi\n",
        keys: "l<C-v>j~",
    },
    OracleCase {
        name: "visual toggle case across lines",
        initial_text: "abc\ndef\n",
        keys: "lvj~",
    },
    OracleCase {
        name: "visual g-lowercase charwise",
        initial_text: "ABC DEF\n",
        keys: "wvlgu",
    },
    OracleCase {
        name: "visual g-uppercase linewise",
        initial_text: "abc\ndef\n",
        keys: "VjgU",
    },
    OracleCase {
        name: "visual g-toggle case charwise",
        initial_text: "aBc dEf\n",
        keys: "v$g~",
    },
    OracleCase {
        name: "visual g-uppercase block",
        initial_text: "abc\ndef\nghi\n",
        keys: "l<C-v>jlgU",
    },
    // r{char} replaces every selected character.
    OracleCase {
        name: "visual replace charwise",
        initial_text: "abcdef\n",
        keys: "lvlrx",
    },
    OracleCase {
        name: "visual replace across lines keeps newlines",
        initial_text: "abc\ndef\n",
        keys: "lvjrx",
    },
    OracleCase {
        name: "visual replace linewise",
        initial_text: "ab cd\nef\nx\n",
        keys: "Vjr-",
    },
    OracleCase {
        name: "visual replace block",
        initial_text: "abcd\nefgh\nijkl\n",
        keys: "l<C-v>jlrx",
    },
    OracleCase {
        name: "visual replace block skips short lines",
        initial_text: "abcd\nef\nijkl\n",
        keys: "ll<C-v>jjlrx",
    },
    OracleCase {
        name: "visual replace with multibyte char",
        initial_text: "abc\n",
        keys: "vlré",
    },
    OracleCase {
        name: "visual replace then undo",
        initial_text: "abcdef\n",
        keys: "vllrxu",
    },
    // J and gJ join the selected lines, at least two.
    OracleCase {
        name: "visual join two lines",
        initial_text: "one\ntwo\nthree\n",
        keys: "VjJ",
    },
    OracleCase {
        name: "visual join three lines",
        initial_text: "one\ntwo\nthree\nfour\n",
        keys: "VjjJ",
    },
    OracleCase {
        name: "visual join single line selection joins with next",
        initial_text: "one\ntwo\nthree\n",
        keys: "VJ",
    },
    OracleCase {
        name: "visual join charwise across lines",
        initial_text: "one\ntwo\nthree\n",
        keys: "lvjJ",
    },
    OracleCase {
        name: "visual join strips leading whitespace",
        initial_text: "one\n    two\n",
        keys: "VjJ",
    },
    OracleCase {
        name: "visual join without spaces keeps whitespace",
        initial_text: "one\n    two\n",
        keys: "VjgJ",
    },
    OracleCase {
        name: "visual join on last line does nothing",
        initial_text: "one\ntwo\n",
        keys: "jVJ",
    },
    OracleCase {
        name: "visual join then undo",
        initial_text: "one\ntwo\nthree\n",
        keys: "VjjJu",
    },
    // Block `O` and `o` keep the cursor on its line. Vim moves both corners
    // with coladvance, so a corner never lands past the end of a short line.
    OracleCase {
        name: "visual block O onto an empty line",
        initial_text: "hello world\n\n",
        keys: "w<C-v>jO",
    },
    OracleCase {
        name: "visual block O then o from an empty line",
        initial_text: "h\u{e9}llo w\u{f6}rld\n\n",
        keys: "wVj<C-v>oOo",
    },
    OracleCase {
        name: "visual block O then o onto a short line",
        initial_text: "ab\nabcdefgh\n",
        keys: "<C-v>jllllllOo",
    },
    OracleCase {
        name: "visual block O keeps the block width",
        initial_text: "hello world\n\nhello world\n",
        keys: "w<C-v>jjOd",
    },
    OracleCase {
        name: "visual block O twice returns to the start",
        initial_text: "abcdef\nabcdef\n",
        keys: "l<C-v>jllOO",
    },
    // Uppercase Visual operators: Y, D, X, C, R, P.
    OracleCase {
        name: "visual uppercase yank charwise yanks whole lines",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "llvjYGp",
    },
    OracleCase {
        name: "visual uppercase yank linewise",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "lVjYGp",
    },
    OracleCase {
        name: "visual block Y yanks block",
        initial_text: "aXc\naXd\n123\n456\n",
        keys: "l<C-v>jYjj<C-v>jP",
    },
    OracleCase {
        name: "visual uppercase yank moves cursor to start of first yanked line",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "jllvjY",
    },
    OracleCase {
        name: "visual uppercase D charwise deletes whole lines",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "llvjD",
    },
    OracleCase {
        name: "visual uppercase D linewise",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "jVD",
    },
    OracleCase {
        name: "visual block D deletes from left edge to line end",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "ll<C-v>jlD",
    },
    OracleCase {
        name: "visual block D skips short lines",
        initial_text: "abcdef\nx\nghijkl\n",
        keys: "ll<C-v>jjD",
    },
    OracleCase {
        name: "visual block D then undo",
        initial_text: "abcdef\nx\nghijkl\n",
        keys: "ll<C-v>jjDu",
    },
    OracleCase {
        name: "visual uppercase D then undo",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "llvjDu",
    },
    OracleCase {
        name: "visual uppercase X charwise deletes whole lines",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "llvjX",
    },
    OracleCase {
        name: "visual uppercase X linewise",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "jVjX",
    },
    OracleCase {
        name: "visual block X deletes block",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "ll<C-v>jX",
    },
    OracleCase {
        name: "visual uppercase C charwise changes whole lines",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "llvjCdone<Esc>",
    },
    OracleCase {
        name: "visual uppercase C linewise",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "VjCdone<Esc>",
    },
    OracleCase {
        name: "visual uppercase C then undo",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "VjCdone<Esc>u",
    },
    OracleCase {
        name: "visual block C changes from left edge to line end across block",
        initial_text: "alpha\nbravo\ncharlie\n",
        keys: "l<C-v>jjCXY<Esc>",
    },
    OracleCase {
        name: "visual block C with empty insert deletes to line end",
        initial_text: "alpha\nbravo\n",
        keys: "ll<C-v>jC<Esc>",
    },
    OracleCase {
        name: "visual block C skips short lines",
        initial_text: "abcdef\nx\nghijkl\n",
        keys: "ll<C-v>jjCXY<Esc>",
    },
    OracleCase {
        name: "visual block C appends to line ending at left edge",
        initial_text: "abcdef\nab\nghijkl\n",
        keys: "ll<C-v>jjCXY<Esc>",
    },
    OracleCase {
        name: "visual block c skips short lines",
        initial_text: "abcdef\nx\nghijkl\n",
        keys: "ll<C-v>jjcXY<Esc>",
    },
    OracleCase {
        name: "visual block c appends to line ending at left edge",
        initial_text: "abcdef\nab\nghi\n",
        keys: "ll<C-v>jjcXY<Esc>",
    },
    OracleCase {
        name: "visual uppercase R charwise changes whole lines",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "llvjRdone<Esc>",
    },
    OracleCase {
        name: "visual uppercase R linewise",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "VjRdone<Esc>",
    },
    OracleCase {
        name: "visual block R changes whole lines",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "l<C-v>jRdone<Esc>",
    },
    OracleCase {
        name: "visual uppercase R then undo",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "VjRdone<Esc>u",
    },
    OracleCase {
        name: "visual uppercase P charwise keeps unnamed register",
        initial_text: "one two three\n",
        keys: "yiwwvePwveP",
    },
    OracleCase {
        name: "visual uppercase P keeps unnamed register for normal paste",
        initial_text: "one two\n",
        keys: "yiwwveP$p",
    },
    OracleCase {
        name: "visual uppercase P linewise keeps unnamed register",
        initial_text: "  alpha\n  beta\n  gamma\n",
        keys: "yyjVPjVP",
    },
    OracleCase {
        name: "visual block P keeps unnamed register",
        initial_text: "aXc\naXd\n123\n456\n789\n012\n",
        keys: "l<C-v>jyjj<C-v>jPjj<C-v>jP",
    },
    OracleCase {
        name: "visual uppercase P then undo",
        initial_text: "one two\n",
        keys: "yiwwvePu",
    },
    // `*` and `#` search for the selected text as plain text (Neovim's
    // default `xmap *` / `xmap #`).
    OracleCase {
        name: "visual star searches forward for the selection",
        initial_text: "foo bar\nbar foo\nfoo\n",
        keys: "wviw*",
    },
    OracleCase {
        name: "visual hash searches backward for the selection",
        initial_text: "foo bar\nbar foo\nfoo\n",
        keys: "jviw#",
    },
    OracleCase {
        name: "visual star matches inside longer words",
        initial_text: "foobar\nfoo\nfoobar\n",
        keys: "vll*",
    },
    OracleCase {
        name: "visual star matches punctuation literally",
        initial_text: "a.b\naxb\na.b\n",
        keys: "vll*",
    },
    OracleCase {
        name: "visual star then n repeats the selected text",
        initial_text: "foo bar\nbar foo\nfoo bar\n",
        keys: "wviw*n",
    },
    OracleCase {
        name: "visual hash then n keeps searching backward",
        initial_text: "ab x\nab y\nab z\n",
        keys: "Gvl#n",
    },
    OracleCase {
        name: "visual hash with the cursor on the selection start",
        initial_text: "ab x\nab y\nab z\n",
        keys: "Gvlo#",
    },
    OracleCase {
        name: "visual star with a count skips matches",
        initial_text: "ab\nab\nab\nab\n",
        keys: "vl2*",
    },
    OracleCase {
        name: "visual hash with a count skips matches",
        initial_text: "ab\nab\nab\nab\n",
        keys: "Gvl2#",
    },
    OracleCase {
        name: "visual star leaves the unnamed register alone",
        initial_text: "foo bar\nbar\n",
        keys: "yiwwviw*P",
    },
    OracleCase {
        name: "visual line star searches for the whole line",
        initial_text: "foo\nfoo bar\nfoo\n",
        keys: "V*",
    },
    OracleCase {
        name: "visual star keeps word boundary atoms in the selection literal",
        initial_text: "\\<foo\\> a\nfoo\n\\<foo\\>\n",
        keys: "vE*",
    },
    OracleCase {
        name: "visual star on an empty line keeps the cursor",
        initial_text: "x\n\nfoo\n\ny\n",
        keys: "jv*",
    },
    OracleCase {
        name: "visual hash on the only match stays on the selection",
        initial_text: "foo bar\nbaz\n",
        keys: "wviw#",
    },
    // Visual Block `A` pads short lines to the block's right edge (:h v_b_A).
    OracleCase {
        name: "visual block A pads a short line in the block",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "l<C-v>jjAX<Esc>",
    },
    OracleCase {
        name: "visual block A pads a short line two columns",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "ll<C-v>jjAX<Esc>",
    },
    OracleCase {
        name: "visual block A pads an empty line in the block",
        initial_text: "abcdef\n\nabcdef\n",
        keys: "l<C-v>jjAX<Esc>",
    },
    OracleCase {
        name: "visual block A pads when the short line is the top line",
        initial_text: "a\nabcdef\nabcdef\n",
        keys: "jjl<C-v>kkAX<Esc>",
    },
    OracleCase {
        name: "visual block dollar A appends at each line end without padding",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "l<C-v>jj$AX<Esc>",
    },
    OracleCase {
        name: "visual block A pads when the bottom line reaches the block edge without dollar",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "lllll<C-v>jjAX<Esc>",
    },
    OracleCase {
        name: "visual block dollar A before selecting the block appends at line ends",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "$<C-v>jjAX<Esc>",
    },
    OracleCase {
        name: "visual block I inserts on each line and exits to top left",
        initial_text: "alpha\nbravo\ncharlie\n",
        keys: "l<C-v>jjIXY<Esc>",
    },
    OracleCase {
        name: "visual block A appends after the block edge and exits to top left",
        initial_text: "alpha\nbravo\ncharlie\n",
        keys: "l<C-v>jjlA_<Esc>",
    },
    OracleCase {
        name: "visual block A padding then undo restores whole edit",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "l<C-v>jjAX<Esc>u",
    },
    OracleCase {
        name: "visual block A undo removes padding on the short top line",
        initial_text: "a\nabcdef\nabcdef\n",
        keys: "jjl<C-v>kkAX<Esc>u",
    },
    OracleCase {
        name: "visual block I escapes without moving the cursor",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "l<C-v>jjI<Esc>",
    },
    OracleCase {
        name: "visual block dollar A escapes without moving the cursor",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "l<C-v>jj$A<Esc>",
    },
    OracleCase {
        name: "visual block A uses the effective column on a short line",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "<C-v>llljAX<Esc>",
    },
    OracleCase {
        name: "visual block I uses the effective column on a short line",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "lll<C-v>jIX<Esc>",
    },
    OracleCase {
        name: "visual block dollar A uses each line length on the first line",
        initial_text: "abcdef\na\nabcdef\n",
        keys: "l<C-v>j$AX<Esc>",
    },
    OracleCase {
        name: "visual PageDown scrolls a page",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "v<PageDown>",
    },
    OracleCase {
        name: "visual PageDown extends the selection",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "v<PageDown>d",
    },
    OracleCase {
        name: "visual counted PageDown extends the selection",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "v2<PageDown>d",
    },
    OracleCase {
        name: "visual line PageUp extends the selection",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50GzzV<PageUp>d",
    },
    OracleCase {
        name: "visual block PageDown extends the block",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzzll<C-v>l<PageDown>d",
    },
    OracleCase {
        name: "visual shift down extends the selection",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "v<S-Down>d",
    },
    OracleCase {
        name: "visual counted shift down extends the selection",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "v2<S-Down>d",
    },
    OracleCase {
        name: "visual shift up extends the selection",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gv<S-Up>d",
    },
    OracleCase {
        name: "visual line counted shift up extends the selection",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "GV2<S-Up>d",
    },
    OracleCase {
        name: "visual ctrl-f extends the selection",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "v<C-f>d",
    },
    OracleCase {
        name: "visual counted ctrl-b extends the selection",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "90Gv2<C-b>d",
    },
    OracleCase {
        name: "visual ctrl-d moves half a page",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzzv<C-d>d",
    },
    OracleCase {
        name: "visual counted ctrl-d moves that many lines",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzzv3<C-d>d",
    },
    OracleCase {
        name: "visual counted ctrl-d is remembered",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzzv3<C-d><C-d>d",
    },
    OracleCase {
        name: "visual counted ctrl-u is remembered",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzzv3<C-u><C-u>d",
    },
    OracleCase {
        name: "visual ctrl-d uses the distance set in normal mode",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz3<C-d>v<C-d>d",
    },
    // Find char: f, F, t, T, and the ; and , repeats.
    OracleCase {
        name: "visual f extends through the found character",
        initial_text: "one a two a three a end\n",
        keys: "vfad",
    },
    OracleCase {
        name: "visual counted f extends to the nth match",
        initial_text: "one a two a three a end\n",
        keys: "v2fad",
    },
    OracleCase {
        name: "visual F extends back to the found character",
        initial_text: "one a two a three a end\n",
        keys: "$vFad",
    },
    OracleCase {
        name: "visual counted F extends back to the nth match",
        initial_text: "one a two a three a end\n",
        keys: "$v2Fad",
    },
    OracleCase {
        name: "visual t stops before the found character",
        initial_text: "one a two a three a end\n",
        keys: "vtad",
    },
    OracleCase {
        name: "visual counted t stops before the nth match",
        initial_text: "one a two a three a end\n",
        keys: "v3tad",
    },
    OracleCase {
        name: "visual T stops after the found character",
        initial_text: "one a two a three a end\n",
        keys: "$vTad",
    },
    OracleCase {
        name: "visual counted T stops after the nth match",
        initial_text: "one a two a three a end\n",
        keys: "$v2Tad",
    },
    OracleCase {
        name: "visual t next to its target does not move",
        initial_text: "one a two a three a end\n",
        keys: "vtnd",
    },
    OracleCase {
        name: "visual f takes a digit as the target",
        initial_text: "ab 10 20 30\n",
        keys: "vf1d",
    },
    OracleCase {
        name: "visual f takes zero as the target",
        initial_text: "ab 10 20 30\n",
        keys: "vf0d",
    },
    OracleCase {
        name: "visual counted f takes zero as the target",
        initial_text: "ab 10 20 30\n",
        keys: "v2f0d",
    },
    OracleCase {
        name: "visual f finds punctuation",
        initial_text: "call(a, b) end\n",
        keys: "vf)d",
    },
    OracleCase {
        name: "visual f finds a space",
        initial_text: "one a two a three a end\n",
        keys: "v2f<Space>d",
    },
    OracleCase {
        name: "visual f finds a wide character",
        initial_text: "abc中文def\n",
        keys: "vf中d",
    },
    OracleCase {
        name: "visual f is case sensitive",
        initial_text: "a a A a\n",
        keys: "vfAd",
    },
    OracleCase {
        name: "visual line f moves the cursor",
        initial_text: "one a two a three a end\nsix a ten a red a fox\n",
        keys: "jVfa",
    },
    OracleCase {
        name: "visual line F moves the cursor",
        initial_text: "one a two a three a end\nsix a ten a red a fox\n",
        keys: "j$VFa",
    },
    OracleCase {
        name: "visual block f widens the block",
        initial_text: "one a two a three a end\nsix a ten a red a fox\n",
        keys: "<C-v>jfad",
    },
    OracleCase {
        name: "visual block counted t widens the block",
        initial_text: "one a two a three a end\nsix a ten a red a fox\n",
        keys: "<C-v>j2tad",
    },
    OracleCase {
        name: "visual block T narrows the block",
        initial_text: "one a two a three a end\nsix a ten a red a fox\n",
        keys: "$<C-v>jTad",
    },
    OracleCase {
        name: "visual f without a match keeps the selection",
        initial_text: "one a two a three a end\n",
        keys: "vlfzd",
    },
    OracleCase {
        name: "visual F without a match keeps the selection",
        initial_text: "one a two a three a end\n",
        keys: "wvlFzd",
    },
    OracleCase {
        name: "visual f with too large a count keeps the selection",
        initial_text: "one a two a three a end\n",
        keys: "vl9fad",
    },
    OracleCase {
        name: "visual t without a match stays in visual mode",
        initial_text: "one a two a three a end\n",
        keys: "vltz",
    },
    OracleCase {
        name: "visual f does not search other lines",
        initial_text: "abc\nxyz\n",
        keys: "vlfxd",
    },
    OracleCase {
        name: "visual f cancelled with escape keeps the selection",
        initial_text: "one a two a three a end\n",
        keys: "vlf<Esc>d",
    },
    OracleCase {
        name: "visual t cancelled with ctrl-bracket keeps the selection",
        initial_text: "one a two a three a end\n",
        keys: "vlt<C-[>d",
    },
    OracleCase {
        name: "visual cancelled f drops the count",
        initial_text: "one a two a three a end\n",
        keys: "v3f<Esc>ld",
    },
    OracleCase {
        name: "visual cancelled f keeps the last find",
        initial_text: "one a two a three a end\n",
        keys: "vfaf<Esc>;d",
    },
    OracleCase {
        name: "visual semicolon repeats f",
        initial_text: "one a two a three a end\n",
        keys: "vfa;d",
    },
    OracleCase {
        name: "visual counted semicolon repeats f",
        initial_text: "one a two a three a end\n",
        keys: "vfa2;d",
    },
    OracleCase {
        name: "visual comma repeats f backwards",
        initial_text: "one a two a three a end\n",
        keys: "v3fa,d",
    },
    OracleCase {
        name: "visual counted comma repeats f backwards",
        initial_text: "one a two a three a end\n",
        keys: "v3fa2,d",
    },
    OracleCase {
        name: "visual semicolon repeats F",
        initial_text: "one a two a three a end\n",
        keys: "$vFa;d",
    },
    OracleCase {
        name: "visual comma reverses F",
        initial_text: "one a two a three a end\n",
        keys: "$v3Fa,d",
    },
    OracleCase {
        name: "visual semicolon moves past the adjacent t target",
        initial_text: "one a two a three a end\n",
        keys: "vta;d",
    },
    OracleCase {
        name: "visual counted semicolon counts the adjacent t target",
        initial_text: "one a two a three a end\n",
        keys: "vta2;d",
    },
    OracleCase {
        name: "visual semicolon moves past the adjacent T target",
        initial_text: "one a two a three a end\n",
        keys: "$vTa;d",
    },
    OracleCase {
        name: "visual counted semicolon counts the adjacent T target",
        initial_text: "one a two a three a end\n",
        keys: "$vTa2;d",
    },
    OracleCase {
        name: "visual comma moves past the adjacent t target",
        initial_text: "one a two a three a end\n",
        keys: "$vTa;;,d",
    },
    OracleCase {
        name: "visual comma moves past the adjacent T target",
        initial_text: "one a two a three a end\n",
        keys: "vta;;,d",
    },
    OracleCase {
        name: "visual counted comma after t",
        initial_text: "one a two a three a end\n",
        keys: "v3ta2,d",
    },
    OracleCase {
        name: "visual semicolon without a previous find does nothing",
        initial_text: "one a two a three a end\n",
        keys: "vl;d",
    },
    OracleCase {
        name: "visual comma without a previous find does nothing",
        initial_text: "one a two a three a end\n",
        keys: "vl,d",
    },
    OracleCase {
        name: "visual semicolon repeats a normal mode find",
        initial_text: "one a two a three a end\n",
        keys: "fav;d",
    },
    OracleCase {
        name: "visual semicolon repeats a normal mode till",
        initial_text: "one a two a three a end\n",
        keys: "tav;d",
    },
    OracleCase {
        name: "normal semicolon repeats a visual find",
        initial_text: "one a two a three a end\n",
        keys: "vfa<Esc>;",
    },
    OracleCase {
        name: "normal comma reverses a visual find",
        initial_text: "one a two a three a end\n",
        keys: "v2fa<Esc>,",
    },
    OracleCase {
        name: "visual semicolon repeats a find that failed",
        initial_text: "one a two a three a end\n",
        keys: "vfz<Esc>0v;d",
    },
    OracleCase {
        name: "visual block semicolon repeats f",
        initial_text: "one a two a three a end\nsix a ten a red a fox\n",
        keys: "<C-v>jfa;d",
    },
    OracleCase {
        name: "visual block F leaves the end of line block",
        initial_text: "one a end\ntwo a longer end\n",
        keys: "<C-v>j$Fad",
    },
    OracleCase {
        name: "visual block append after F uses the block edge instead of line ends",
        initial_text: "one a end\ntwo a longer end\n",
        keys: "<C-v>j$FaAX<Esc>",
    },
    OracleCase {
        name: "visual block semicolon leaves the end of line block",
        initial_text: "one a end of the line\ntwo a end\n",
        keys: "fa0<C-v>j$,AX<Esc>",
    },
    OracleCase {
        name: "visual block T that does not move leaves the end of line block",
        initial_text: "abcdefghijklmn\nabcdefgh\n",
        keys: "<C-v>j$TgAX<Esc>",
    },
    OracleCase {
        name: "visual block f without a match keeps the end of line block",
        initial_text: "one a longer end\ntwo a end\n",
        keys: "<C-v>j$fzAX<Esc>",
    },
    OracleCase {
        name: "visual counted G goes to that line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "v2Gd",
    },
    OracleCase {
        name: "visual line counted G goes to that line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "V3Gd",
    },
    OracleCase {
        name: "visual counted gg goes to that line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "v2ggd",
    },
    OracleCase {
        name: "visual block counted G goes to that line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "<C-v>3Gd",
    },
    OracleCase {
        name: "visual counted G extends upward",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "jjV1Gd",
    },
    OracleCase {
        name: "visual counted gg past the end stops at the last line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "v99ggd",
    },
    OracleCase {
        name: "visual counted percent extends to that share of the file",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "v40%d",
    },
    OracleCase {
        name: "visual line counted percent",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "V40%d",
    },
    OracleCase {
        name: "visual block counted percent keeps the column",
        initial_text: "abcdefgh\nab\nabcdefgh\nabcdefgh\nabcdefgh\nabcdefgh\n",
        keys: "lll<C-v>60%d",
    },
    OracleCase {
        name: "visual counted percent keeps the column",
        initial_text: "abcdefgh\nab\nabcdefgh\nabcdefgh\nabcdefgh\nabcdefgh\n",
        keys: "lllv50%d",
    },
    OracleCase {
        name: "visual percent of one is a count",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "jjv1%d",
    },
    OracleCase {
        name: "visual percent above one hundred keeps the selection",
        initial_text: "(ab) c\nd\n",
        keys: "v200%x",
    },
    OracleCase {
        name: "visual counted percent is a jump",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "jlv50%<Esc>kk<C-o>x",
    },
    OracleCase {
        name: "visual gg keeps the column backward",
        initial_text: "abcdefgh\nijklmnop\nqrstuvwx\nyzabcdef\n",
        keys: "jlllvggd",
    },
    OracleCase {
        name: "visual G keeps the column forward",
        initial_text: "abcdefgh\nijklmnop\nqrstuvwx\nyzabcdef\n",
        keys: "lllvGd",
    },
    OracleCase {
        name: "visual counted gg keeps the column",
        initial_text: "abcdefgh\nijklmnop\nqrstuvwx\nyzabcdef\n",
        keys: "jjlllv1ggd",
    },
    OracleCase {
        name: "visual block counted G keeps the column",
        initial_text: "abcdefgh\nijklmnop\nqrstuvwx\nyzabcdef\n",
        keys: "lll<C-v>3Gd",
    },
    OracleCase {
        name: "visual counted G keeps the wanted column across a shorter line",
        initial_text: "abcdefgh\nab\nabcdefgh\nabcdefgh\n",
        keys: "lllllv2Gjd",
    },
    // `$` and motions that end one past the last character.
    OracleCase {
        name: "visual dollar takes the line break",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "llv$d",
    },
    OracleCase {
        name: "visual counted dollar reaches a later line",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "llv2$d",
    },
    OracleCase {
        name: "visual counted dollar past the last line stops on it",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "llv9$d",
    },
    OracleCase {
        name: "visual counted dollar on the last line does not move",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "Gv2$hd",
    },
    OracleCase {
        name: "visual dollar change takes the line break",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$cX<Esc>",
    },
    OracleCase {
        name: "visual dollar yank pastes the line break",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$y$p",
    },
    OracleCase {
        name: "visual put after a dollar change stays characterwise",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$cX<Esc>p",
    },
    OracleCase {
        name: "visual h after dollar leaves an empty line",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$hd",
    },
    OracleCase {
        name: "visual j after dollar stays past the line end",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$jd",
    },
    OracleCase {
        name: "visual two j after dollar stay past the line end",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$jjd",
    },
    OracleCase {
        name: "visual k after dollar stays past the line end",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "jv$kd",
    },
    OracleCase {
        name: "visual swapping ends after dollar keeps the line break",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$od",
    },
    OracleCase {
        name: "visual uppercase after dollar crosses lines",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$gUj",
    },
    OracleCase {
        name: "visual dollar cannot take the last line break",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "G$v$d",
    },
    OracleCase {
        name: "visual dollar on an empty line joins the next",
        initial_text: "\nabc\n",
        keys: "v$d",
    },
    OracleCase {
        name: "visual dollar on the empty last line does nothing",
        initial_text: "abc\n\n",
        keys: "Gv$d",
    },
    OracleCase {
        name: "visual delete after the line break alone joins lines",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "$lvd",
    },
    OracleCase {
        name: "visual replace keeps the selected line break",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$rq",
    },
    OracleCase {
        name: "visual toggle case with a selected line break",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$~",
    },
    OracleCase {
        name: "visual join from past the line end",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$jJ",
    },
    OracleCase {
        name: "visual dedent after dollar clamps the cursor",
        initial_text: "    ab\nabcdefghij\n",
        keys: "$v$<lt>rZ",
    },
    OracleCase {
        name: "visual escape after dollar clamps the cursor",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$<Esc>rZ",
    },
    OracleCase {
        name: "visual j after leaving a dollar selection uses the clamped column",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "v$<Esc>jrZ",
    },
    OracleCase {
        name: "visual linewise dollar then delete keeps the line end",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "V$djrZ",
    },
    OracleCase {
        name: "visual insert after dollar motion b",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$bd",
    },
    OracleCase {
        name: "visual end motion after dollar",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$ed",
    },
    OracleCase {
        name: "visual word motion past the last word takes the line break",
        initial_text: "abc def\n",
        keys: "wvwd",
    },
    OracleCase {
        name: "visual l moves one past the line end",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "lllllllllvd",
    },
    OracleCase {
        name: "visual l past the end takes the line break",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "vllllllllld",
    },
    OracleCase {
        name: "visual j into a shorter line lands past its end",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "lllllvjd",
    },
    OracleCase {
        name: "visual k into a shorter line lands past its end",
        initial_text: "abc\nabcdefgh\nxyz\n",
        keys: "jlllllvkd",
    },
    OracleCase {
        name: "visual column survives a shorter line",
        initial_text: "abcdefgh\nab\nabcdefgh\n",
        keys: "lllllvjjd",
    },
    OracleCase {
        name: "visual l past the end then j",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "lllvlllllljd",
    },
    OracleCase {
        name: "visual j onto an empty line",
        initial_text: "abcdef\n\nxyz\n",
        keys: "lllvjd",
    },
    OracleCase {
        name: "visual multibyte l past the end",
        initial_text: "héllo wörld\n世界\nz\n",
        keys: "jvllllld",
    },
    OracleCase {
        name: "visual G keeps the wanted column",
        initial_text: "abcdefgh\nxx\nabc\n",
        keys: "lllllvGd",
    },
    OracleCase {
        name: "visual gg keeps the wanted column",
        initial_text: "abc\nxx\nabcdefgh\n",
        keys: "GlllllvggrZ",
    },
    OracleCase {
        name: "visual G after dollar stays past the end",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "v$Gd",
    },
    OracleCase {
        name: "visual block dollar deletes every line to its end",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "l<C-v>jj$d",
    },
    OracleCase {
        name: "visual block dollar change",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "l<C-v>j$cX<Esc>",
    },
    OracleCase {
        name: "visual block dollar replace",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "l<C-v>jj$rq",
    },
    OracleCase {
        name: "visual block dollar toggle case",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "l<C-v>jj$~",
    },
    OracleCase {
        name: "visual block dollar uppercase",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "l<C-v>jj$U",
    },
    OracleCase {
        name: "visual block dollar then h ends it",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "<C-v>j$hd",
    },
    OracleCase {
        name: "visual block dollar keeps its end through j",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "<C-v>$jd",
    },
    OracleCase {
        name: "visual block dollar keeps its end through G",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "l<C-v>$Gd",
    },
    OracleCase {
        name: "visual block dollar insert uses the left edge",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "<C-v>j$OIX<Esc>",
    },
    OracleCase {
        name: "visual block insert skips lines left of the block",
        initial_text: "abcdefgh\nab\nabcdefgh\n",
        keys: "llll<C-v>jjIX<Esc>",
    },
    OracleCase {
        name: "visual block over a shorter line without dollar",
        initial_text: "abcdefgh\nab\nabcdefgh\n",
        keys: "llll<C-v>jjd",
    },
    OracleCase {
        name: "visual normal dollar then block stays open ended",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "$<C-v>jjd",
    },
    OracleCase {
        name: "visual block swap ends after dollar",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "l<C-v>j$ohd",
    },
    OracleCase {
        name: "visual gv restores dollar",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$<Esc>jjgvd",
    },
    OracleCase {
        name: "visual gv after a dollar yank",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "v$ygvd",
    },
    OracleCase {
        name: "visual gv restores a dollar block",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "j<C-v>k$<Esc>gvd",
    },
    OracleCase {
        name: "visual gv restores a column past the line end",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "vllllllllll<Esc>jjgvd",
    },
    OracleCase {
        name: "visual dollar selection marks",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "lv$<Esc>jj`>rZ",
    },
    OracleCase {
        name: "visual dollar block marks",
        initial_text: "abcdefgh\nabc\nxyz\n",
        keys: "j<C-v>k$<Esc>`<lt>rZ",
    },
    OracleCase {
        name: "visual star after dollar searches without the line break",
        initial_text: "foo bar\nx foo bar y\nfoo bar\n",
        keys: "v$*",
    },
    OracleCase {
        name: "visual linewise switch after dollar",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "llv$Vd",
    },
    OracleCase {
        name: "visual charwise switch after a linewise dollar",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "llV$vd",
    },
    OracleCase {
        name: "visual block switch after dollar runs to every line end",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "llv$<C-v>jjd",
    },
    OracleCase {
        name: "visual charwise switch after a dollar block",
        initial_text: "abcdef ghi\nsecond line here\nxyz\n",
        keys: "l<C-v>j$vd",
    },
    OracleCase {
        name: "visual space after dollar crosses to the next line",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "v$<Space>d",
    },
    OracleCase {
        name: "visual space past the line end then yank stays characterwise",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "lllllllv<Space>y$p",
    },
    OracleCase {
        name: "visual backspace onto a line end yank stays characterwise",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "jv<BS><BS>y$p",
    },
    OracleCase {
        name: "visual anchor past the line end yank stays characterwise",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "v$o0y$p",
    },
    OracleCase {
        name: "visual g dollar takes the line break",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "vg$y$p",
    },
    OracleCase {
        name: "visual bar past the line end takes the line break",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "v20|jd",
    },
    OracleCase {
        name: "visual gv swaps back to a dollar selection",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "v$<Esc>jjvgvd",
    },
    OracleCase {
        name: "visual gv swap restores dollar for later motions",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "v$<Esc>jjvgvjd",
    },
    OracleCase {
        name: "visual gv restores the wanted column",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "lllllvj<Esc>gvkd",
    },
    OracleCase {
        name: "visual screen bottom motion keeps dollar",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "v$Ld",
    },
    OracleCase {
        name: "visual screen middle motion keeps the wanted column",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "lllllvjMd",
    },
    OracleCase {
        name: "visual k on the first line after dollar selects nothing more",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "$vkd",
    },
    OracleCase {
        name: "visual gk on the first line after dollar selects nothing more",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "$vgkd",
    },
    OracleCase {
        name: "visual ctrl-u on the first line after dollar selects nothing more",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "$v<C-u>d",
    },
    OracleCase {
        name: "visual failed k keeps dollar in effect for the next j",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "$vkjd",
    },
    OracleCase {
        name: "visual dollar delete into a named register puts characterwise",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "v$\"ad\"ap",
    },
    OracleCase {
        name: "visual dollar yank into the unnamed register by name",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "v$\"\"y$p",
    },
    OracleCase {
        name: "visual search while a dollar block is selected",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "<C-v>j$/q<CR>d",
    },
    OracleCase {
        name: "visual cancelled search keeps the dollar block",
        initial_text: "abcdefgh\nabc\nxyz wq\nlonger last line\n",
        keys: "<C-v>j$/<Esc>d",
    },
];
