use super::OracleCase;

const TEXT: &str = "abc def ghi\njkl mno pqr\nstu vwx yz\n  ind one\n\nlast line\n";

macro_rules! case {
    ($name:literal, $keys:literal) => {
        OracleCase {
            name: $name,
            initial_text: TEXT,
            keys: $keys,
        }
    };
    ($name:literal, $text:expr, $keys:literal) => {
        OracleCase {
            name: $name,
            initial_text: $text,
            keys: $keys,
        }
    };
}

/// Select mode (`:h Select-mode`), verified against real Neovim.
pub(super) const SELECT_MODE_CASES: &[OracleCase] = &[
    case!("gh starts characterwise select mode", "wgh"),
    case!("gH starts linewise select mode", "jgH"),
    case!("g ctrl-h starts blockwise select mode", "wg<C-h>"),
    case!("g backspace starts blockwise select mode too", "wg<BS>"),
    case!("a count makes gh that many characters wide", "w3gh"),
    case!("a count makes gH that many lines", "2gH"),
    case!("a count makes g ctrl-h that many columns wide", "w3g<C-h>"),
    case!("gh on the last character of a line", "$gh"),
    case!("gh on an empty line", "4jgh"),
    case!("typing on an empty line selected by gh", "4jghX<Esc>"),
    case!(
        "escape leaves select mode and keeps the cursor",
        "wgh<Right><Esc>"
    ),
    case!("ctrl-c leaves select mode", "wgh<Right><C-c>"),
    case!("control left bracket leaves select mode", "wgh<Right><C-[>"),
    case!("ctrl-z leaves nothing selected in the text", "wgh<C-z>x"),
    case!(
        "a typed letter replaces the selected character",
        "wghX<Esc>"
    ),
    case!(
        "typing goes on after the first letter",
        "wgh<Right><Right>XYZ<Esc>"
    ),
    case!("digits and motions are typed text", "gh2jlv<Esc>"),
    case!(
        "enter replaces the selection with a line break",
        "wgh<CR><Esc>"
    ),
    case!(
        "ctrl-j replaces the selection with a line break",
        "wgh<C-j><Esc>"
    ),
    case!(
        "ctrl-m replaces the selection with a line break",
        "wgh<C-m><Esc>"
    ),
    case!("tab does not replace the selection", "wgh<Tab><Esc>"),
    case!(
        "backspace deletes the selection and ends in normal mode",
        "wgh<Right><BS>"
    ),
    case!("ctrl-h deletes the selection", "wgh<Right><C-h>"),
    case!("delete deletes the selection", "wgh<Right><Del>"),
    case!(
        "backspace on selected lines deletes the lines",
        "jgH<Down><BS>"
    ),
    case!(
        "backspace deletes a selected block",
        "wg<C-h><Down><Right><BS>"
    ),
    case!("delete deletes a selected block", "wg<C-h><Down><Del>"),
    case!(
        "typing over lines takes the last line break with them",
        "jgHX<Esc>"
    ),
    case!(
        "typing over two lines and going on",
        "gH<Down>new<CR>text<Esc>"
    ),
    case!("typing over lines selected upwards", "2jgH<Up>X<Esc>"),
    case!(
        "typing over the last line has no line break to take",
        "GgHX<Esc>"
    ),
    case!("typing over every line", "gH<C-End>X<Esc>"),
    case!(
        "typing over a block goes on every line",
        "wg<C-h><Down><Down><Right>XY<Esc>"
    ),
    case!(
        "enter over a block is not repeated on the other lines",
        "wg<C-h><Down><CR><Esc>"
    ),
    case!(
        "typing over a block that reaches the line ends",
        "wg<C-h><Down><Down><End>X<Esc>"
    ),
    case!(
        "ctrl-w works in what was typed over the selection",
        "ghfoo bar<C-w><Esc>"
    ),
    case!("ctrl-t indents what was typed over lines", "gHX<C-t><Esc>"),
    case!(
        "typing over a selection is one undo step",
        "wgh<Right>XY<Esc>u"
    ),
    case!("redo puts the typed text back", "wgh<Right>XY<Esc>u<C-r>"),
    case!(
        "dot types over a selection of the same size",
        "gh<Right>X<Esc>j0."
    ),
    case!(
        "dot after typing over lines selects the same width",
        "gHXY<Esc>j."
    ),
    case!("dot after typing over a block", "g<C-h><Down>X<Esc>2j."),
    case!("dot after deleting a selection", "gh<Right><BS>j."),
    case!("dot after deleting selected lines", "gH<BS>."),
    case!(
        "a count before dot after typing over",
        "gh<Right>X<Esc>j02."
    ),
    case!("undo of deleting a selection", "wgh<Right><Del>u"),
    case!(
        "the replaced text goes into the small delete register",
        "wgh<Right>X<Esc>$p"
    ),
    case!(
        "the replaced lines go into the numbered register",
        "gH<BS>G\"1p"
    ),
    case!(
        "a delete leaves the yank register alone",
        "yiwwgh<Right><BS>\"0p"
    ),
    case!(
        "ctrl-r names the register for the replaced text",
        "wgh<Right><C-r>aX<Esc>$\"ap"
    ),
    case!(
        "ctrl-r names the register for a deleted selection",
        "wgh<Right><C-r>a<BS>$\"ap"
    ),
    case!(
        "the black hole register keeps the unnamed one",
        "yiwwgh<Right><C-r>_X<Esc>$p"
    ),
    case!(
        "the chosen register stays for the next selection",
        "gh<C-r>aX<Esc>wghY<Esc>$\"ap"
    ),
    case!(
        "ctrl-r with a quote goes back to the unnamed register",
        "gh<C-r>aX<Esc>wgh<C-r><Esc>Y<Esc>$\"ap"
    ),
    case!(
        "dot does not use the register chosen with ctrl-r",
        "gh<C-r>aX<Esc>j0.$\"ap"
    ),
    case!(
        "the selection marks survive typing over",
        "wgh<Right><Right>X<Esc>`<lt>x"
    ),
    case!(
        "the end mark after typing over",
        "wgh<Right><Right>X<Esc>`>x"
    ),
    case!(
        "the change marks cover the typed text",
        "wgh<Right>XYZW<Esc>`[x`]x"
    ),
    case!(
        "gv after select mode gives a visual selection",
        "wgh<Right><Esc>0gvd"
    ),
    case!("gv after typing over lines selects lines", "gHX<Esc>jgvd"),
    case!(
        "gv in select mode goes back to the area before",
        "wvlv0gh<C-o>gvd<Esc>"
    ),
    case!("right extends the selection", "gh<Right><Right>X<Esc>"),
    case!(
        "left extends the selection backwards",
        "wgh<Left><Left>X<Esc>"
    ),
    case!("down extends the selection", "wgh<Down>X<Esc>"),
    case!("up extends the selection", "jwgh<Up>X<Esc>"),
    case!("end selects to the end of the line", "wgh<End>X<Esc>"),
    case!("home selects to the start of the line", "wgh<Home>X<Esc>"),
    case!(
        "control end selects to the end of the file",
        "jwgh<C-End>X<Esc>"
    ),
    case!(
        "control home selects back to the first line",
        "2jwgh<C-Home>X<Esc>"
    ),
    case!("shift right extends by a WORD", "gh<S-Right>X<Esc>"),
    case!("control right extends by a WORD", "gh<C-Right>X<Esc>"),
    case!("shift left extends back by a WORD", "2wgh<S-Left>X<Esc>"),
    case!("control left extends back by a WORD", "2wgh<C-Left>X<Esc>"),
    case!(
        "shift end selects to the end of the line",
        "wgh<S-End>X<Esc>"
    ),
    case!(
        "shift home selects to the start of the line",
        "wgh<S-Home>X<Esc>"
    ),
    case!("control down extends by a line", "wgh<C-Down>X<Esc>"),
    case!("control up extends by a line", "jwgh<C-Up>X<Esc>"),
    case!("page down extends the selection", "gh<PageDown>X<Esc>"),
    case!(
        "page up extends the selection",
        "Gghh<Esc>Ggh<PageUp>X<Esc>"
    ),
    case!("shift down pages in select mode", "gh<S-Down>X<Esc>"),
    case!(
        "ctrl-n moves down and stays in select mode",
        "wgh<C-n>X<Esc>"
    ),
    case!(
        "ctrl-p moves up and stays in select mode",
        "jwgh<C-p>X<Esc>"
    ),
    case!(
        "ctrl-v turns a selection into a visual block",
        "wgh<C-v><Down>d"
    ),
    case!("ctrl-q does what ctrl-v does", "wgh<C-q><Down>d"),
    case!("ctrl-a adds as in visual mode", "a 1 2\n", "wgh<C-a>"),
    case!("ctrl-x subtracts as in visual mode", "a 1 2\n", "wgh<C-x>"),
    case!("ctrl-l does nothing", "wgh<C-l>X<Esc>"),
    case!(
        "ctrl-w beeps and the next key still replaces",
        "wgh<C-w>X<Esc>"
    ),
    case!("ctrl-g turns visual mode into select mode", "wve<C-g>"),
    case!("ctrl-g twice is visual mode again", "wve<C-g><C-g>d"),
    case!(
        "typing after ctrl-g replaces the selection",
        "wve<C-g>X<Esc>"
    ),
    case!("ctrl-g keeps a linewise selection linewise", "Vj<C-g>"),
    case!("ctrl-g keeps a block a block", "w<C-v>j<C-g>"),
    case!("gh in characterwise visual mode ends it", "wvlgh"),
    case!(
        "gH in characterwise visual mode selects lines",
        "wvlgHX<Esc>"
    ),
    case!("gh in linewise visual mode selects characters", "Vjgh"),
    case!("g ctrl-h in visual mode selects a block", "vjg<C-h>X<Esc>"),
    case!("v in select mode is typed text", "wghv<Esc>"),
    case!("ctrl-n in visual mode moves down", "wv<C-n>d"),
    case!("ctrl-p in visual mode moves up", "jwv<C-p>d"),
    case!("a count before ctrl-n in visual mode", "v2<C-n>d"),
    case!("shift right in visual mode moves a WORD", "v<S-Right>d"),
    case!(
        "control left in visual mode moves back a WORD",
        "2wv<C-Left>d"
    ),
    case!(
        "control end in visual mode selects to the end",
        "jwv<C-End>d"
    ),
    case!(
        "control home in visual mode keeps the column",
        "2jwv<C-Home>d"
    ),
    case!(
        "ctrl-o runs one motion and returns to select mode",
        "gh<C-o>wX<Esc>"
    ),
    case!("ctrl-o with a count", "gh<C-o>2wX<Esc>"),
    case!("ctrl-o with a command of two keys", "gh<C-o>fgX<Esc>"),
    case!(
        "ctrl-o o swaps the ends and returns",
        "wgh<Right><C-o>o<Left>X<Esc>"
    ),
    case!(
        "ctrl-o with a command that ends visual mode",
        "wgh<Right><C-o>dix<Esc>"
    ),
    case!("ctrl-o with a search", "gh<C-o>/mno<CR>X<Esc>"),
    case!(
        "ctrl-o with a failing search still returns",
        "gh<C-o>/nothing<CR>X<Esc>"
    ),
    case!(
        "ctrl-o with a failing motion still returns",
        "gh<C-o>fZX<Esc>"
    ),
    case!(
        "ctrl-o cancelled by escape in an argument",
        "gh<C-o>f<Esc>X<Esc>"
    ),
    case!("ctrl-o V keeps select mode on lines", "gh<C-o>VX<Esc>"),
    case!(
        "ctrl-o ctrl-g goes to select mode and back",
        "gh<C-o><C-g>X<Esc>"
    ),
    case!("select mode started from insert mode", "i<C-o>gh"),
    case!(
        "typing over a selection from insert mode resumes it",
        "i<C-o>gh<Right>XY<Esc>"
    ),
    case!(
        "undo after typing over from insert mode takes two steps",
        "i<C-o>gh<Right>XY<Esc>u"
    ),
    case!(
        "dot after typing over from insert mode types again",
        "i<C-o>gh<Right>XY<Esc>j."
    ),
    case!(
        "backspace in select mode from insert mode returns to it",
        "i<C-o>gh<Right><BS>Z<Esc>"
    ),
    case!(
        "escape in select mode from insert mode returns to it",
        "i<C-o>gh<Esc>Z<Esc>"
    ),
    case!(
        "typing over from replace mode goes on replacing",
        "R<C-o>ghXY<Esc>"
    ),
    case!(
        "typing over a block from insert mode stays on one line",
        "i<C-o>g<C-h><Down>X<Esc>"
    ),
    case!("a macro records and replays typing over", "qqghX<Esc>jq0@q"),
    case!("a macro records and replays ctrl-g", "qqve<C-g>X<Esc>jq0@q"),
    case!(
        "a macro of register text starts select mode",
        "ghZ\u{1b}\nabc def ghi\nx\n",
        "\"qy$j@q"
    ),
    case!(
        "q in select mode is typed while recording",
        "qaghq<Esc>qj@a"
    ),
    case!(
        "normal gh leaves select mode for the next key",
        ":normal gh<CR>X<Esc>"
    ),
    case!(
        "normal with a range types over each line",
        ":1,3normal ghX<CR>"
    ),
    case!(
        "global with normal types over each match",
        ":g/o/normal ghX<CR>"
    ),
    case!("normal gH replaces a whole line", ":2normal gHX<CR>"),
    case!(
        "ctrl-q in visual mode turns the selection into a block",
        "wv<C-q>jd"
    ),
    case!("ctrl-m in visual mode moves to the next line", "wv<C-m>d"),
    case!("a failing motion in select mode is typed text", "ghfZ<Esc>"),
    case!(
        "a macro stops at a tab in select mode",
        "gh\tZ\u{1b}\nabc def ghi\nx\n",
        "\"qy$j@q"
    ),
    case!(
        "a macro goes on after ctrl-l in select mode",
        "gh\u{c}Z\u{1b}\nabc def ghi\nx\n",
        "\"qy$j@q"
    ),
];
