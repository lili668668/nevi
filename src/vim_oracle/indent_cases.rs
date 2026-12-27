use super::OracleCase;

/// Changing indent, verified against real Neovim with 'preserveindent': a tab
/// is one character however wide it is, and a line keeps the blanks that
/// still fit. With 'nostartofline' the cursor keeps its screen column.
pub(super) const INDENT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "shift left removes one tab and keeps the text",
        initial_text: "\tabc\nx\n",
        keys: "0<lt><lt>",
    },
    OracleCase {
        name: "shift left removes only one of two tabs",
        initial_text: "\t\tabc\n",
        keys: "0<lt><lt>",
    },
    OracleCase {
        name: "visual line shift left removes only one of two tabs",
        initial_text: "\t\tabc\n",
        keys: "0V<lt>",
    },
    OracleCase {
        name: "shift left takes one level from spaces followed by a tab",
        initial_text: "  \tabc\n",
        keys: "0<lt><lt>",
    },
    OracleCase {
        name: "shift left keeps the spaces after a tab",
        initial_text: "\t  abc\n",
        keys: "0<lt><lt>",
    },
    OracleCase {
        name: "shift left keeps the blanks that still fit",
        initial_text: "\t    \tabc\n",
        keys: "0<lt><lt>",
    },
    OracleCase {
        name: "shift left drops a tab that no longer fits after spaces",
        initial_text: "     \tabc\n",
        keys: "0<lt><lt>",
    },
    OracleCase {
        name: "shift right adds spaces after the tab a line has",
        initial_text: "\tabc\n",
        keys: "0>>",
    },
    OracleCase {
        name: "shift right adds spaces after mixed blanks",
        initial_text: "  \tabc\n",
        keys: "0>>",
    },
    OracleCase {
        name: "shift right indents a line of blanks and leaves an empty one",
        initial_text: "      \n\nabc\n",
        keys: "03>>",
    },
    OracleCase {
        name: "shift left keeps a tab on a line of tabs",
        initial_text: "\t\t\nabc\n",
        keys: "0<lt><lt>",
    },
    OracleCase {
        name: "counted shift left takes one level from each line",
        initial_text: "\t\tabc\n  \tdef\n\n      ghi\n",
        keys: "03<lt><lt>",
    },
    OracleCase {
        name: "counted shift right from the last line does nothing",
        initial_text: "abc\nxyz\n",
        keys: "j02>>",
    },
    OracleCase {
        name: "shift left over a motion keeps tabs and repeats",
        initial_text: "\t\tabc\n  \tdef\nghi\n",
        keys: "0<lt>j.",
    },
    OracleCase {
        name: "undo counted shift left",
        initial_text: "\t\tabc\n  \tdef\n",
        keys: "03<lt><lt>u",
    },
    OracleCase {
        name: "shift right keeps the cursor column",
        initial_text: "abcdefghij\n",
        keys: "05l>>",
    },
    OracleCase {
        name: "shift left keeps the cursor column",
        initial_text: "        abcdefghij\n",
        keys: "012l<lt><lt>",
    },
    OracleCase {
        name: "shift right down a motion keeps the column",
        initial_text: "abcdefghij\n      abcdefghij\n",
        keys: "05l>j",
    },
    OracleCase {
        name: "shift up puts the cursor on the first line",
        initial_text: "abcdefghij\n  abcdefghij\n",
        keys: "j05l>k",
    },
    OracleCase {
        name: "shift right after dollar lands on the last character",
        initial_text: "abcdefghij\n",
        keys: "0$>>",
    },
    OracleCase {
        name: "shift over a column motion takes its column",
        initial_text: "abcdefghij\n",
        keys: "05l>3|",
    },
    OracleCase {
        name: "shift over g underscore lands on the last character",
        initial_text: "abcdefghij\n",
        keys: "05l>g_",
    },
    OracleCase {
        name: "j after a shift keeps the column the cursor landed in",
        initial_text: "        abcdefgh\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "015l<lt><lt>j",
    },
    OracleCase {
        name: "j after shifting after dollar keeps the landing column",
        initial_text: "        abcdefgh\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "0$>>j",
    },
    OracleCase {
        name: "j after a shift that changed nothing starts from the cursor",
        initial_text: "abcdefgh\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "0$<lt><lt>j",
    },
    OracleCase {
        name: "shift over a paragraph keeps the column",
        initial_text: "  abcdefghij\n      abcdefghij\n  ab\n",
        keys: "05l>ip",
    },
    OracleCase {
        name: "dot repeats a shift and keeps the column",
        initial_text: "abcdefghij\n",
        keys: "05l>>.",
    },
    OracleCase {
        name: "shift right on a tab line keeps the screen column",
        initial_text: "\tabcdefghij\n",
        keys: "0l>>",
    },
    OracleCase {
        name: "shift left on a tab line keeps the screen column",
        initial_text: "\t\tabcdefghij\n",
        keys: "0lll<lt><lt>",
    },
    OracleCase {
        name: "visual shift keeps the cursor column",
        initial_text: "abcdefghij\nabcdefghij\n",
        keys: "0llvj3l>",
    },
    OracleCase {
        name: "visual shift after o keeps the column of the start",
        initial_text: "abcdefghij\nabcdefghij\n",
        keys: "0llvj3lo>",
    },
    OracleCase {
        name: "visual line shift left keeps the cursor column",
        initial_text: "      abcdefghij\n      abcdefghij\n",
        keys: "0llVj3l<lt>",
    },
    OracleCase {
        name: "visual shift can be reselected with gv",
        initial_text: "abcdefghij\nabcdefghij\n",
        keys: "0llVj>gv>",
    },
    OracleCase {
        name: "undo visual line shift returns to the first column",
        initial_text: "abcdefghij\n  abcdefghij\n",
        keys: "05lVj>u",
    },
    OracleCase {
        name: "undo upward visual line shift keeps the column",
        initial_text: "abcdefghij\n  abcdefghij\n",
        keys: "j05lVk>u",
    },
    OracleCase {
        name: "undo shift up returns to the first shifted line",
        initial_text: "abcdefghij\n    abcdefghij\n  abcdefghij\n",
        keys: "jj05l>ku",
    },
    OracleCase {
        name: "insert control d rounds down to a shiftwidth",
        initial_text: "      abc\n",
        keys: "0A<C-d><Esc>",
    },
    OracleCase {
        name: "insert control t rounds up to a shiftwidth",
        initial_text: "  abc\n",
        keys: "0A<C-t><Esc>",
    },
    OracleCase {
        name: "insert control d keeps the tab before the spaces",
        initial_text: "\t  abc\n",
        keys: "0A<C-d><Esc>",
    },
    OracleCase {
        name: "insert control d drops a tab that no longer fits",
        initial_text: "    \tabc\n",
        keys: "0A<C-d><Esc>",
    },
    OracleCase {
        name: "insert control t adds spaces after the tabs a line has",
        initial_text: "\t\tabc\n",
        keys: "0A<C-t><Esc>",
    },
    OracleCase {
        name: "insert control d inside the indent keeps the distance to the text",
        initial_text: "      abc\n",
        keys: "0llli<C-d>X<Esc>",
    },
    OracleCase {
        name: "insert control t inside the indent keeps the distance to the text",
        initial_text: "\t  abc\n",
        keys: "0li<C-t>X<Esc>",
    },
    OracleCase {
        name: "insert control d landing inside a tab fills it with spaces",
        initial_text: "\t  abc\n",
        keys: "0li<C-d>X<Esc>",
    },
    OracleCase {
        name: "insert control d is repeated by dot",
        initial_text: "      abc\n      def\n",
        keys: "0A<C-d><Esc>j.",
    },
    OracleCase {
        name: "= keeps nested brackets in step",
        initial_text: "x {\ny {\nz\n}\n}\n",
        keys: "gg=G",
    },
    OracleCase {
        name: "= indents between braces on their own lines",
        initial_text: "a\n{\n      b\n}\n",
        keys: "gg=G",
    },
    OracleCase {
        name: "= indents nested square brackets",
        initial_text: "x = [\n1,\n[\n2\n]\n]\n",
        keys: "gg=G",
    },
    OracleCase {
        name: "= puts else beside its closing brace",
        initial_text: "{\nif (x) {\ny;\n} else {\nz;\n}\n}\n",
        keys: "gg=G",
    },
    OracleCase {
        name: "= keeps a tab that already has the width",
        initial_text: "{\n\tx;\ny;\n}\n",
        keys: "gg=G",
    },
    OracleCase {
        name: "= does not count a brace in a comment",
        initial_text: "{\n// {\na;\n}\n",
        keys: "gg=G",
    },
    OracleCase {
        name: "= does not count a brace in a string",
        initial_text: "{\nx = \"{\";\na;\n}\n",
        keys: "gg=G",
    },
    OracleCase {
        name: "= does not count a brace in a character",
        initial_text: "{\nx = '{';\na;\n}\n",
        keys: "gg=G",
    },
    OracleCase {
        name: "= takes an apostrophe in text for no string",
        initial_text: "{\nit isn't;\na;\n}\n",
        keys: "gg=G",
    },
    OracleCase {
        name: "== goes by an opener left where it is",
        initial_text: "x {\n  y {\nz;\n  }\n}\n",
        keys: "jj==",
    },
    OracleCase {
        name: "== under an indented opener inside brackets",
        initial_text: "{\n    x {\ny;\n    }\n}\n",
        keys: "jj==",
    },
    OracleCase {
        name: "= on a Visual selection inside brackets",
        initial_text: "{\nif (x) {\ny;\n}\n}\n",
        keys: "jVjj=",
    },
    OracleCase {
        name: "= with a count inside brackets",
        initial_text: "{\na;\nb;\nc;\n}\n",
        keys: "j3==",
    },
    OracleCase {
        name: "= twice over brackets changes nothing more",
        initial_text: "{\n[\na;\n]\n}\n",
        keys: "gg=Ggg=G",
    },
    OracleCase {
        name: "= over brackets is undone in one step",
        initial_text: "{\na;\n        b;\n}\n",
        keys: "gg=Gu",
    },
    OracleCase {
        name: "= over brackets repeats with .",
        initial_text: "{\na;\n}\n{\nb;\n}\n",
        keys: "j=j3j.",
    },
];
