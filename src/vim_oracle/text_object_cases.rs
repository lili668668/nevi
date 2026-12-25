use super::OracleCase;

/// Text-object cases: operators over iw/aw and friends, verified against
/// real Neovim. Yank results are observed by pasting the register back.
pub(super) const TEXT_OBJECT_CASES: &[OracleCase] = &[
    // Words.
    OracleCase {
        name: "delete inner word",
        initial_text: "one two three\n",
        keys: "wdiw",
    },
    OracleCase {
        name: "delete around word",
        initial_text: "one two three\n",
        keys: "wdaw",
    },
    OracleCase {
        name: "inner word on whitespace deletes the gap",
        initial_text: "one   two\n",
        keys: "3ldiw",
    },
    OracleCase {
        name: "counted delete around words",
        initial_text: "one two three four\n",
        keys: "d2aw",
    },
    OracleCase {
        name: "delete inner big word",
        initial_text: "foo-bar baz\n",
        keys: "diW",
    },
    OracleCase {
        name: "delete around big word",
        initial_text: "foo-bar baz\n",
        keys: "daW",
    },
    OracleCase {
        name: "yank around word and paste",
        initial_text: "one two\n",
        keys: "yawP",
    },
    // Quotes: Vim's quote objects seek FORWARD on the line when the cursor
    // is before the opening quote.
    OracleCase {
        name: "change inner double quotes from before the string",
        initial_text: "say \"hello world\" end\n",
        keys: "ci\"X<Esc>",
    },
    OracleCase {
        name: "delete around double quotes eats trailing space",
        initial_text: "a \"b c\" d\n",
        keys: "da\"",
    },
    OracleCase {
        name: "delete inner single quotes",
        initial_text: "x 'y z' w\n",
        keys: "di'",
    },
    OracleCase {
        name: "delete inner backticks",
        initial_text: "a `b` c\n",
        keys: "di`",
    },
    // Brackets.
    OracleCase {
        name: "delete inner parens",
        initial_text: "f(a, b) g\n",
        keys: "fadi(",
    },
    OracleCase {
        name: "delete around parens",
        initial_text: "f(a, b) g\n",
        keys: "fada(",
    },
    OracleCase {
        name: "inner parens with cursor on opening paren",
        initial_text: "f(a)b\n",
        keys: "f(di(",
    },
    OracleCase {
        name: "inner parens via b alias",
        initial_text: "f(a, b) g\n",
        keys: "fadib",
    },
    OracleCase {
        name: "nested braces inner targets innermost",
        initial_text: "{a {b} c}\n",
        keys: "fbdi{",
    },
    OracleCase {
        name: "nested braces around outer from outer content",
        initial_text: "{a {b} c}\n",
        keys: "fada{",
    },
    OracleCase {
        name: "inner braces via B alias",
        initial_text: "x {y} z\n",
        keys: "fydiB",
    },
    OracleCase {
        name: "delete inner brackets",
        initial_text: "x[1, 2]y\n",
        keys: "f1di[",
    },
    // `<lt>` is the notation for a literal `<` on both replay sides.
    OracleCase {
        name: "delete inner angle brackets",
        initial_text: "a<b>c\n",
        keys: "fbdi<lt>",
    },
    // Paragraphs.
    OracleCase {
        name: "delete inner paragraph",
        initial_text: "one\ntwo\n\nthree\n",
        keys: "dip",
    },
    OracleCase {
        name: "delete around paragraph",
        initial_text: "one\ntwo\n\nthree\n",
        keys: "dap",
    },
    OracleCase {
        name: "inner paragraph on blank lines deletes the gap",
        initial_text: "a\n\n\nb\n",
        keys: "jdip",
    },
    OracleCase {
        name: "around paragraph takes all trailing blanks",
        initial_text: "one\ntwo\n\n\n\nthree\n",
        keys: "dap",
    },
    // Sentences.
    OracleCase {
        name: "delete inner sentence",
        initial_text: "One two. Three four. Five.\n",
        keys: "dis",
    },
    OracleCase {
        name: "delete around sentence",
        initial_text: "One two. Three four. Five.\n",
        keys: "das",
    },
    // Tags.
    OracleCase {
        name: "delete inner tag",
        initial_text: "<div><b>x</b></div>\n",
        keys: "fxdit",
    },
    OracleCase {
        name: "delete around tag",
        initial_text: "<div><b>x</b></div>\n",
        keys: "fxdat",
    },
    // Visual mode composes with text objects.
    OracleCase {
        name: "visual inner parens delete",
        initial_text: "f(a, b) g\n",
        keys: "favi(d",
    },
    OracleCase {
        name: "visual around quotes delete",
        initial_text: "a \"b c\" d\n",
        keys: "fbva\"d",
    },
    // Words.
    OracleCase {
        name: "counted visual inner word",
        initial_text: "one two three four five\nsix seven\n",
        keys: "v2iwd",
    },
    OracleCase {
        name: "counted visual around word",
        initial_text: "one two three four five\nsix seven\n",
        keys: "v2awd",
    },
    OracleCase {
        name: "repeating iw extends the selection",
        initial_text: "one two three four five\nsix seven\n",
        keys: "viwiwiwd",
    },
    OracleCase {
        name: "iw extends a backwards selection backwards",
        initial_text: "one two three four five\nsix seven\n",
        keys: "wwvhiwd",
    },
    OracleCase {
        name: "iw extends a selection of two characters",
        initial_text: "one two three four five\nsix seven\n",
        keys: "wvliwd",
    },
    OracleCase {
        name: "iw turns linewise Visual characterwise",
        initial_text: "one two three four five\nsix seven\n",
        keys: "Viwd",
    },
    OracleCase {
        name: "iw widens a block selection",
        initial_text: "one two three four five\nsix seven\n",
        keys: "<C-v>jiwd",
    },
    OracleCase {
        name: "counts before and after the operator multiply",
        initial_text: "one two three four five\nsix seven\n",
        keys: "2d2aw",
    },
    OracleCase {
        name: "counted yank around word",
        initial_text: "one two three four five\nsix seven\n",
        keys: "wy2aw$p",
    },
    OracleCase {
        name: "aw on the last word keeps the line break",
        initial_text: "one two\nthree four five\n",
        keys: "wdaw",
    },
    OracleCase {
        name: "aw on the only word of a line keeps the line",
        initial_text: "one\ntwo\n",
        keys: "daw",
    },
    OracleCase {
        name: "visual aw on the last word keeps the line break",
        initial_text: "one two\nthree four five\n",
        keys: "wvawd",
    },
    OracleCase {
        name: "counted aw runs over the line break",
        initial_text: "one two\nthree four five\n",
        keys: "wd3aw",
    },
    OracleCase {
        name: "iw after v$ takes the next line",
        initial_text: "one two\nthree four five\n",
        keys: "v$iwd",
    },
    OracleCase {
        name: "counted toggle case over words",
        initial_text: "one two three four five\nsix seven\n",
        keys: "g~2iw",
    },
    OracleCase {
        name: "count before the case operator",
        initial_text: "one two three four five\nsix seven\n",
        keys: "2gUiw",
    },
    OracleCase {
        name: "dot repeats a counted word delete",
        initial_text: "one two three four five\nsix seven\n",
        keys: "d2iw.",
    },
    OracleCase {
        name: "dot repeats a counted word change",
        initial_text: "one two three four five\nsix seven\n",
        keys: "c2awX<Esc>w.",
    },
    OracleCase {
        name: "register before a counted visual text object",
        initial_text: "one two three four five\nsix seven\n",
        keys: "v\"a2iwd\"ap",
    },
    // Quotes.
    OracleCase {
        name: "counted inner quote takes the quotes",
        initial_text: "say \"hello there\" and \"bye\" now\n",
        keys: "fhd2i\"",
    },
    OracleCase {
        name: "repeating i-quote takes the quotes",
        initial_text: "say \"hello there\" and \"bye\" now\n",
        keys: "fhvi\"i\"d",
    },
    OracleCase {
        name: "repeating a-quote takes the next string",
        initial_text: "say \"hello there\" and \"bye\" now\n",
        keys: "fhva\"a\"d",
    },
    // Blocks.
    OracleCase {
        name: "counted inner parens",
        initial_text: "f(a, g(b, h(c), d), e) end\n",
        keys: "fcd2i(",
    },
    OracleCase {
        name: "counted around parens",
        initial_text: "f(a, g(b, h(c), d), e) end\n",
        keys: "fcd2a(",
    },
    OracleCase {
        name: "count beyond the nesting does nothing",
        initial_text: "f(a, g(b, h(c), d), e) end\n",
        keys: "fcd9i(",
    },
    OracleCase {
        name: "counted visual inner parens",
        initial_text: "f(a, g(b, h(c), d), e) end\n",
        keys: "fcv2i(d",
    },
    OracleCase {
        name: "repeating i-paren grows to the outer block",
        initial_text: "f(a, g(b, h(c), d), e) end\n",
        keys: "fcvi(i(d",
    },
    OracleCase {
        name: "repeating a-paren grows to the outer block",
        initial_text: "f(a, g(b, h(c), d), e) end\n",
        keys: "fcva(a(d",
    },
    OracleCase {
        name: "a-paren after v$",
        initial_text: "f(a(h)) z\nnext\n",
        keys: "fhv$a(d",
    },
    OracleCase {
        name: "change inside empty parens starts inserting",
        initial_text: "() z\n",
        keys: "ci(X<Esc>",
    },
    OracleCase {
        name: "bracket inside a string does not close the block",
        initial_text: "f(x, \")\") end\n",
        keys: "fxdi(",
    },
    OracleCase {
        name: "escaped bracket is not a block end",
        initial_text: "(x \\) y) z\n",
        keys: "fxdi(",
    },
    OracleCase {
        name: "counted inner braces over lines",
        initial_text: "{\n {\n  x\n }\n}\n",
        keys: "jjd2i{",
    },
    OracleCase {
        name: "visual inner braces selects the line break",
        initial_text: "{\n  x\n  y\n}\nz\n",
        keys: "jvi{dp",
    },
    // Tags.
    OracleCase {
        name: "counted inner tag",
        initial_text: "<a><b><c>x</c></b></a> tail\n",
        keys: "fxd2it",
    },
    OracleCase {
        name: "counted around tag",
        initial_text: "<a><b><c>x</c></b></a> tail\n",
        keys: "fxd3at",
    },
    OracleCase {
        name: "repeating it takes the tags",
        initial_text: "<a><b><c>x</c></b></a> tail\n",
        keys: "fxvititd",
    },
    OracleCase {
        name: "repeating at grows to the parent",
        initial_text: "<a><b><c>x</c></b></a> tail\n",
        keys: "fxvatatd",
    },
    OracleCase {
        name: "counted visual inner tag",
        initial_text: "<a><b><c>x</c></b></a> tail\n",
        keys: "fxv2itd",
    },
    OracleCase {
        name: "inner tag over lines",
        initial_text: "<div>\n  <p>one<br>two</p>\n</div>\nafter\n",
        keys: "jfodit",
    },
    OracleCase {
        name: "around the outer tag over lines",
        initial_text: "<div>\n  <p>one<br>two</p>\n</div>\nafter\n",
        keys: "jfod2at",
    },
    // Sentences.
    OracleCase {
        name: "counted inner sentence",
        initial_text: "One here. Two here. Three here. Four here.\n\nNext para.\n",
        keys: "d2is",
    },
    OracleCase {
        name: "counted around sentence",
        initial_text: "One here. Two here. Three here. Four here.\n\nNext para.\n",
        keys: "d2as",
    },
    OracleCase {
        name: "repeating is extends the selection",
        initial_text: "One here. Two here. Three here. Four here.\n\nNext para.\n",
        keys: "visisd",
    },
    OracleCase {
        name: "is extends a backwards selection backwards",
        initial_text: "One here. Two here. Three here. Four here.\n\nNext para.\n",
        keys: "fTlvhisd",
    },
    OracleCase {
        name: "counted visual around sentence",
        initial_text: "One here. Two here. Three here. Four here.\n\nNext para.\n",
        keys: "v2asd",
    },
    // Paragraphs are linewise, also in Visual mode.
    OracleCase {
        name: "visual inner paragraph yanks whole lines",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "lvipyGp",
    },
    OracleCase {
        name: "repeating ip takes the blank line",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "vipipd",
    },
    OracleCase {
        name: "repeating ap takes the next paragraph",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "vapapd",
    },
    OracleCase {
        name: "counted visual inner paragraph",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "v2ipd",
    },
    OracleCase {
        name: "ip extends a selection upwards",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "jjjjjjvkipd",
    },
    OracleCase {
        name: "counted delete around paragraphs",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "d2ap",
    },
    OracleCase {
        name: "paragraph delete keeps the cursor column",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "jjjlldap",
    },
    OracleCase {
        name: "dot repeats a paragraph delete",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "dap.",
    },
    OracleCase {
        name: "comment toggle over a paragraph",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "gcip",
    },
    OracleCase {
        name: "uppercase over a paragraph",
        initial_text: "p one\np two\n\nq one\n\nr one\nr two\n\ns\n",
        keys: "gUip",
    },
];
