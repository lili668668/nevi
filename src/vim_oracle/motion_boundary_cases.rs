use super::OracleCase;

/// Where motions end at the edges of the text, and what operators make of
/// the range: `:h exclusive-linewise`, empty ranges and failing counts.
pub(super) const MOTION_BOUNDARY_CASES: &[OracleCase] = &[
    OracleCase {
        name: "paragraph forward in the last paragraph goes to the last character",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "}",
    },
    OracleCase {
        name: "visual paragraph forward takes the last character of the file",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "v}d",
    },
    OracleCase {
        name: "delete paragraph from the second line reaches the end of the file",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "jd}",
    },
    OracleCase {
        name: "delete paragraph from column zero empties the file",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "d}",
    },
    OracleCase {
        name: "delete paragraph from mid line is charwise to the end",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "jld}",
    },
    OracleCase {
        name: "yank paragraph to the end of the file",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "y}P",
    },
    OracleCase {
        name: "change paragraph to the end of the file",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "c}X<Esc>",
    },
    OracleCase {
        name: "paragraph count beyond the last paragraph does not move",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "2}",
    },
    OracleCase {
        name: "paragraph count reaches the third boundary",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "3}",
    },
    OracleCase {
        name: "paragraph count one too large does not move",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "4}",
    },
    OracleCase {
        name: "paragraph forward stops only on empty lines",
        initial_text: "a\n  \nb\n",
        keys: "}",
    },
    OracleCase {
        name: "paragraph backward passes a blank line that is not empty",
        initial_text: "a\n  \nb\n",
        keys: "G{",
    },
    OracleCase {
        name: "paragraph count over a short file does not move",
        initial_text: "a\n\nb\n",
        keys: "3}",
    },
    OracleCase {
        name: "paragraph backward to the first line",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "G3{",
    },
    OracleCase {
        name: "paragraph backward count beyond the start does not move",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "G4{",
    },
    OracleCase {
        name: "paragraph backward at the start changes nothing under delete",
        initial_text: "abc def\n",
        keys: "d{",
    },
    OracleCase {
        name: "delete paragraph from column zero stops above the empty line",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "d}",
    },
    OracleCase {
        name: "delete two paragraphs from column zero",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "d2}",
    },
    OracleCase {
        name: "delete paragraphs to the last character",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "d3}",
    },
    OracleCase {
        name: "delete too many paragraphs does nothing",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "d4}",
    },
    OracleCase {
        name: "delete paragraph from an empty line",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "jjd}",
    },
    OracleCase {
        name: "delete paragraph backward from the middle of a paragraph",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "jjjjd{",
    },
    OracleCase {
        name: "delete paragraph mid line keeps the line break",
        initial_text: "abcdefgh\nijklmnop\n\nx\n",
        keys: "lllld}",
    },
    OracleCase {
        name: "linewise delete of a paragraph lands on the first non blank",
        initial_text: "a\n    bbbbbbbb\ncccccccc\n\ndddddddddd\n",
        keys: "j^d}ix<Esc>",
    },
    OracleCase {
        name: "delete paragraph goes to register one even when small",
        initial_text: "(a b) c. d e.\n\nfg\n",
        keys: "lld(\"1p",
    },
    OracleCase {
        name: "delete paragraph fills the small delete register too",
        initial_text: "ab cd\n\nef\n",
        keys: "lld}\"-p",
    },
    OracleCase {
        name: "delete paragraph undo restores the text and cursor",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "jjd{u",
    },
    OracleCase {
        name: "delete to the last paragraph repeats with dot",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "d}.",
    },
    OracleCase {
        name: "visual paragraph count beyond the end does not move",
        initial_text: "one two\nthree\n\n  four five\n   \nsix\n\n\nseven eight\n",
        keys: "v9}d",
    },
    OracleCase {
        name: "sentence forward with no next sentence goes to the last character",
        initial_text: "abcdef ghi\nsecond line here\nfifth\n",
        keys: ")",
    },
    OracleCase {
        name: "visual sentence forward takes the line break at the end",
        initial_text: "abcdef ghi\nsecond line here\nfifth\n",
        keys: "v)d",
    },
    OracleCase {
        name: "delete sentence to the end of the file",
        initial_text: "abcdef ghi\nsecond line here\nfifth\n",
        keys: "d)",
    },
    OracleCase {
        name: "yank sentence to the end of the file",
        initial_text: "abcdef ghi\nsecond line here\nfifth\n",
        keys: "y)p",
    },
    OracleCase {
        name: "change sentence to the end of the file",
        initial_text: "abcdef ghi\nsecond line here\nfifth\n",
        keys: "c)X<Esc>",
    },
    OracleCase {
        name: "sentence forward stops on an empty line",
        initial_text: "one\n\ntwo\n",
        keys: ")",
    },
    OracleCase {
        name: "sentence forward goes past the empty line",
        initial_text: "one\n\ntwo\n",
        keys: "2)",
    },
    OracleCase {
        name: "sentence forward count reaches the last character",
        initial_text: "one\n\ntwo\n",
        keys: "3)",
    },
    OracleCase {
        name: "sentence backward from below stops on the empty line",
        initial_text: "one\n\ntwo\n",
        keys: "jj(",
    },
    OracleCase {
        name: "sentence backward from the last character",
        initial_text: "one\n\ntwo\n",
        keys: "G$d(",
    },
    OracleCase {
        name: "delete sentence before an empty line takes its line",
        initial_text: "one\n\ntwo\n",
        keys: "d)",
    },
    OracleCase {
        name: "delete two sentences across an empty line",
        initial_text: "one\n\ntwo\n",
        keys: "2d)",
    },
    OracleCase {
        name: "sentence forward counts blank lines two spaces and closers",
        initial_text: "a.  B c! D?\n\n\n  e.\"') f.\nlast  \n\n",
        keys: "3)",
    },
    OracleCase {
        name: "sentence forward past closing quotes and parentheses",
        initial_text: "a.  B c! D?\n\n\n  e.\"') f.\nlast  \n\n",
        keys: "4)",
    },
    OracleCase {
        name: "sentence forward over trailing blank lines",
        initial_text: "a.  B c! D?\n\n\n  e.\"') f.\nlast  \n\n",
        keys: "7)",
    },
    OracleCase {
        name: "sentence forward to the second sentence of a line ends on the last character",
        initial_text: "One. Two.\n",
        keys: "2)",
    },
    OracleCase {
        name: "sentence count beyond the end does not move",
        initial_text: "One. Two.\n",
        keys: "4)",
    },
    OracleCase {
        name: "sentence backward at the start cancels delete",
        initial_text: "One. Two.\n",
        keys: "d(",
    },
    OracleCase {
        name: "sentence backward at the start cancels change",
        initial_text: "abc def\n",
        keys: "c(X<Esc>",
    },
    OracleCase {
        name: "delete sentence backward onto a trailing empty line",
        initial_text: "abc.\n\n",
        keys: "G$d(",
    },
    OracleCase {
        name: "indent sentence motion covers its lines",
        initial_text: "abcdef ghi\nsecond line here\nfifth\n",
        keys: ">)",
    },
    OracleCase {
        name: "uppercase sentence motion covers the file",
        initial_text: "abcdef ghi\nsecond line here\nfifth\n",
        keys: "gU)",
    },
    OracleCase {
        name: "delete sentence goes to register one even when small",
        initial_text: "(a b) c. d e.\n\nfg\n",
        keys: "d)\"1p",
    },
    OracleCase {
        name: "named register delete of a sentence also fills register one",
        initial_text: "(a b) c. d e.\n\nfg\n",
        keys: "\"ad)\"1p",
    },
    OracleCase {
        name: "black hole delete of a sentence leaves register one",
        initial_text: "(a b) c. d e.\n\nfg\n",
        keys: "\"_d)\"1p",
    },
    OracleCase {
        name: "word forward stops on an empty line",
        initial_text: "one\n\ntwo\n",
        keys: "w",
    },
    OracleCase {
        name: "big word forward stops on an empty line",
        initial_text: "foo\n\n\n  bar.baz qux\n  \n",
        keys: "W",
    },
    OracleCase {
        name: "counted words cross empty lines",
        initial_text: "foo\n\n\n  bar.baz qux\n  \n",
        keys: "3w",
    },
    OracleCase {
        name: "word forward skips a blank line that is not empty",
        initial_text: "ab cd\n   \nef\n\n\ngh  \n",
        keys: "3w",
    },
    OracleCase {
        name: "word forward past the end goes to the last character",
        initial_text: "ab cd\n   \nef\n\n\ngh  \n",
        keys: "9w",
    },
    OracleCase {
        name: "word end skips empty lines",
        initial_text: "one\n\ntwo\n",
        keys: "2e",
    },
    OracleCase {
        name: "word end past the end goes to the last character",
        initial_text: "foo\n\n\n  bar.baz qux\n  \n",
        keys: "9e",
    },
    OracleCase {
        name: "word backward stops on an empty line",
        initial_text: "ab cd\n   \nef\n\n\ngh  \n",
        keys: "Gb",
    },
    OracleCase {
        name: "big word backward stops on an empty line",
        initial_text: "ab cd\n   \nef\n\n\ngh  \n",
        keys: "G$2B",
    },
    OracleCase {
        name: "word end backward stops on an empty line",
        initial_text: "ab cd\n   \nef\n\n\ngh  \n",
        keys: "Gge",
    },
    OracleCase {
        name: "delete word on an empty line removes only that line",
        initial_text: "one\n\ntwo\n",
        keys: "jdw",
    },
    OracleCase {
        name: "delete word does not join with the next line",
        initial_text: "one\n\ntwo\n",
        keys: "dw",
    },
    OracleCase {
        name: "delete two words stops at the end of the empty line",
        initial_text: "one\n\ntwo\n",
        keys: "2dw",
    },
    OracleCase {
        name: "delete word on the last word of a line keeps the line break",
        initial_text: "foo\n\n\n  bar.baz qux\n  \n",
        keys: "dw",
    },
    OracleCase {
        name: "delete word from mid word to an empty line",
        initial_text: "one\n\ntwo\n",
        keys: "lldw",
    },
    OracleCase {
        name: "delete counted words past the end of the file",
        initial_text: "foo bar\nbaz qux\n",
        keys: "d9w",
    },
    OracleCase {
        name: "delete word on the last word of the file",
        initial_text: "foo bar\nbaz qux\n",
        keys: "G$dw",
    },
    OracleCase {
        name: "change word on an empty line opens it for insert",
        initial_text: "one\n\ntwo\n",
        keys: "jcwX<Esc>",
    },
    OracleCase {
        name: "yank word on the last word of a line has no line break",
        initial_text: "foo\n\n\n  bar.baz qux\n  \n",
        keys: "ywP",
    },
    OracleCase {
        name: "yank two words across an empty line",
        initial_text: "one\n\ntwo\n",
        keys: "y2wP",
    },
    OracleCase {
        name: "visual word selects up to an empty line",
        initial_text: "one\n\ntwo\n",
        keys: "vwd",
    },
    OracleCase {
        name: "visual word end skips an empty line",
        initial_text: "one\n\ntwo\n",
        keys: "jved",
    },
    OracleCase {
        name: "delete word end over an empty line is charwise",
        initial_text: "one\n\ntwo\n",
        keys: "jde",
    },
    OracleCase {
        name: "delete word backward from an empty line",
        initial_text: "foo\n\n\n  bar.baz qux\n  \n",
        keys: "jdb",
    },
    OracleCase {
        name: "delete word backward onto an empty line",
        initial_text: "one\n\ntwo\n",
        keys: "Gdb",
    },
    OracleCase {
        name: "delete word backward at the file start does nothing",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "db",
    },
    OracleCase {
        name: "change word backward at the file start stays in normal mode",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "cbX<Esc>",
    },
    OracleCase {
        name: "delete word end backward at the file start does nothing",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "dge",
    },
    OracleCase {
        name: "counted word backward past the start cancels delete",
        initial_text: "foo bar\nbaz qux\n",
        keys: "G$d9b",
    },
    OracleCase {
        name: "counted word backward past the start still moves",
        initial_text: "foo bar\nbaz qux\n",
        keys: "G$9b",
    },
    OracleCase {
        name: "shift with a word motion stays on its first line",
        initial_text: "  abcdefghij\n      abcdefghij klm\n",
        keys: "05l>w",
    },
    OracleCase {
        name: "dedent with a big word motion stays on its first line",
        initial_text: "  abcdefghij\n      abcdefghij klm\n",
        keys: "05l<lt>W",
    },
    OracleCase {
        name: "delete word at the end of a line with trailing lines",
        initial_text: "  abcdefghij\n      abcdefghij klm\n",
        keys: "05ldw",
    },
    OracleCase {
        name: "delete two words from the indent takes whole lines",
        initial_text: "  ab\ncd\n",
        keys: "lld2w",
    },
    OracleCase {
        name: "delete to line start at column zero does nothing",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "d0",
    },
    OracleCase {
        name: "yank to line start at column zero yanks nothing",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "y0p",
    },
    OracleCase {
        name: "yank of nothing moves nothing when put before",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "y0P",
    },
    OracleCase {
        name: "delete of nothing keeps the register",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "yl0d0p",
    },
    OracleCase {
        name: "delete of nothing keeps the small delete register",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "yld0\"-p",
    },
    OracleCase {
        name: "change to line start at column zero enters insert",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "c0X<Esc>",
    },
    OracleCase {
        name: "delete to end then to line start keeps the empty line",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "Dd0",
    },
    OracleCase {
        name: "delete left at column zero does nothing",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "jdh",
    },
    OracleCase {
        name: "counted delete left at column zero does nothing",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "jd3h",
    },
    OracleCase {
        name: "change left at column zero enters insert",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "jchX<Esc>",
    },
    OracleCase {
        name: "shift left motion at column zero still shifts the line",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "j>h",
    },
    OracleCase {
        name: "uppercase nothing in column zero takes the line below the first",
        initial_text: "abc def\nghi jkl\n",
        keys: "jgU0",
    },
    OracleCase {
        name: "toggle case of nothing on the first line takes one character",
        initial_text: "abc def\nghi jkl\n",
        keys: "g~0",
    },
    OracleCase {
        name: "delete to first non blank from itself does nothing",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "lld^",
    },
    OracleCase {
        name: "delete column motion at column zero does nothing",
        initial_text: "  alpha beta\ngamma delta\n",
        keys: "d|",
    },
    OracleCase {
        name: "delete on an empty line does nothing",
        initial_text: "\nabc\n",
        keys: "d$",
    },
    OracleCase {
        name: "delete character motion on an empty line does nothing",
        initial_text: "\nabc\n",
        keys: "dl",
    },
    OracleCase {
        name: "change to line end on an empty line keeps the line",
        initial_text: "\nabc\n",
        keys: "C x<Esc>",
    },
    OracleCase {
        name: "delete character motion takes the last character",
        initial_text: "abc\n",
        keys: "$dl",
    },
    OracleCase {
        name: "yank backward moves to the start of the range",
        initial_text: "abcdefgh\n",
        keys: "llllyb",
    },
    OracleCase {
        name: "delete to the matching opening bracket takes both",
        initial_text: "foo(a (b) c) x\n",
        keys: "f)d%",
    },
    OracleCase {
        name: "yank to the matching opening bracket",
        initial_text: "foo(a (b) c) x\n",
        keys: "f)y%P",
    },
    OracleCase {
        name: "change to the matching opening bracket",
        initial_text: "foo(a (b) c) x\n",
        keys: "f)c%X<Esc>",
    },
    OracleCase {
        name: "uppercase to the matching opening bracket",
        initial_text: "foo(a (b) c) x\n",
        keys: "f)gU%",
    },
    OracleCase {
        name: "delete from the last bracket backward",
        initial_text: "foo(a (b) c) x\n",
        keys: "$F)d%",
    },
    OracleCase {
        name: "delete to a bracket goes to register one even when small",
        initial_text: "foo(a (b) c) x\n",
        keys: "f)d%\"1p",
    },
    OracleCase {
        name: "delete to the matching bracket across lines",
        initial_text: "f {\n  a(1)\n} tail\n",
        keys: "jj0d%",
    },
    OracleCase {
        name: "change to the matching bracket across lines",
        initial_text: "f {\n  a(1)\n} tail\n",
        keys: "jj0c%X<Esc>",
    },
    OracleCase {
        name: "yank to the matching bracket across lines",
        initial_text: "f {\n  a(1)\n} tail\n",
        keys: "jj0y%P",
    },
    OracleCase {
        name: "shift to the matching opening bracket",
        initial_text: "{\n  y\n}\nz\n",
        keys: "jj>%",
    },
    OracleCase {
        name: "delete from a brace to its pair takes whole lines",
        initial_text: "{\n  y\n}\nz\n",
        keys: "d%",
    },
    OracleCase {
        name: "delete back to a brace takes whole lines",
        initial_text: "{\n  y\n}\nz\n",
        keys: "jjd%",
    },
    OracleCase {
        name: "section forward runs out before the last count",
        initial_text: "a\n{\nb\nc\n",
        keys: "3]]",
    },
    OracleCase {
        name: "section forward without a brace goes to the last line",
        initial_text: "a\nb\n  c d\n",
        keys: "]]",
    },
    OracleCase {
        name: "section forward without a brace counted twice does not move",
        initial_text: "a\nb\n  c d\n",
        keys: "2]]",
    },
    OracleCase {
        name: "section end forward counted past the end does not move",
        initial_text: "a\n{\nb\nc\n",
        keys: "3][",
    },
    OracleCase {
        name: "section backward counted past the start does not move",
        initial_text: "a\n{\nb\nc\n",
        keys: "G3[[",
    },
    OracleCase {
        name: "section end backward counted past the start does not move",
        initial_text: "a\n{\nb\nc\n",
        keys: "G3[]",
    },
    OracleCase {
        name: "section forward lands on the first non blank of the last line",
        initial_text: "x\n{\n a\n}\n  {\n}\n  tail here\n",
        keys: "2]]",
    },
    OracleCase {
        name: "section motions stop at form feeds and section macros",
        initial_text: ".SH x\nab\n\x0c\ncd\n.PP\nef\n",
        keys: "G[[",
    },
    OracleCase {
        name: "delete section forward from column zero is linewise",
        initial_text: "a\n{\nb\nc\n",
        keys: "d]]",
    },
    OracleCase {
        name: "delete section forward to the last line takes it",
        initial_text: "a\nb\n  c d\n",
        keys: "d]]",
    },
    OracleCase {
        name: "delete section forward also stops below a closing brace",
        initial_text: "{\n}\n{\n}\n",
        keys: "d]]",
    },
    OracleCase {
        name: "delete two sections forward",
        initial_text: "x\n{\n a\n}\n  {\n}\n  tail here\n",
        keys: "d2]]",
    },
    OracleCase {
        name: "delete too many sections does nothing",
        initial_text: "a\n{\nb\nc\n",
        keys: "d3]]",
    },
    OracleCase {
        name: "delete section backward at the start does nothing",
        initial_text: "a\n{\nb\nc\n",
        keys: "d[[",
    },
    OracleCase {
        name: "change section forward opens a line",
        initial_text: "a\nb\n  c d\n",
        keys: "c]]X<Esc>",
    },
    OracleCase {
        name: "unmatched open paren count goes to the outermost one",
        initial_text: "x(a(bcd\n",
        keys: "$3[(",
    },
    OracleCase {
        name: "unmatched close paren count goes to the outermost one",
        initial_text: "a)b)c)d\n",
        keys: "9])",
    },
    OracleCase {
        name: "unmatched open brace count goes to the outermost one",
        initial_text: "{a{b{c\n}d}e}f\n",
        keys: "j$9[{",
    },
    OracleCase {
        name: "unmatched close brace count goes to the outermost one",
        initial_text: "{a{b{c\n}d}e}f\n",
        keys: "3]}",
    },
    OracleCase {
        name: "delete to the outermost unmatched paren",
        initial_text: "x(a(bcd\n",
        keys: "$d3[(",
    },
    OracleCase {
        name: "yank to the outermost unmatched paren",
        initial_text: "x(a(bcd\n",
        keys: "$y3[(p",
    },
    OracleCase {
        name: "linewise delete upward keeps the column",
        initial_text: "abcdefgh\n  ijklmnop\nqr\n    stuvwxyz01\n",
        keys: "llllljjdkix<Esc>",
    },
    OracleCase {
        name: "linewise delete to the top keeps the column",
        initial_text: "abcdefgh\n  ijklmnop\nqr\n    stuvwxyz01\n",
        keys: "llllljjdggix<Esc>",
    },
    OracleCase {
        name: "linewise delete of a line end count keeps the column",
        initial_text: "abc\n  def\nghijklmnop\nqrstuvwxyz\n",
        keys: "jlld2$ix<Esc>",
    },
    OracleCase {
        name: "linewise yank upward moves up in the same column",
        initial_text: "abcdefgh\n  ijklmnop\nqr\n    stuvwxyz01\n",
        keys: "llllljjykix<Esc>",
    },
    OracleCase {
        name: "linewise yank to the top keeps the column",
        initial_text: "abcdefgh\n  ijklmnop\nqr\n    stuvwxyz01\n",
        keys: "llllljjyggix<Esc>",
    },
    OracleCase {
        name: "linewise yank with minus goes to the first non blank",
        initial_text: "abcdefgh\n  ijklmnop\nqr\n    stuvwxyz01\n",
        keys: "lllljy-ix<Esc>",
    },
    OracleCase {
        name: "yank with underscore keeps the column",
        initial_text: "  abcdef\n  ghij\n",
        keys: "lllly_ix<Esc>",
    },
    OracleCase {
        name: "linewise uppercase upward moves to the start",
        initial_text: "abcdefgh\n  ijklmnop\nqr\n    stuvwxyz01\n",
        keys: "llllljjgUkix<Esc>",
    },
    OracleCase {
        name: "counted delete lines on the last line does nothing",
        initial_text: "  one\n  two\n  three\n",
        keys: "G2dd",
    },
    OracleCase {
        name: "counted change lines on the last line does nothing",
        initial_text: "  one\n  two\n  three\n",
        keys: "G2ccX<Esc>",
    },
    OracleCase {
        name: "counted yank lines on the last line does nothing",
        initial_text: "  one\n  two\n  three\n",
        keys: "G2yyp",
    },
    OracleCase {
        name: "counted auto indent on the last line does nothing",
        initial_text: "  one\n  two\n  three\n",
        keys: "G2==",
    },
    OracleCase {
        name: "counted lowercase lines on the last line does nothing",
        initial_text: "  one\n  two\n  three\n",
        keys: "G2guu",
    },
    OracleCase {
        name: "counted uppercase lines on the last line does nothing",
        initial_text: "  one\n  two\n  three\n",
        keys: "G2gUU",
    },
    OracleCase {
        name: "counted toggle case lines on the last line does nothing",
        initial_text: "  one\n  two\n  three\n",
        keys: "G2g~~",
    },
    OracleCase {
        name: "counted delete lines in a one line file does nothing",
        initial_text: "abc\n",
        keys: "2dd",
    },
    OracleCase {
        name: "counted delete lines past the end is clamped",
        initial_text: "  one\n  two\n  three\n",
        keys: "j9dd",
    },
    OracleCase {
        name: "counted change lines past the end is clamped",
        initial_text: "  one\n  two\n  three\n",
        keys: "j9ccX<Esc>",
    },
    OracleCase {
        name: "failed counted delete is not what dot repeats",
        initial_text: "  one\n  two\n  three\n",
        keys: "xG2dd.",
    },
    OracleCase {
        name: "comment to column zero of the same line does nothing",
        initial_text: "ab cd\nef gh\n\nij\nkl\n",
        keys: "jgc0",
    },
    OracleCase {
        name: "comment to the first non blank from itself does nothing",
        initial_text: "  ab\n  cd\n",
        keys: "llgc^",
    },
    OracleCase {
        name: "comment backward to the previous line end does nothing",
        initial_text: "  ab\n  cd\n",
        keys: "jgcb",
    },
    OracleCase {
        name: "a failed paragraph motion is not a jump",
        initial_text: "one two\nthree\n\n  four five\n\nsix\n",
        keys: "}9}''",
    },
    OracleCase {
        name: "linewise delete from the indent undoes to the start",
        initial_text: "  aa\n\n  bb\n",
        keys: "j^d}u",
    },
    OracleCase {
        name: "delete paragraph from mid line undoes in one step",
        initial_text: "ab cd\nef\n\ngh\n",
        keys: "lld}u",
    },
    OracleCase {
        name: "yank paragraph sets the yank marks",
        initial_text: "ab cd\nef\n\ngh\n",
        keys: "lly}j`[x`]x",
    },
    OracleCase {
        name: "macro with a delete paragraph replays",
        initial_text: "one two\n\nthree\n",
        keys: "qad}jq@a",
    },
    OracleCase {
        name: "dot repeats x on an empty line",
        initial_text: "abc\n\ndef\n",
        keys: "rZjxj.",
    },
    OracleCase {
        name: "dot repeats X in column zero",
        initial_text: "abc def\n",
        keys: "rZXw.",
    },
    OracleCase {
        name: "dot repeats D on an empty line",
        initial_text: "abc\n\ndef\n",
        keys: "rZjDj.",
    },
    OracleCase {
        name: "dot repeats delete to column zero from column zero",
        initial_text: "abc def ghi\n",
        keys: "d0ww...",
    },
    OracleCase {
        name: "dot repeats delete back to the first non blank",
        initial_text: "abc def\n",
        keys: "rZd^w.",
    },
    OracleCase {
        name: "dot repeats delete left in column zero",
        initial_text: "abc def\n",
        keys: "rZdhfd.",
    },
    OracleCase {
        name: "dot repeats delete paragraph back at the start",
        initial_text: "abc def\n",
        keys: "rZd{w.",
    },
    OracleCase {
        name: "dot repeats delete sentence back at the start",
        initial_text: "abc def\n",
        keys: "rZd(w.",
    },
    OracleCase {
        name: "dot repeats uppercase to column zero",
        initial_text: "abc def\n",
        keys: "rZgU0w.",
    },
    OracleCase {
        name: "dot repeats a shift of an empty line",
        initial_text: "abc\n\ndef\n",
        keys: "rZj>>j.",
    },
    OracleCase {
        name: "dot repeats delete inside empty parentheses",
        initial_text: "() abc def\n",
        keys: "$~0f(di($.",
    },
    OracleCase {
        name: "dot repeats uppercase that changes nothing",
        initial_text: "ABC def\n",
        keys: "$~0gUiw$.",
    },
    OracleCase {
        name: "dot does not repeat a yank of nothing",
        initial_text: "abc def\n",
        keys: "rZy0w.",
    },
    OracleCase {
        name: "dot does not repeat a failed delete back",
        initial_text: "abc def\n",
        keys: "rZdbw.",
    },
    OracleCase {
        name: "dot does not repeat a failed counted delete lines",
        initial_text: "abc\ndef\nghi\n",
        keys: "xG2ddgg.",
    },
    OracleCase {
        name: "percent does not take angle brackets for a pair without a file type",
        initial_text: "a <b> c\n",
        keys: "%x",
    },
    OracleCase {
        name: "percent skips angle brackets to the next bracket on the line",
        initial_text: "a <b> (c) d\n",
        keys: "d%",
    },
    OracleCase {
        name: "percent from a greater-than sign goes to the bracket behind it",
        initial_text: "x > (y)\n",
        keys: "%x",
    },
    OracleCase {
        name: "a failed percent on angle brackets ends the macro",
        initial_text: "<a>\nfoo\n",
        keys: "qq%xq@q",
    },
    OracleCase {
        name: "percent over several lines ignores angle brackets",
        initial_text: "<\n(\n)\n>\n",
        keys: "%x",
    },
    OracleCase {
        name: "Visual percent ignores angle brackets",
        initial_text: "<a> [b] c\n",
        keys: "v%d",
    },
    OracleCase {
        name: "dot repeats d% past angle brackets",
        initial_text: "<x> (a) b (c)\n",
        keys: "d%w.",
    },
];
