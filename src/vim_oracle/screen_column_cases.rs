use super::OracleCase;

/// Screen columns: vertical motions aim for them and Visual blocks cover them,
/// with tabs running to the next tab stop and wide characters taking two cells
/// (`:h curswant`, `:h blockwise-visual`), verified against real Neovim.
pub(super) const SCREEN_COLUMN_CASES: &[OracleCase] = &[
    OracleCase {
        name: "j keeps the screen column onto and past a tab",
        initial_text: "abcdefghij\n\tfoo bar\nabcdefghij\nab\n\nabcdefghij\n",
        keys: "5ljrXjrY",
    },
    OracleCase {
        name: "j from a tab counts its last cell in Normal mode",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "ljrX",
    },
    OracleCase {
        name: "k from a tab counts its last cell in Normal mode",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "jj3lkkrX",
    },
    OracleCase {
        name: "f onto a tab wants the tab's last cell",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "f<Tab>jrX",
    },
    OracleCase {
        name: "0 on a leading tab wants the tab's last cell",
        initial_text: "abcdefghij\n\tfoo bar\nabcdefghij\nab\n\nabcdefghij\n",
        keys: "j0jrX",
    },
    OracleCase {
        name: "j lands on the tab covering the column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "j2ljrXjjrY",
    },
    OracleCase {
        name: "j counts wide characters as two cells",
        initial_text: "abcdefghij\n中文字中文\nabcdefghij\n",
        keys: "5ljrXjrY",
    },
    OracleCase {
        name: "k from a wide character wants its first cell",
        initial_text: "abcdefghij\n中文字中文\nabcdefghij\n",
        keys: "jllkrX",
    },
    OracleCase {
        name: "j counts a control character as the two cells it shows",
        initial_text: "abcdefghij\na\u{1}b\u{7f}c\nabcdefghij\n",
        keys: "jllkrX",
    },
    OracleCase {
        name: "j lands on a control character from either of its cells",
        initial_text: "abcdefghij\na\u{1}b\u{7f}c\nabcdefghij\n",
        keys: "2ljrX",
    },
    OracleCase {
        name: "j counts combining characters as no cells",
        initial_text: "abcdefghij\ne\u{301}e\u{301}e\u{301}fgh\nabcdefghij\n",
        keys: "jwwkrX0",
    },
    OracleCase {
        name: "j counts a combining character with its base",
        initial_text: "abcdefghij\ne\u{301}e\u{301}e\u{301}fgh\nabcdefghij\n",
        keys: "4ljrX0",
    },
    OracleCase {
        name: "j counts a zero width space as its six cells",
        initial_text: "abcdefghij\na\u{200b}bc\nabcdefghij\n",
        keys: "7ljrX",
    },
    OracleCase {
        name: "dollar stays at each line end across tabs",
        initial_text: "abcdefghij\n\tfoo bar\nabcdefghij\nab\n\nabcdefghij\n",
        keys: "$jrXjrY",
    },
    OracleCase {
        name: "bar goes to a screen column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "7|rX",
    },
    OracleCase {
        name: "bar inside a tab goes onto it",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "3|rX",
    },
    OracleCase {
        name: "bar keeps its column on a short line",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "7|jrXjrY",
    },
    OracleCase {
        name: "bar on a short line keeps the wanted column",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "j7|jrX",
    },
    OracleCase {
        name: "delete to a bar column is measured on screen",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "d6|",
    },
    OracleCase {
        name: "delete to a bar column inside a tab stops before it",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "d3|",
    },
    OracleCase {
        name: "delete back to a bar column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "$d3|",
    },
    OracleCase {
        name: "change to a bar column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "c6|Q<Esc>",
    },
    OracleCase {
        name: "delete to a bar column past the line end keeps the last character",
        initial_text: "ab\ncd\n",
        keys: "d9|",
    },
    OracleCase {
        name: "gM goes to the middle of the line's cells",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "gMrX",
    },
    OracleCase {
        name: "gM with a percentage counts cells",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "80gMrX",
    },
    OracleCase {
        name: "H M and L keep the screen column",
        initial_text: "abcdefghij\n\tfoo bar\nabcdefghij\nab\n\nabcdefghij\n",
        keys: "5lLrXHrYMrZ",
    },
    OracleCase {
        name: "H keeps the column at the end of lines",
        initial_text: "abcdefghij\n\tfoo bar\nabcdefghij\nab\n\nabcdefghij\n",
        keys: "$jHrX",
    },
    OracleCase {
        name: "Ctrl-d and Ctrl-u keep the screen column",
        initial_text: "abcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\n",
        keys: "20G5l<C-d>rX<C-u>rY",
    },
    OracleCase {
        name: "Ctrl-f and Ctrl-b keep the screen column",
        initial_text: "abcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\nabcdefghij\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n",
        keys: "5l<C-f>rX<C-b>rY",
    },
    OracleCase {
        name: "Ctrl-e keeps the screen column when it drags the cursor",
        initial_text: "abcdefghij\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n\tfoo bar\n",
        keys: "5l<C-e><C-e><C-e>rX",
    },
    OracleCase {
        name: "a percent jump keeps the screen column",
        initial_text: "abcdefghij\n\tfoo bar\nabcdefghij\nab\n\nabcdefghij\n",
        keys: "5l50%rX",
    },
    OracleCase {
        name: "yank moves curswant to the cursor",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "$yyjrX",
    },
    OracleCase {
        name: "yank forgets the column bar wanted",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "j7|yyjrX",
    },
    OracleCase {
        name: "yank on a tab takes its last cell",
        initial_text: "a\tb\nabcdefgh\n",
        keys: "l\"ayljrX",
    },
    OracleCase {
        name: "a failed find keeps the wanted column",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "7|jfzjrX",
    },
    OracleCase {
        name: "dd keeps the screen column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "6|ddrX",
    },
    OracleCase {
        name: "dd on to a shorter line takes curswant from there",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "7|ddrXjrY",
    },
    OracleCase {
        name: "dd after dollar takes curswant from where it lands",
        initial_text: "abc\nabcdefgh\nab\n",
        keys: "$ddjrX",
    },
    OracleCase {
        name: "dj keeps the screen column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "5ldjrX",
    },
    OracleCase {
        name: "delete paragraph keeps the screen column",
        initial_text: "ab\n\nabcdefghij\n\tfoo\n",
        keys: "jj7|daprX",
    },
    OracleCase {
        name: "indent keeps curswant where the cursor lands",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "7|>>jrX",
    },
    OracleCase {
        name: "dot after j repeats at the screen column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "lxj.",
    },
    OracleCase {
        name: "J leaves curswant on the space it puts",
        initial_text: "a\tb\ncd\nabcdefghij\n",
        keys: "JjrX",
    },
    OracleCase {
        name: "leaving insert after dollar takes curswant from the cursor",
        initial_text: "ab\nabcdefgh\n",
        keys: "$a<Esc>jrX",
    },
    OracleCase {
        name: "leaving insert on a tab takes its last cell",
        initial_text: "\tb\nabcdefgh\n",
        keys: "a<Esc>jrX",
    },
    OracleCase {
        name: "insert Down takes curswant from the column typing is in",
        initial_text: "\tab\nabcdefgh\n",
        keys: "2|i<Down>Z<Esc>",
    },
    OracleCase {
        name: "insert Down keeps the column over a short line",
        initial_text: "abcdefgh\nab\nabcdefgh\n",
        keys: "6li<Down><Down>Z<Esc>",
    },
    OracleCase {
        name: "insert Up moves by screen column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "j5li<Up>Z<Esc>",
    },
    OracleCase {
        name: "insert Down onto a tab goes before it",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "j2lki<Down>Z<Esc>",
    },
    OracleCase {
        name: "replace mode Down moves by screen column",
        initial_text: "abcdefgh\n\tfoo\n",
        keys: "5lR<Down>Z<Esc>",
    },
    OracleCase {
        name: "Ctrl-O j keeps its column when typing resumes",
        initial_text: "abcdefgh\n\tab\nabcdefgh\n",
        keys: "5li<C-o>j<Down>Z<Esc>",
    },
    OracleCase {
        name: "Ctrl-E copies the character in the same screen column",
        initial_text: "abcdefgh\nx\ty\n",
        keys: "jla<C-e><Esc>",
    },
    OracleCase {
        name: "visual j from a tab moves by screen column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "lvjd",
    },
    OracleCase {
        name: "starting Visual keeps the column of a tab's last cell",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "lVjd",
    },
    OracleCase {
        name: "visual swap to the start of a selection takes the first cell",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "lvlojd",
    },
    OracleCase {
        name: "visual dollar stays at line ends",
        initial_text: "abcdefghij\n\tfoo bar\nabcdefghij\nab\n\nabcdefghij\n",
        keys: "v$jjd",
    },
    OracleCase {
        name: "Escape from Visual keeps curswant at the line end",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "v$<Esc>jrX",
    },
    OracleCase {
        name: "leaving Visual with v keeps curswant",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "v$vjrX",
    },
    OracleCase {
        name: "Escape past a short line takes curswant from the cursor",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "5lvj<Esc>jrX",
    },
    OracleCase {
        name: "Escape past a short line forgets dollar",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "v$j<Esc>jrX",
    },
    OracleCase {
        name: "toggling linewise Visual off past a short line keeps the wanted column",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "5lVjVjrX",
    },
    OracleCase {
        name: "Escape from Visual past a short line takes the cursor column",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "5lvj<Esc>jrX",
    },
    OracleCase {
        name: "Escape from Visual on a short line forgets the wanted column",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "7|jv<Esc>jrX",
    },
    OracleCase {
        name: "toggling blockwise Visual off keeps the wanted column",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "5l<C-v>j<C-v>jrX",
    },
    OracleCase {
        name: "a window command from Visual keeps the wanted column",
        initial_text: "abcdefghij\nab\nabcdefghij\n",
        keys: "5lvj<C-w><C-c>jrX",
    },
    OracleCase {
        name: "Escape from Visual keeps the wanted column",
        initial_text: "abcdefghij\nabcdefgh\nabcdefghij\n",
        keys: "7lvj<Esc>jrX",
    },
    OracleCase {
        name: "visual bar goes to a screen column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "v7|d",
    },
    OracleCase {
        name: "visual G keeps the screen column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "lvGd",
    },
    OracleCase {
        name: "visual line delete keeps the screen column",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "6|VdrX",
    },
    OracleCase {
        name: "block delete of the lines above one starting with a tab",
        initial_text: "abcdef\nabcdef\n\tabc\n",
        keys: "l<C-v>jjd",
    },
    OracleCase {
        name: "block delete over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjld",
    },
    OracleCase {
        name: "block change over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjlcQ<Esc>",
    },
    OracleCase {
        name: "block yank over itself a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjlygvp",
    },
    OracleCase {
        name: "block replace over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjlrZ",
    },
    OracleCase {
        name: "block case swap over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjl~",
    },
    OracleCase {
        name: "block uppercase over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjlU",
    },
    OracleCase {
        name: "block insert over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjlIQ<Esc>",
    },
    OracleCase {
        name: "block append over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjlAQ<Esc>",
    },
    OracleCase {
        name: "block delete to line ends over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjlD",
    },
    OracleCase {
        name: "block change to line ends over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjlCQ<Esc>",
    },
    OracleCase {
        name: "block dollar delete over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jj$d",
    },
    OracleCase {
        name: "block dollar append over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jj$AQ<Esc>",
    },
    OracleCase {
        name: "block dollar replace over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jj$rZ",
    },
    OracleCase {
        name: "block indent over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjl>",
    },
    OracleCase {
        name: "block dedent over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjl<lt>",
    },
    OracleCase {
        name: "block break over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjlr<CR>",
    },
    OracleCase {
        name: "block single line put over a tab spanning it",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "\"ayw3G0gg2l<C-v>jjl\"ap",
    },
    OracleCase {
        name: "block delete over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjld",
    },
    OracleCase {
        name: "block change over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlcQ<Esc>",
    },
    OracleCase {
        name: "block yank over itself a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlygvp",
    },
    OracleCase {
        name: "block replace over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlrZ",
    },
    OracleCase {
        name: "block case swap over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjl~",
    },
    OracleCase {
        name: "block uppercase over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlU",
    },
    OracleCase {
        name: "block insert over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlIQ<Esc>",
    },
    OracleCase {
        name: "block append over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlAQ<Esc>",
    },
    OracleCase {
        name: "block delete to line ends over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlD",
    },
    OracleCase {
        name: "block change to line ends over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlCQ<Esc>",
    },
    OracleCase {
        name: "block dollar delete over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jj$d",
    },
    OracleCase {
        name: "block dollar append over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jj$AQ<Esc>",
    },
    OracleCase {
        name: "block dollar replace over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jj$rZ",
    },
    OracleCase {
        name: "block indent over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjl>",
    },
    OracleCase {
        name: "block dedent over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjl<lt>",
    },
    OracleCase {
        name: "block break over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlr<CR>",
    },
    OracleCase {
        name: "block single line put over a tab at its left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "\"ayw3G0gg2l<C-v>jjl\"ap",
    },
    OracleCase {
        name: "block delete over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjld",
    },
    OracleCase {
        name: "block change over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlcQ<Esc>",
    },
    OracleCase {
        name: "block yank over itself a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlygvp",
    },
    OracleCase {
        name: "block replace over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlrZ",
    },
    OracleCase {
        name: "block case swap over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjl~",
    },
    OracleCase {
        name: "block uppercase over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlU",
    },
    OracleCase {
        name: "block insert over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlIQ<Esc>",
    },
    OracleCase {
        name: "block append over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlAQ<Esc>",
    },
    OracleCase {
        name: "block delete to line ends over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlD",
    },
    OracleCase {
        name: "block change to line ends over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlCQ<Esc>",
    },
    OracleCase {
        name: "block dollar delete over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jj$d",
    },
    OracleCase {
        name: "block dollar append over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jj$AQ<Esc>",
    },
    OracleCase {
        name: "block dollar replace over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jj$rZ",
    },
    OracleCase {
        name: "block indent over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjl>",
    },
    OracleCase {
        name: "block dedent over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjl<lt>",
    },
    OracleCase {
        name: "block break over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "2l<C-v>jjlr<CR>",
    },
    OracleCase {
        name: "block single line put over a tab at its right edge",
        initial_text: "abcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "\"ayw3G0gg2l<C-v>jjl\"ap",
    },
    OracleCase {
        name: "block delete over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjld",
    },
    OracleCase {
        name: "block change over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjlcQ<Esc>",
    },
    OracleCase {
        name: "block yank over itself wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjlygvp",
    },
    OracleCase {
        name: "block replace over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjlrZ",
    },
    OracleCase {
        name: "block case swap over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjl~",
    },
    OracleCase {
        name: "block uppercase over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjlU",
    },
    OracleCase {
        name: "block insert over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjlIQ<Esc>",
    },
    OracleCase {
        name: "block append over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjlAQ<Esc>",
    },
    OracleCase {
        name: "block delete to line ends over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjlD",
    },
    OracleCase {
        name: "block change to line ends over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjlCQ<Esc>",
    },
    OracleCase {
        name: "block dollar delete over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jj$d",
    },
    OracleCase {
        name: "block dollar append over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jj$AQ<Esc>",
    },
    OracleCase {
        name: "block dollar replace over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jj$rZ",
    },
    OracleCase {
        name: "block indent over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjl>",
    },
    OracleCase {
        name: "block dedent over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjl<lt>",
    },
    OracleCase {
        name: "block break over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "2l<C-v>jjlr<CR>",
    },
    OracleCase {
        name: "block single line put over wide characters cut in half",
        initial_text: "abcdefgh\na中文字bc\nabcdefgh\n",
        keys: "\"ayw3G0gg2l<C-v>jjl\"ap",
    },
    OracleCase {
        name: "block delete over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jld",
    },
    OracleCase {
        name: "block change over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jlcQ<Esc>",
    },
    OracleCase {
        name: "block replace over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jlrZ",
    },
    OracleCase {
        name: "block case swap over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jl~",
    },
    OracleCase {
        name: "block uppercase over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jlU",
    },
    OracleCase {
        name: "block insert over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jlIQ<Esc>",
    },
    OracleCase {
        name: "block append over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jlAQ<Esc>",
    },
    OracleCase {
        name: "block delete to line ends over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jlD",
    },
    OracleCase {
        name: "block change to line ends over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jlCQ<Esc>",
    },
    OracleCase {
        name: "block dollar delete over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3j$d",
    },
    OracleCase {
        name: "block dollar append over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3j$AQ<Esc>",
    },
    OracleCase {
        name: "block dollar replace over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3j$rZ",
    },
    OracleCase {
        name: "block indent over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jl>",
    },
    OracleCase {
        name: "block dedent over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jl<lt>",
    },
    OracleCase {
        name: "block break over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "2l<C-v>3jlr<CR>",
    },
    OracleCase {
        name: "block single line put over short lines",
        initial_text: "abcdefgh\nab\n\nabcdefgh\n",
        keys: "\"ayw3G0gg2l<C-v>3jl\"ap",
    },
    OracleCase {
        name: "block from a tab covers all its cells",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "l<C-v>jd",
    },
    OracleCase {
        name: "block ending on a tab covers all its cells",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "j<C-v>kld",
    },
    OracleCase {
        name: "block with the anchor on a tab",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "l<C-v>jjd",
    },
    OracleCase {
        name: "block with a wide character at a corner",
        initial_text: "abcdefghij\n中文字中文\nabcdefghij\n",
        keys: "j2l<C-v>kd",
    },
    OracleCase {
        name: "block corner swap with o",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "l<C-v>jod",
    },
    OracleCase {
        name: "block corner swap with O goes to the other side",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "2l<C-v>jjlOd",
    },
    OracleCase {
        name: "block corner swap with O across a tab",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "l<C-v>jjOd",
    },
    OracleCase {
        name: "block motion after O keeps the right edge",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "2l<C-v>jlOjd",
    },
    OracleCase {
        name: "block reselect with gv keeps its columns",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjl<Esc>gggvd",
    },
    OracleCase {
        name: "block redo keeps the width in cells",
        initial_text: "abcdefgh\nabcdefgh\nab\tcdef\nabcdefgh\n",
        keys: "l<C-v>lldj.",
    },
    OracleCase {
        name: "block redo on a tab starts at its first cell",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n\tabcdef\n",
        keys: "<C-v>jlrZ2j0.",
    },
    OracleCase {
        name: "block redo of a delete cuts a tab",
        initial_text: "abcdefgh\nabcdefgh\nabcdefgh\nab\tcdef\n",
        keys: "2l<C-v>jld2j.",
    },
    OracleCase {
        name: "block redo of an insert uses the screen column",
        initial_text: "abcdefgh\nabcdefgh\nabcdefgh\nab\tcdef\n",
        keys: "4l<C-v>jIQ<Esc>2j3|.",
    },
    OracleCase {
        name: "block redo of an append uses the block width",
        initial_text: "abcdefgh\nabcdefgh\nabcdefgh\nab\tcdef\n",
        keys: "2l<C-v>jlAQ<Esc>2j0.",
    },
    OracleCase {
        name: "block redo after dollar runs to line ends",
        initial_text: "abcdefghij\n\tfoo bar\nabcdefghij\nab\n\nabcdefghij\n",
        keys: "<C-v>j$d2j.",
    },
    OracleCase {
        name: "block undo restores split tabs",
        initial_text: "abcdefgh\na\tbcd\nabcdefgh\n",
        keys: "2l<C-v>jjldu",
    },
    OracleCase {
        name: "block dedent removes blanks right of its left edge only",
        initial_text: "    abcd\n    abcd\n",
        keys: "2l<C-v>j<lt>",
    },
    OracleCase {
        name: "block indent goes in at the block column",
        initial_text: "abcdefgh\nabcdefgh\nab\n",
        keys: "3l<C-v>jj>",
    },
    OracleCase {
        name: "block indent leaves shorter lines alone",
        initial_text: "abcdefgh\n\nabcdefgh\n",
        keys: "4l<C-v>2j>",
    },
    OracleCase {
        name: "block indent goes after a control character cut by its edge",
        initial_text: "abcdefgh\na\u{1}b\u{7f}cdefgh\nabcdefgh\n",
        keys: "2l<C-v>jj>",
    },
    OracleCase {
        name: "Visual indent takes a count",
        initial_text: "abcdefgh\n\tfoo\nabcdefgh\n",
        keys: "Vj3>",
    },
    OracleCase {
        name: "Visual block indent takes a count",
        initial_text: "abcdefgh\n\tfoo\nabcdefgh\n",
        keys: "2l<C-v>jj2>",
    },
    OracleCase {
        name: "Visual block dedent takes a count",
        initial_text: "          abcdefgh\n            abcdefgh\n          abcdefgh\n",
        keys: "2l<C-v>jj2<lt>",
    },
    OracleCase {
        name: "block put of characters goes in one screen column",
        initial_text: "XY\nabcdefgh\n\tfoo\n中文字串\nx\n\nabcdefgh\n",
        keys: "yljwll<C-v>jjp",
    },
    OracleCase {
        name: "block put of characters skips lines ending left of it",
        initial_text: "XY\nabcdefgh\n\tfoo\n中文字串\nx\n\nabcdefgh\n",
        keys: "yljll<C-v>5jlp",
    },
    OracleCase {
        name: "block put of characters at the line ends goes after the cursor",
        initial_text: "XY\nabcd\nab\tc\n",
        keys: "ylj2l<C-v>j$p",
    },
    OracleCase {
        name: "block put of characters beside a tab cut by the edge",
        initial_text: "XY\nabcdefgh\n\tfoo\n",
        keys: "ylj2l<C-v>jp",
    },
    OracleCase {
        name: "block put of characters undoes in one step",
        initial_text: "XY\nabcdefgh\n\tfoo\n",
        keys: "ylj2l<C-v>jpu",
    },
    OracleCase {
        name: "deleting the last line keeps the screen column",
        initial_text: "abcdefgh\n\tfoo\n",
        keys: "j2lggj5|ddrX",
    },
    OracleCase {
        name: "deleting the last lines of a selection keeps the screen column",
        initial_text: "\tfoo\nabcdefgh\n",
        keys: "j5lVdrX",
    },
    OracleCase {
        name: "dd on the last line aims for the same screen column",
        initial_text: "\tfoo\nabcdefgh\n",
        keys: "j5lddrX",
    },
    OracleCase {
        name: "block join joins the lines",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "l<C-v>jJ",
    },
    OracleCase {
        name: "block insert moved left of the block",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "j4l<C-v>jI<Left>Q<Esc>",
    },
    OracleCase {
        name: "block insert moved right of the block",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "j4l<C-v>jI<Right>Q<Esc>",
    },
    OracleCase {
        name: "block append moved left of the block",
        initial_text: "x\ty\tz\nabcdefghij\nx\ty\tz\nabcdefghij\n",
        keys: "j4l<C-v>jA<Left><Left>Q<Esc>",
    },
    OracleCase {
        name: "block change with a tab straddling the left edge",
        initial_text: "abcdefgh\n\tabcdef\nabcdefgh\n",
        keys: "2l<C-v>jjcQR<Esc>",
    },
    OracleCase {
        name: "block append past a short top line pads it",
        initial_text: "abcdefgh\nab\nabcdefgh\n",
        keys: "4lj<C-v>jlAQ<Esc>",
    },
    OracleCase {
        name: "block yank of a fully covered tab keeps it",
        initial_text: "ab\tcd\nabcdefgh\n",
        keys: "l<C-v>j4lygvp",
    },
    OracleCase {
        name: "block delete with control characters",
        initial_text: "abcdefghij\na\u{1}b\u{7f}c\nabcdefghij\n",
        keys: "l<C-v>jjd",
    },
    OracleCase {
        name: "block delete with combining characters",
        initial_text: "abcdefghij\ne\u{301}e\u{301}e\u{301}fgh\nabcdefghij\n",
        keys: "l<C-v>jjld",
    },
];
