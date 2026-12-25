use super::OracleCase;

/// `I` and `A` on a characterwise or linewise selection (:h v_b_I).
pub(super) const VISUAL_INSERT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "A types after a characterwise selection",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "vlAX<Esc>",
    },
    OracleCase {
        name: "I on a linewise selection types at the start of its first line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "VjIX<Esc>",
    },
    OracleCase {
        name: "I on a characterwise selection types at the start of the line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llvllIX<Esc>",
    },
    OracleCase {
        name: "A on a downward linewise selection types at the start of the last line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "VjAX<Esc>",
    },
    OracleCase {
        name: "A after the cursor column on the last selected line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llvjAX<Esc>",
    },
    OracleCase {
        name: "A on a backwards selection in one line types after the cursor",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llllvhhAX<Esc>",
    },
    OracleCase {
        name: "A on an upward selection types at the start of the lower line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "jllllvkAX<Esc>",
    },
    OracleCase {
        name: "I on an upward selection types at the cursor",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "jllllvkIX<Esc>",
    },
    OracleCase {
        name: "A of one character selection",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llvAX<Esc>",
    },
    OracleCase {
        name: "A on the first column of one character types before it",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "vAX<Esc>",
    },
    OracleCase {
        name: "A on a wide character in the first column types after it",
        initial_text: "ab中文cd\n中x\n",
        keys: "jvAX<Esc>",
    },
    OracleCase {
        name: "A on a tab in the first column types after it",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "jjvklAX<Esc>",
    },
    OracleCase {
        name: "A after wide characters",
        initial_text: "ab中文cd\n中x\n",
        keys: "llvlAX<Esc>",
    },
    OracleCase {
        name: "A after $ types before the last character",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "v$AX<Esc>",
    },
    OracleCase {
        name: "A after $ and h types after the cursor",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llv$hAX<Esc>",
    },
    OracleCase {
        name: "I after $ types at the start of the line",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llv$IX<Esc>",
    },
    OracleCase {
        name: "I keeps column zero on an indented line",
        initial_text: "    alpha beta\n  gamma\n\nxy\n",
        keys: "VIX<Esc>",
    },
    OracleCase {
        name: "A on a selection ending on an empty line",
        initial_text: "    alpha beta\n  gamma\n\nxy\n",
        keys: "jvjAX<Esc>",
    },
    OracleCase {
        name: "A in an empty buffer",
        initial_text: "\n",
        keys: "vAX<Esc>",
    },
    OracleCase {
        name: "a count repeats what A typed",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "vl3AX<Esc>",
    },
    OracleCase {
        name: "a count repeats what I typed",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "Vj3IX<Esc>",
    },
    OracleCase {
        name: "a register before A is ignored",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "vl\"aAX<Esc>",
    },
    OracleCase {
        name: "A is undone in one step to where typing began",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llvlAXY<Esc>u",
    },
    OracleCase {
        name: "redoing A returns to where typing began",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llvlAXY<Esc>u<C-r>",
    },
    OracleCase {
        name: "gv after A selects what was selected",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llvlAXY<Esc>0jgvd",
    },
    OracleCase {
        name: "gv after linewise I keeps the selection",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "VjIXY<Esc>jgvd",
    },
    OracleCase {
        name: "the insert marks cover what A typed",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llvlAXY<Esc>0`[x`]x",
    },
    OracleCase {
        name: "gi after A resumes after the typed text",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llvlAXY<Esc>0giZ<Esc>",
    },
    OracleCase {
        name: "a macro repeats a Visual A",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "qallvlAXY<Esc>qj0@a",
    },
    OracleCase {
        name: "the dot register holds what A typed",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "llvlAXY<Esc>0\".p",
    },
    OracleCase {
        name: "dot after A types after the cursor",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "vlAX<Esc>j.",
    },
    OracleCase {
        name: "dot after A keeps typing after a first column cursor",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "vlAX<Esc>j0.",
    },
    OracleCase {
        name: "dot after A on the first column types before the character",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "vAX<Esc>j0.",
    },
    OracleCase {
        name: "dot after I types at the cursor",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "llvIX<Esc>jll.",
    },
    OracleCase {
        name: "dot after linewise A lands on the line as far down",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "VjAX<Esc>j0lll.",
    },
    OracleCase {
        name: "dot after a multiline A takes the cursor column",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "llvjAX<Esc>j0.",
    },
    OracleCase {
        name: "dot after a multiline A counts bytes on the last line",
        initial_text: "abcdefghij\n中文中文中文\nklmnopqrst\nABCDEFGHIJ\nxx abcdefgh\n",
        keys: "vjAX<Esc>2G0ll.",
    },
    OracleCase {
        name: "dot after A past the last line stays on it",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "vjjAX<Esc>4j.",
    },
    OracleCase {
        name: "dot after A on a $ selection goes to the line end",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "v$AX<Esc>j0.",
    },
    OracleCase {
        name: "dot after A keeps its count and ignores a new one",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "vl3AX<Esc>j02.",
    },
    OracleCase {
        name: "dot after A can repeat again",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "vlAXY<Esc>j0..",
    },
    OracleCase {
        name: "dot after A leaves gv on the typed selection",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "vlAX<Esc>j0.gvd",
    },
    OracleCase {
        name: "dot after A with a cursor key repeats only the later text",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "vlAX<Left>Y<Esc>j0.",
    },
    OracleCase {
        name: "dot after I with nothing typed changes nothing",
        initial_text: "abcdefghij\nABCDEFGHIJ\nklmnopqrst\nuv\nlonger line here\nab\n",
        keys: "vlI<Esc>j.",
    },
];
