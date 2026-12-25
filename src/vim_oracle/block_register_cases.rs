use super::OracleCase;

/// Blockwise registers: what a Visual block leaves in them and how `p` puts a
/// block back as a column (`:h blockwise-register`), verified against real
/// Neovim.
pub(super) const BLOCK_REGISTER_CASES: &[OracleCase] = &[
    OracleCase {
        name: "a yanked block is put as a column after the cursor",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jyjp",
    },
    OracleCase {
        name: "a deleted block is put back where it was with P",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jdP",
    },
    OracleCase {
        name: "a yanked block replaces a word",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jyjjviwp",
    },
    OracleCase {
        name: "a block is put past the end of a line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "<C-v>jly$p",
    },
    OracleCase {
        name: "a counted put repeats each row of a block side by side",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "<C-v>jly4G0ll3p",
    },
    OracleCase {
        name: "block d keeps the rows as a block",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jld4G0llp",
    },
    OracleCase {
        name: "block x keeps the rows as a block",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jlx4G0llp",
    },
    OracleCase {
        name: "block X keeps the rows as a block",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jlX4G0llp",
    },
    OracleCase {
        name: "block D keeps the rows as a block",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jlD4G0llp",
    },
    OracleCase {
        name: "block c keeps the rows as a block",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jlc<Esc>4G0llp",
    },
    OracleCase {
        name: "block s keeps the rows as a block",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jls<Esc>4G0llp",
    },
    OracleCase {
        name: "block C keeps the rows as a block",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jlC<Esc>4G0llp",
    },
    OracleCase {
        name: "block y keeps the rows as a block",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jly4G0llp",
    },
    OracleCase {
        name: "block Y keeps the rows as a block",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "l<C-v>jlY4G0llp",
    },
    OracleCase {
        name: "put of a block keeps its width with rows ending before the right edge",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "<C-v>2jlly4G0P",
    },
    OracleCase {
        name: "put of a block keeps its width with rows to the line ends",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "l<C-v>2j$y4G0P",
    },
    OracleCase {
        name: "put of a block keeps its width with rows to the line ends from further right",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "2l<C-v>2j$y4G0P",
    },
    OracleCase {
        name: "put of a block keeps its width with whole lines deleted as a block",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "<C-v>2j$d4G0P",
    },
    OracleCase {
        name: "put of a block keeps its width with two rows to the line ends",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "jl<C-v>k$y4G0P",
    },
    OracleCase {
        name: "put of a block keeps its width with a line ending left of the block",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "4l<C-v>2jy4G0P",
    },
    OracleCase {
        name: "put of a block keeps its width with a line ending left of a block to the line ends",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "4l<C-v>2j$y4G0P",
    },
    OracleCase {
        name: "put of a block keeps its width with two lines ending left of the block",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "5lj<C-v>jy4G0P",
    },
    OracleCase {
        name: "put of a block keeps its width with two lines ending left of a block to the line ends",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "5lj<C-v>j$y4G0P",
    },
    OracleCase {
        name: "put of a block keeps its width with a block to the line ends one cell wide on the short line",
        initial_text: "abcdefgh\nab\nabcde\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "lll<C-v>2j$y4G0P",
    },
    OracleCase {
        name: "a block yank covers part of a wide character",
        initial_text: "a中b\nabcdef\n\tz\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "l<C-v>jy4G0P",
    },
    OracleCase {
        name: "a block yank keeps a whole tab",
        initial_text: "a中b\nabcdef\n\tz\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "l<C-v>2jy4G0P",
    },
    OracleCase {
        name: "a block yank from the right half of a wide character",
        initial_text: "a中b\nabcdef\n\tz\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "ll<C-v>jy4G0P",
    },
    OracleCase {
        name: "a block to the line ends with a tab and a wide character",
        initial_text: "a中b\nabcdef\n\tz\n0123456789\n0123456789\n0123456789\n0123456789\n",
        keys: "l<C-v>2j$y4G0P",
    },
    OracleCase {
        name: "p of a block in the middle of a line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lp",
    },
    OracleCase {
        name: "P of a block in the middle of a line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lP",
    },
    OracleCase {
        name: "gp of a block in the middle of a line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lgp",
    },
    OracleCase {
        name: "gP of a block in the middle of a line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lgP",
    },
    OracleCase {
        name: "]p of a block in the middle of a line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3l]p",
    },
    OracleCase {
        name: "[p of a block in the middle of a line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3l[p",
    },
    OracleCase {
        name: "]P of a block in the middle of a line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3l]P",
    },
    OracleCase {
        name: "[P of a block in the middle of a line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3l[P",
    },
    OracleCase {
        name: "3p of a block",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3l3p",
    },
    OracleCase {
        name: "3P of a block",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3l3P",
    },
    OracleCase {
        name: "3gp of a block",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3l3gp",
    },
    OracleCase {
        name: "p of a block at the end of a line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j$p",
    },
    OracleCase {
        name: "P of a block before the last character",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j$P",
    },
    OracleCase {
        name: "p of a block starts on a short line and goes on to an empty one",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly3jp",
    },
    OracleCase {
        name: "p of a block on an empty line pads the lines below",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly4jp",
    },
    OracleCase {
        name: "P of a block on an empty line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly4jP",
    },
    OracleCase {
        name: "p of a block on a tab starts after its last cell",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly5jp",
    },
    OracleCase {
        name: "P of a block on a tab starts at its first cell",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly5jP",
    },
    OracleCase {
        name: "p of a block moves a wide character behind the column to the right",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly6jp",
    },
    OracleCase {
        name: "p of a block on the last line adds lines",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jlyGllp",
    },
    OracleCase {
        name: "undo takes a block put back in one step",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lpu",
    },
    OracleCase {
        name: "redo of a block put returns to where it was",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lpu<C-r>",
    },
    OracleCase {
        name: "dot puts the block again",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lp.",
    },
    OracleCase {
        name: "dot puts the block on the next line",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lpj.",
    },
    OracleCase {
        name: "the change marks surround a put block",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lp`[rX`]rY",
    },
    OracleCase {
        name: "the change marks after gp of a block",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3lgp`[rX`]rY",
    },
    OracleCase {
        name: "the yanked block stays in register 0",
        initial_text: "AB\nCD\n0123456789\nab\n\n\tx\n中文字\nzzz\n",
        keys: "<C-v>jly2j3l\"0p",
    },
    OracleCase {
        name: "p of three rows",
        initial_text: "AB\nCD\nEF\n0123456789\n\tab\n中文字中\ta\nx\n",
        keys: "<C-v>2jly3jlp",
    },
    OracleCase {
        name: "a block splits a tab at the column",
        initial_text: "AB\nCD\nEF\n0123456789\n\tab\n中文字中\ta\nx\n",
        keys: "<C-v>2jly3jllP",
    },
    OracleCase {
        name: "a counted put past a tab and wide characters",
        initial_text: "AB\nCD\nEF\n0123456789\n\tab\n中文字中\ta\nx\n",
        keys: "<C-v>2jly3j2l2p",
    },
    OracleCase {
        name: "p of a block with a wide character across the column",
        initial_text: "AB\nCD\nEF\n0123456789\n\tab\n中文字中\ta\nx\n",
        keys: "<C-v>2jly4jp",
    },
    OracleCase {
        name: "P of a block one cell into a tab",
        initial_text: "AB\nCD\nEF\n0123456789\n\tab\n中文字中\ta\nx\n",
        keys: "<C-v>2jly4jlP",
    },
    OracleCase {
        name: "p of a block into wide characters",
        initial_text: "AB\nCD\nEF\n0123456789\n\tab\n中文字中\ta\nx\n",
        keys: "<C-v>2jly5jlp",
    },
    OracleCase {
        name: "a block put to the end of a line with a tab",
        initial_text: "AB\nCD\nEF\n0123456789\n\tab\n中文字中\ta\nx\n",
        keys: "<C-v>2jly5j$p",
    },
    OracleCase {
        name: "the last change mark of a narrow block",
        initial_text: "AB\nCD\nEF\n0123456789\n\tab\n中文字中\ta\nx\n",
        keys: "<C-v>2jly3j`]rZ",
    },
    OracleCase {
        name: "rows with a tab and a wide character are padded to the block's width",
        initial_text: "a\tb\n中x\nyyyyyy\n\n\n\n0123456789\n0123456789\n0123456789\n",
        keys: "<C-v>2jlly7G2lP",
    },
    OracleCase {
        name: "rows to the line ends with a tab keep it",
        initial_text: "a\tb\n中x\nyyyyyy\n\n\n\n0123456789\n0123456789\n0123456789\n",
        keys: "<C-v>2j$y7G2lP",
    },
    OracleCase {
        name: "dot after a padded block put",
        initial_text: "a\tb\n中x\nyyyyyy\n\n\n\n0123456789\n0123456789\n0123456789\n",
        keys: "<C-v>2j$y7G2lP.",
    },
    OracleCase {
        name: "a block put over a characterwise selection",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvlp",
    },
    OracleCase {
        name: "a block put over a characterwise selection with P",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvllP",
    },
    OracleCase {
        name: "a block put over a selection over two lines",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvjp",
    },
    OracleCase {
        name: "a block put over a selection that takes the line break",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j8lv$p",
    },
    OracleCase {
        name: "a block put over a selection at the end of a line",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j8lv$hp",
    },
    OracleCase {
        name: "a block put over a selection on a tab",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly4lvp",
    },
    OracleCase {
        name: "a block put over a line selection",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lVp",
    },
    OracleCase {
        name: "a block put over a selection of two lines",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lVjp",
    },
    OracleCase {
        name: "a block put over a selection of an empty or short line",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly4jVp",
    },
    OracleCase {
        name: "a block put over a line selection of the last line",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jlyGVp",
    },
    OracleCase {
        name: "a block put over a block of the same height",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3l<C-v>jlp",
    },
    OracleCase {
        name: "a block put over a block of the same height with P",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3l<C-v>jlP",
    },
    OracleCase {
        name: "a block put over a taller block",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3l<C-v>2jp",
    },
    OracleCase {
        name: "a block put over a shorter block",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3l<C-v>p",
    },
    OracleCase {
        name: "a block put over a block at the ends of the lines",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j8l<C-v>jlp",
    },
    OracleCase {
        name: "a block put over a block to the line ends",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3l<C-v>j$p",
    },
    OracleCase {
        name: "a block put over a characterwise selection with gp",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvlgp",
    },
    OracleCase {
        name: "a block put over a line selection with gp",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lVgp",
    },
    OracleCase {
        name: "a block put over a block with gp",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3l<C-v>jlgp",
    },
    OracleCase {
        name: "a block put over a characterwise selection with a count",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvl3p",
    },
    OracleCase {
        name: "a block put over a line selection with a count",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lV3p",
    },
    OracleCase {
        name: "a block put over a block with a count",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3l<C-v>jl3p",
    },
    OracleCase {
        name: "undo of a block put over a selection",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvlpu",
    },
    OracleCase {
        name: "undo of a block put over a block",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3l<C-v>jlpu",
    },
    OracleCase {
        name: "redo of a block put over a selection",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvlpu<C-r>",
    },
    OracleCase {
        name: "redo of a block put over a block at the line ends",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j8l<C-v>jlpu<C-r>",
    },
    OracleCase {
        name: "dot after a block put over a selection",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvlp.",
    },
    OracleCase {
        name: "the first change mark after a block put over a selection",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvlp`[rX",
    },
    OracleCase {
        name: "the last change mark after a block put over a selection",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvlp`]rX",
    },
    OracleCase {
        name: "gv after a block put over a selection",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvlpgvd",
    },
    OracleCase {
        name: "a block put over a selection keeps the replaced text",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3lvlpjp",
    },
    OracleCase {
        name: "a block put over a block keeps the replaced block",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "<C-v>jly2j3l<C-v>jlpjp",
    },
    OracleCase {
        name: "a counted characterwise put over a selection",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "2j3lyl3jvll3p",
    },
    OracleCase {
        name: "a counted characterwise put over a block",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "2j3lylj<C-v>jl3p",
    },
    OracleCase {
        name: "a counted characterwise put over lines puts lines",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "2j3lyljVj3p",
    },
    OracleCase {
        name: "lines put over a block with a count",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "yy2j3l<C-v>jl3p",
    },
    OracleCase {
        name: "characterwise text of two lines over a block goes in at the cursor",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "2j3lvjyjj<C-v>jp",
    },
    OracleCase {
        name: "characterwise text of two lines over a block with P",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "2j3lvjyjj<C-v>jlP",
    },
    OracleCase {
        name: "a counted put of two lines over a block",
        initial_text: "AB\nCD\n0123456789\nabcdefghij\n\tfoo bar\n中文字串\nzz\n",
        keys: "2j3lvjyjj<C-v>j2p",
    },
    OracleCase {
        name: "a deleted block of empty lines leaves a space on each",
        initial_text: "ab\n\n\n",
        keys: "<C-v>jjdp",
    },
    OracleCase {
        name: "a deleted block of empty lines is put back with P",
        initial_text: "ab\n\n\n",
        keys: "<C-v>jjdP",
    },
    OracleCase {
        name: "a yanked block of empty lines",
        initial_text: "ab\n\n\n",
        keys: "<C-v>jjyp",
    },
    OracleCase {
        name: "a block of only empty lines",
        initial_text: "\n\n\n",
        keys: "<C-v>jjdp",
    },
    OracleCase {
        name: "a block put grows the buffer from the last line",
        initial_text: "ab\ncd\n",
        keys: "l<C-v>jyj0lp",
    },
    OracleCase {
        name: "a block of two lines goes to register 1",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "l<C-v>jld3G0\"1p",
    },
    OracleCase {
        name: "a block on one line goes to the small delete register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "l<C-v>ld3G0\"-p",
    },
    OracleCase {
        name: "a block on one line does not go to register 1",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "l<C-v>ld3G0\"1p",
    },
    OracleCase {
        name: "a block of two lines does not go to the small delete register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "l<C-v>jld3G0\"-p",
    },
    OracleCase {
        name: "a deleted block leaves register 0 alone",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "yy4G0l<C-v>jld3G0\"0p",
    },
    OracleCase {
        name: "a yanked block goes to register 0",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "l<C-v>jly3G0\"0p",
    },
    OracleCase {
        name: "a block deleted into a named register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "l<C-v>jl\"ad3G0\"ap",
    },
    OracleCase {
        name: "a block deleted into a named register stays out of register 1",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "yy4G0l<C-v>jl\"ad3G0\"1p",
    },
    OracleCase {
        name: "a block deleted into the black hole",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "yyl<C-v>jl\"_d3G0p",
    },
    OracleCase {
        name: "appending lines to characters in a register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "gg0\"ayll3G0\"Ayy4G0\"aP",
    },
    OracleCase {
        name: "appending a block to characters in a register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "gg0\"ayll3G0<C-v>jll\"Ay4G0\"aP",
    },
    OracleCase {
        name: "appending characters to lines in a register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "gg0\"ayy3G0\"Ayll4G0\"aP",
    },
    OracleCase {
        name: "appending a block to lines in a register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "gg0\"ayy3G0<C-v>jll\"Ay4G0\"aP",
    },
    OracleCase {
        name: "appending characters to a block in a register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "gg0<C-v>j\"ay3G0\"Ayll4G0\"aP",
    },
    OracleCase {
        name: "appending lines to a block in a register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "gg0<C-v>j\"ay3G0\"Ayy4G0\"aP",
    },
    OracleCase {
        name: "appending a block to a block in a register",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "gg0<C-v>j\"ay3G0<C-v>jll\"Ay4G0\"aP",
    },
    OracleCase {
        name: "an appended block keeps the first block's width",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "gg0<C-v>jlll\"ay3G0<C-v>j\"Ay4G0\"aP",
    },
    OracleCase {
        name: "a narrow block keeps its width when a wider one is appended",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "gg0<C-v>j\"ay3G0<C-v>jlll\"Ay4G0\"aP",
    },
    OracleCase {
        name: "Ctrl-R inserts the rows of a block as lines",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "l<C-v>jly4Go<C-r>\"<Esc>",
    },
    OracleCase {
        name: "Ctrl-R of a block in the middle of a line",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "l<C-v>jly4G0lli<C-r>\"<Esc>",
    },
    OracleCase {
        name: "Ctrl-R of the small delete register after a block delete",
        initial_text: "0123456789\nabcdefghij\nABCDEFGHIJ\n0000000000\n1111111111\n",
        keys: "l<C-v>ld4G0lli<C-r>-Z<Esc>",
    },
    OracleCase {
        name: "a search prompt takes the rows of a block",
        initial_text: "x\nab\ncd\nab cd\n",
        keys: "j<C-v>jly/<C-r>\"<CR>rZ",
    },
    OracleCase {
        name: "block 2I",
        initial_text: "abcdef\nabcdef\nabcdef\nabcdef\n",
        keys: "ll<C-v>jj2IX<Esc>",
    },
    OracleCase {
        name: "block 3A",
        initial_text: "abcdef\nabcdef\nabcdef\nabcdef\n",
        keys: "ll<C-v>jj3Aab<Esc>",
    },
    OracleCase {
        name: "block 2A after $",
        initial_text: "abcdef\nabcdef\nabcdef\nabcdef\n",
        keys: "ll<C-v>jj$2AX<Esc>",
    },
    OracleCase {
        name: "block dot after 2I",
        initial_text: "abcdef\nabcdef\nabcdef\nabcdef\n",
        keys: "ll<C-v>jj2IX<Esc>jl.",
    },
    OracleCase {
        name: "block undo after 2I",
        initial_text: "abcdef\nabcdef\nabcdef\nabcdef\n",
        keys: "ll<C-v>jj2IX<Esc>u",
    },
    OracleCase {
        name: "block a count before c",
        initial_text: "abcdef\nabcdef\nabcdef\nabcdef\n",
        keys: "ll<C-v>jj2cX<Esc>",
    },
    OracleCase {
        name: "block 2I with nothing typed",
        initial_text: "abcdef\nabcdef\nabcdef\nabcdef\n",
        keys: "ll<C-v>jj2I<Esc>",
    },
];
