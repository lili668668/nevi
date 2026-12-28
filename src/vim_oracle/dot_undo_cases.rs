use super::OracleCase;

/// What `.` repeats, where `'[` and `']` land, and which commands `u` steps
/// back over.
pub(super) const DOT_UNDO_CASES: &[OracleCase] = &[
    OracleCase {
        name: "an operator that changes nothing is what dot repeats",
        initial_text: "ABC def 123\n\nthird line\nfourth\n",
        keys: "$xggw0gUiw$.",
    },
    OracleCase {
        name: "shifting an empty line is what dot repeats",
        initial_text: "ABC def 123\n\nthird line\nfourth\n",
        keys: "$xj>>k0.",
    },
    OracleCase {
        name: "Ctrl-A without a number is what dot repeats",
        initial_text: "ABC def 123\n\nthird line\nfourth\n",
        keys: "xj0<C-a>k0.",
    },
    OracleCase {
        name: "a put from an empty register is what dot repeats",
        initial_text: "ABC def 123\n\nthird line\nfourth\n",
        keys: "x0\"zpw\"zyw.",
    },
    OracleCase {
        name: "a Visual operator that changes nothing is what dot repeats",
        initial_text: "ABC def 123\n\nthird line\nfourth\n",
        keys: "xj0vUk0.",
    },
    OracleCase {
        name: "a Visual join that fails is what dot repeats",
        initial_text: "ABC def 123\n\nthird line\nfourth\n",
        keys: "xGVJgg.",
    },
    OracleCase {
        name: "undo does not become what dot repeats",
        initial_text: "ABC def 123\n\nthird line\nfourth\n",
        keys: "xx2uw.",
    },
    OracleCase {
        name: "change marks after dot with inserted text",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jiab<Esc>jj.`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after dot with an operator",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jdwj0.`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after dot with a put",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jyyp.`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after a macro",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jqaxj0q3@a`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after a shift",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "j>>`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after a shift from mid line",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jlll>j`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after a shift that changes nothing",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "j<lt><lt>`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after reindenting one line",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jlll==`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after a case operator that changes nothing",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jguw`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after a Visual case operator",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jvllU`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after a block insert",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "j<C-v>jIqq<Esc>`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after a block append",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "j<C-v>jAqq<Esc>`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after a block change",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "j<C-v>jcqq<Esc>`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing an o",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jolow<Esc>u`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after redoing an o",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jolow<Esc>u<C-r>`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing a put",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jyypu`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after redoing a put above",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "jyyPu<C-r>`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing a join",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "j3Ju`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing a delete to the last line",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "j3ddu`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing an insert of two lines",
        initial_text: "one two three\nsecond line here\nthird one\nfourth end\n",
        keys: "ji1<CR>2<Esc>u`]iZ<Esc>",
    },
    OracleCase {
        name: "a counted join on the last line is an undo step",
        initial_text: "one two three\n    indented last\n",
        keys: "G$3Ju",
    },
    OracleCase {
        name: "toggling the case of blanks is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xjjlll~~u",
    },
    OracleCase {
        name: "a delete that covers nothing is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xjd0u",
    },
    OracleCase {
        name: "x on an empty line is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xjxu",
    },
    OracleCase {
        name: "shifting an empty line is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xj>>u",
    },
    OracleCase {
        name: "reindenting an empty line is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xj==u",
    },
    OracleCase {
        name: "a case operator that changes nothing is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xjjlllguiwu",
    },
    OracleCase {
        name: "guu that changes nothing is an undo step",
        initial_text: "    one two\nabc\n",
        keys: "jllguuu",
    },
    OracleCase {
        name: "a Visual case operator that changes nothing is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xjv~u",
    },
    OracleCase {
        name: "a failing Ctrl-A is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xwwwlll<C-x>u",
    },
    OracleCase {
        name: "a put from an empty register is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xj0\"zpu",
    },
    OracleCase {
        name: "D on an empty line is no undo step",
        initial_text: "one two three\n\nij   \nlast line\n",
        keys: "xjDu",
    },
    OracleCase {
        name: "change marks after undoing a delete that covers nothing",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggjd0ugg`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing a case operator that changes nothing",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggjjlllguiwugg`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing a case operator that changes part of its lines",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggjjllvjUugg`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing a shift over an empty line",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggj2>>ugg`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after redoing a reindent that changes nothing",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggjj==u<C-r>gg`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing a put from an empty register",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggjjll\"zpugg`[iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing a put from an empty register on the last line",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggG\"zpugg`]iZ<Esc>",
    },
    OracleCase {
        name: "change marks after undoing a Visual put from an empty register",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggjjVj\"zpugg`]iZ<Esc>",
    },
    OracleCase {
        name: "one u takes back a Visual put from an empty register",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xjVj\"zpuu",
    },
    OracleCase {
        name: "change marks after undoing a Visual case change of a line break",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggjv~ugg`]iZ<Esc>",
    },
    OracleCase {
        name: "a Visual CTRL-A without a number is an undo step",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xjjVj<C-a>u",
    },
    OracleCase {
        name: "change marks after undoing a Visual CTRL-A without a number",
        initial_text: "one two three\n\nij   \nlast line\n  ind\nabc\ndef\n",
        keys: "xggjjVjj<C-a>ugg`]iZ<Esc>",
    },
    OracleCase {
        name: "a tilde on a blank is what dot repeats, not the delete before it",
        initial_text: "aa\nbb cc dd\n",
        keys: "ddwh~.",
    },
    OracleCase {
        name: "a tilde that changes no letter is what dot repeats",
        initial_text: "abc def\n\n12 == ..\nhello World\n",
        keys: "x3G~4G0.",
    },
    OracleCase {
        name: "a counted tilde over nothing but signs keeps its count for dot",
        initial_text: "abc\n12\nhello\n",
        keys: "xj3~j0.",
    },
    OracleCase {
        name: "a tilde at the end of a line without a letter there is what dot repeats",
        initial_text: "abc\n12\nhello\n",
        keys: "xj$~j0.",
    },
    OracleCase {
        name: "a failed tilde on an empty line is not what dot repeats",
        initial_text: "a1\n\nhello\n",
        keys: "xj~j.",
    },
    OracleCase {
        name: "a tilde typed by a macro on a blank is what dot repeats",
        initial_text: "abc def\n12\nhello\n",
        keys: "xjqa~qj0.",
    },
    OracleCase {
        name: "dot after gi inserts at the cursor",
        initial_text: "abc\nhello\nworld\n",
        keys: "iX<Esc>j0giY<Esc>G0.",
    },
    OracleCase {
        name: "gi with nothing inserted before is redone as i",
        initial_text: "abc\nhello\n",
        keys: "gifoo<Esc>j0.",
    },
    OracleCase {
        name: "a count before gi types the text that many times, and dot keeps it",
        initial_text: "abc\nhello\nworld\n",
        keys: "A1<Esc>j03gi2<Esc>j0.",
    },
    OracleCase {
        name: "a new count for dot after gi",
        initial_text: "abc\nhello\nworld\n",
        keys: "A1<Esc>j03gi2<Esc>j02.",
    },
    OracleCase {
        name: "gi that types nothing is redone as i with nothing",
        initial_text: "abc def\n\nhello\n",
        keys: "xjgi<Esc>j0.",
    },
];
