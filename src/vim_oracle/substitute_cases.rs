use super::OracleCase;

const TEXT_0: &str = "foo bar foo\n  Foo baz FOO\nfoofoo\n\nlast foo line\n";
const TEXT_1: &str = "one\ntwo two\nthree\nfour\nfive\n";
const TEXT_2: &str = "café é\nÉé\n";
const TEXT_3: &str = "café é\néé\n";
const TEXT_4: &str = "aé😀\n";
const TEXT_5: &str = "a\nb a.b\n";
const TEXT_6: &str = "one  \n  two two\nthree.\nfour\nfive\n";
const TEXT_7: &str = "foo a foo\nfoo b foo\nfoo c foo\nfoo d foo\nlast\n";
const TEXT_8: &str = "ab\ncd\n";
const TEXT_9: &str = "ab*\ncd\n*ef\nxx\n";

/// `:s` and its repeats, the `c` flag, and patterns across lines.
pub(super) const SUBSTITUTE_CASES: &[OracleCase] = &[
    OracleCase {
        name: "substitute: the cursor after :s/foo/X/",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :s/foo/X/",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :s/foo/X/",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :s/foo/X/g",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/X/",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/foo/X/",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/X/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :%s/foo/X/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/g<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/X/gi",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/gi<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/foo/X/gi",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/gi<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/X/gI",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/gI<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :2,3s/foo/X",
        initial_text: TEXT_0,
        keys: "j:2,3s/foo/X<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :2,3s/foo/X",
        initial_text: TEXT_0,
        keys: "j:2,3s/foo/X<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :2,3s/foo/X",
        initial_text: TEXT_0,
        keys: "j:2,3s/foo/X<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo",
        initial_text: TEXT_0,
        keys: "j:%s/foo<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/",
        initial_text: TEXT_0,
        keys: "j:%s/foo/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/foo/",
        initial_text: TEXT_0,
        keys: "j:%s/foo/<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s#foo#a/b#g",
        initial_text: TEXT_0,
        keys: "j:%s#foo#a/b#g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :%s#foo#a/b#g",
        initial_text: TEXT_0,
        keys: "j:%s#foo#a/b#g<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s,foo,a\\,b,",
        initial_text: TEXT_0,
        keys: "j:%s,foo,a\\,b,<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s,foo,a\\,b,",
        initial_text: TEXT_0,
        keys: "j:%s,foo,a\\,b,<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\(f\\)\\(oo\\)/\\2\\1/g",
        initial_text: TEXT_0,
        keys: "j:%s/\\(f\\)\\(oo\\)/\\2\\1/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/<lt>&>/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/<lt>&>/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/foo/<lt>&>/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/<lt>&>/g<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :%s/foo/<lt>&>/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/<lt>&>/g<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/\\&/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/\\&/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/\\0\\0/",
        initial_text: TEXT_0,
        keys: "j:%s/foo/\\0\\0/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/foo/\\0\\0/",
        initial_text: TEXT_0,
        keys: "j:%s/foo/\\0\\0/<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/a\\tb/",
        initial_text: TEXT_0,
        keys: "j:%s/foo/a\\tb/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :%s/foo/a\\tb/",
        initial_text: TEXT_0,
        keys: "j:%s/foo/a\\tb/<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/a\\rb/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/a\\rb/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/foo/a\\rb/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/a\\rb/g<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/a\\\\b/",
        initial_text: TEXT_0,
        keys: "j:%s/foo/a\\\\b/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/\\U&/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/\\U&/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/foo/\\U&/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/\\U&/g<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :%s/foo/\\U&/g",
        initial_text: TEXT_0,
        keys: "j:%s/foo/\\U&/g<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\(foo\\)/\\u\\1x/g",
        initial_text: TEXT_0,
        keys: "j:%s/\\(foo\\)/\\u\\1x/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/FOO/\\L&/I",
        initial_text: TEXT_0,
        keys: "j:%s/FOO/\\L&/I<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/FOO/\\L&/I",
        initial_text: TEXT_0,
        keys: "j:%s/FOO/\\L&/I<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/\\u\\L&/gi",
        initial_text: TEXT_0,
        keys: "j:%s/foo/\\u\\L&/gi<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :%s/foo/\\u\\L&/gi",
        initial_text: TEXT_0,
        keys: "j:%s/foo/\\u\\L&/gi<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/o/\\U\\0\\e-/g",
        initial_text: TEXT_0,
        keys: "j:%s/o/\\U\\0\\e-/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/o/\\U\\0\\e-/g",
        initial_text: TEXT_0,
        keys: "j:%s/o/\\U\\0\\e-/g<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/ba\\(.\\)/\\U\\1\\E\\1/g",
        initial_text: TEXT_0,
        keys: "j:%s/ba\\(.\\)/\\U\\1\\E\\1/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :s/foo/X/ 3",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/ 3<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :s/foo/X/ 3",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/ 3<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :s/foo/X/ 3",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/ 3<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :s/foo/X/g 2",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g 2<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/x*$/-/",
        initial_text: TEXT_0,
        keys: "j:%s/x*$/-/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/x*$/-/",
        initial_text: TEXT_0,
        keys: "j:%s/x*$/-/<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/$/;/",
        initial_text: TEXT_0,
        keys: "j:%s/$/;/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :%s/$/;/",
        initial_text: TEXT_0,
        keys: "j:%s/$/;/<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/^/> /",
        initial_text: TEXT_0,
        keys: "j:%s/^/> /<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/^/> /",
        initial_text: TEXT_0,
        keys: "j:%s/^/> /<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/a*$/-/",
        initial_text: TEXT_0,
        keys: "j:%s/a*$/-/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/o\\zs/-/g",
        initial_text: TEXT_0,
        keys: "j:%s/o\\zs/-/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/o\\zs/-/g",
        initial_text: TEXT_0,
        keys: "j:%s/o\\zs/-/g<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :%s/o\\zs/-/g",
        initial_text: TEXT_0,
        keys: "j:%s/o\\zs/-/g<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/.\\{-}/-/g",
        initial_text: TEXT_0,
        keys: "j:%s/.\\{-}/-/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/b*/-/g",
        initial_text: TEXT_0,
        keys: "j:%s/b*/-/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/b*/-/g",
        initial_text: TEXT_0,
        keys: "j:%s/b*/-/g<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/x*/-/g",
        initial_text: TEXT_0,
        keys: "j:%s/x*/-/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :%s/x*/-/g",
        initial_text: TEXT_0,
        keys: "j:%s/x*/-/g<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\n/,/",
        initial_text: TEXT_0,
        keys: "j:%s/\\n/,/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/\\n/,/",
        initial_text: TEXT_0,
        keys: "j:%s/\\n/,/<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :1,2s/\\n/,/g",
        initial_text: TEXT_0,
        keys: "j:1,2s/\\n/,/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :$s/\\n/,/",
        initial_text: TEXT_0,
        keys: "j:$s/\\n/,/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :$s/\\n/,/",
        initial_text: TEXT_0,
        keys: "j:$s/\\n/,/<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :$s/\\n/,/",
        initial_text: TEXT_0,
        keys: "j:$s/\\n/,/<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :$s/\\n/\\r/",
        initial_text: TEXT_0,
        keys: "j:$s/\\n/\\r/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\n\\n/\\r/",
        initial_text: TEXT_0,
        keys: "j:%s/\\n\\n/\\r/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/\\n\\n/\\r/",
        initial_text: TEXT_0,
        keys: "j:%s/\\n\\n/\\r/<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/bar.*\\n.*baz/X/",
        initial_text: TEXT_0,
        keys: "j:%s/bar.*\\n.*baz/X/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :%s/bar.*\\n.*baz/X/",
        initial_text: TEXT_0,
        keys: "j:%s/bar.*\\n.*baz/X/<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo\\n  Foo/X Y/",
        initial_text: TEXT_0,
        keys: "j:%s/foo\\n  Foo/X Y/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/foo\\n  Foo/X Y/",
        initial_text: TEXT_0,
        keys: "j:%s/foo\\n  Foo/X Y/<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\n*/-/g",
        initial_text: TEXT_0,
        keys: "j:%s/\\n*/-/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/FOO\\nfoofoo\\|o/X/g",
        initial_text: TEXT_0,
        keys: "j:%s/FOO\\nfoofoo\\|o/X/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/FOO\\nfoofoo\\|o/X/g",
        initial_text: TEXT_0,
        keys: "j:%s/FOO\\nfoofoo\\|o/X/g<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :%s/FOO\\nfoofoo\\|o/X/g",
        initial_text: TEXT_0,
        keys: "j:%s/FOO\\nfoofoo\\|o/X/g<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/z/y/",
        initial_text: TEXT_0,
        keys: "j:%s/z/y/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/z/y/e",
        initial_text: TEXT_0,
        keys: "j:%s/z/y/e<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/z/y/e",
        initial_text: TEXT_0,
        keys: "j:%s/z/y/e<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :s/foo/X/x",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/x<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :s/foo/X/x",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/x<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :s/foo/X/ x",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/ x<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :s/foo/X/ x",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/ x<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :s foo",
        initial_text: TEXT_0,
        keys: "j:s foo<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :s/foo/X/n",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/n<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :s/foo/X/n",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/n<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :s/foo/X/n",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/n<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/o//gn",
        initial_text: TEXT_0,
        keys: "j:%s/o//gn<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/o//n",
        initial_text: TEXT_0,
        keys: "j:%s/o//n<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/o//n",
        initial_text: TEXT_0,
        keys: "j:%s/o//n<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/foo/X/gg",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/gg<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :%s/foo/X/gg",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/gg<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :sg",
        initial_text: TEXT_0,
        keys: "j:sg<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :sg",
        initial_text: TEXT_0,
        keys: "j:sg<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\<lt>foo\\>/W/g",
        initial_text: TEXT_0,
        keys: "j:%s/\\<lt>foo\\>/W/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\s\\+/ /g",
        initial_text: TEXT_0,
        keys: "j:%s/\\s\\+/ /g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/\\s\\+/ /g",
        initial_text: TEXT_0,
        keys: "j:%s/\\s\\+/ /g<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :%s/\\s\\+/ /g",
        initial_text: TEXT_0,
        keys: "j:%s/\\s\\+/ /g<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\v(f)(o+)/\\2\\1/g",
        initial_text: TEXT_0,
        keys: "j:%s/\\v(f)(o+)/\\2\\1/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: j:%s/foo/X/<CR>jj:s<CR>",
        initial_text: TEXT_0,
        keys: "j:%s/foo/X/<CR>jj:s<CR>",
    },
    OracleCase {
        name: "substitute: j:s/foo/X/g<CR>jj:&<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>jj:&<CR>",
    },
    OracleCase {
        name: "substitute: j:s/foo/X/g<CR>jj:&&<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>jj:&&<CR>",
    },
    OracleCase {
        name: "substitute: j:s/foo/X/g<CR>jj:s<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>jj:s<CR>",
    },
    OracleCase {
        name: "substitute: j:s/foo/X/g<CR>jj:s g<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>jj:s g<CR>",
    },
    OracleCase {
        name: "substitute: j:s/foo/X/g<CR>jj:&&g<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>jj:&&g<CR>",
    },
    OracleCase {
        name: "substitute: j:s/foo/X/g<CR>jj:sg<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>jj:sg<CR>",
    },
    OracleCase {
        name: "substitute: j:s/foo/X/gi<CR>jj:&&<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/gi<CR>jj:&&<CR>",
    },
    OracleCase {
        name: "substitute: j:s/foo/X/<CR>jj:~<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>jj:~<CR>",
    },
    OracleCase {
        name: "substitute: j:s/foo/X/g<CR>jj:s 2<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>jj:s 2<CR>",
    },
    OracleCase {
        name: "substitute: amp key, j:s/foo/X/g<CR>2j&",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>2j&",
    },
    OracleCase {
        name: "substitute: amp key count, j:s/foo/X/g<CR>j3&",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>j3&",
    },
    OracleCase {
        name: "substitute: g amp, j:s/foo/X/g<CR>g&",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>g&",
    },
    OracleCase {
        name: "substitute: undo of :s/foo/X/g",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/g<CR>g&u",
    },
    OracleCase {
        name: "substitute: amp no previous, qa&xq2G@a",
        initial_text: TEXT_0,
        keys: "qa&xq2G@a",
    },
    OracleCase {
        name: "substitute: g amp no previous, qag&xq2G@a",
        initial_text: TEXT_0,
        keys: "qag&xq2G@a",
    },
    OracleCase {
        name: "substitute: colon s no previous, qa:s<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:s<CR>xq2G@a",
    },
    OracleCase {
        name: "substitute: dot after s, x:2s/foo/Y/<CR>j&.",
        initial_text: TEXT_0,
        keys: "x:2s/foo/Y/<CR>j&.",
    },
    OracleCase {
        name: "substitute: dot after g amp, x:2s/foo/Y/<CR>jg&.",
        initial_text: TEXT_0,
        keys: "x:2s/foo/Y/<CR>jg&.",
    },
    OracleCase {
        name: "substitute: tilde, j:s/foo/X/<CR>:%s/bar/~y/<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>:%s/bar/~y/<CR>",
    },
    OracleCase {
        name: "substitute: tilde chain, j:s/foo/X/<CR>:%s/bar/~y/<CR>:%s/baz/[~]/<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>:%s/bar/~y/<CR>:%s/baz/[~]/<CR>",
    },
    OracleCase {
        name: "substitute: tilde escaped, j:s/foo/X/<CR>:%s/bar/\\~/<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>:%s/bar/\\~/<CR>",
    },
    OracleCase {
        name: "substitute: empty pattern after search, /baz<CR>gg:%s//Q/<CR>",
        initial_text: TEXT_0,
        keys: "/baz<CR>gg:%s//Q/<CR>",
    },
    OracleCase {
        name: "substitute: empty pattern after s, j:s/foo/X/<CR>/bar<CR>:%s//Q/g<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>/bar<CR>:%s//Q/g<CR>",
    },
    OracleCase {
        name: "substitute: s then n, gg:%s/bar/bar/<CR>ggnx",
        initial_text: TEXT_0,
        keys: "gg:%s/bar/bar/<CR>ggnx",
    },
    OracleCase {
        name: "substitute: s then repeat after search, j:s/foo/X/<CR>/bar<CR>jj:&<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>/bar<CR>jj:&<CR>",
    },
    OracleCase {
        name: "substitute: s then tilde after search, j:s/foo/X/<CR>/last<CR>:~<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>/last<CR>:~<CR>",
    },
    OracleCase {
        name: "substitute: tilde in pattern, j:s/foo/bar/<CR>:%s/~/Z/g<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/bar/<CR>:%s/~/Z/g<CR>",
    },
    OracleCase {
        name: "substitute: amp delim, j:s&&X&<CR>",
        initial_text: TEXT_0,
        keys: "j:s&&X&<CR>",
    },
    OracleCase {
        name: "substitute: backslash slash, /baz<CR>gg:%s\\/Q/<CR>",
        initial_text: TEXT_0,
        keys: "/baz<CR>gg:%s\\/Q/<CR>",
    },
    OracleCase {
        name: "substitute: backslash amp, j:s/foo/X/<CR>/bar<CR>:%s\\&Q&<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>/bar<CR>:%s\\&Q&<CR>",
    },
    OracleCase {
        name: "substitute: case nocase flag, gg:%s/FOO/x/gi<CR>",
        initial_text: TEXT_0,
        keys: "gg:%s/FOO/x/gi<CR>",
    },
    OracleCase {
        name: "substitute: bar after s, j:s/foo/X/|d<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/|d<CR>",
    },
    OracleCase {
        name: "substitute: bar after s err, j:s/zz/X/|d<CR>",
        initial_text: TEXT_0,
        keys: "j:s/zz/X/|d<CR>",
    },
    OracleCase {
        name: "substitute: bar after s err e, j:s/zz/X/e|d<CR>",
        initial_text: TEXT_0,
        keys: "j:s/zz/X/e|d<CR>",
    },
    OracleCase {
        name: "substitute: bar two subs, j:s/Foo/X/|s/baz/Y/<CR>",
        initial_text: TEXT_0,
        keys: "j:s/Foo/X/|s/baz/Y/<CR>",
    },
    OracleCase {
        name: "substitute: missing bar parts, j:s/foo/X|s/bar/Y/<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X|s/bar/Y/<CR>",
    },
    OracleCase {
        name: "substitute: macro err, qa:s/zz/y/<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:s/zz/y/<CR>xq2G@a",
    },
    OracleCase {
        name: "substitute: macro e, qa:s/zz/y/e<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:s/zz/y/e<CR>xq2G@a",
    },
    OracleCase {
        name: "substitute: macro ok, qa:s/o/0/<CR>j@aq2@a",
        initial_text: TEXT_0,
        keys: "qa:s/o/0/<CR>j@aq2@a",
    },
    OracleCase {
        name: "substitute: count zero, qa:s/o/0/ 0<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:s/o/0/ 0<CR>xq2G@a",
    },
    OracleCase {
        name: "substitute: jump after s, gg5G:2s/bar\\|Foo/b/<CR><C-o>ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:2s/bar\\|Foo/b/<CR><C-o>ix<Esc>",
    },
    OracleCase {
        name: "substitute: jump after s quote, gg5G:2s/Foo/b/<CR>''ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G:2s/Foo/b/<CR>''ix<Esc>",
    },
    OracleCase {
        name: "substitute: no jump on fail, gg5G3G:2s/zz/b/<CR><C-o>ix<Esc>",
        initial_text: TEXT_0,
        keys: "gg5G3G:2s/zz/b/<CR><C-o>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/one\\ntwo\\|two/X/",
        initial_text: TEXT_1,
        keys: "3G:%s/one\\ntwo\\|two/X/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/one\\ntwo\\|two/X/",
        initial_text: TEXT_1,
        keys: "3G:%s/one\\ntwo\\|two/X/<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :1s/one\\ntwo\\|two/X/",
        initial_text: TEXT_1,
        keys: "3G:1s/one\\ntwo\\|two/X/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/o\\(\\_.\\)/_\\1/",
        initial_text: TEXT_1,
        keys: "3G:%s/o\\(\\_.\\)/_\\1/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/o\\(\\_.\\)/_\\1/",
        initial_text: TEXT_1,
        keys: "3G:%s/o\\(\\_.\\)/_\\1/<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :%s/o\\(\\_.\\)/_\\1/",
        initial_text: TEXT_1,
        keys: "3G:%s/o\\(\\_.\\)/_\\1/<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :1,2s/\\n/ /",
        initial_text: TEXT_1,
        keys: "3G:1,2s/\\n/ /<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\(two\\)\\n\\(three\\)/\\2\\r\\1/",
        initial_text: TEXT_1,
        keys: "3G:%s/\\(two\\)\\n\\(three\\)/\\2\\r\\1/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/\\(two\\)\\n\\(three\\)/\\2\\r\\1/",
        initial_text: TEXT_1,
        keys: "3G:%s/\\(two\\)\\n\\(three\\)/\\2\\r\\1/<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :2,3s/\\n//",
        initial_text: TEXT_1,
        keys: "3G:2,3s/\\n//<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: redo of :2,3s/\\n//",
        initial_text: TEXT_1,
        keys: "3G:2,3s/\\n//<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/e\\nt/E\\rT/g",
        initial_text: TEXT_1,
        keys: "3G:%s/e\\nt/E\\rT/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :%s/e\\nt/E\\rT/g",
        initial_text: TEXT_1,
        keys: "3G:%s/e\\nt/E\\rT/g<CR>u",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\n/\\r\\r/",
        initial_text: TEXT_1,
        keys: "3G:%s/\\n/\\r\\r/<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: the cursor after :2s/\\_s\\+/_/g",
        initial_text: TEXT_1,
        keys: "3G:2s/\\_s\\+/_/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: undo of :2s/\\_s\\+/_/g",
        initial_text: TEXT_1,
        keys: "3G:2s/\\_s\\+/_/g<CR>u",
    },
    OracleCase {
        name: "substitute: redo of :2s/\\_s\\+/_/g",
        initial_text: TEXT_1,
        keys: "3G:2s/\\_s\\+/_/g<CR>u<C-r>",
    },
    OracleCase {
        name: "substitute: the cursor after :%s/\\(e\\)\\_s*/\\1\\r/g",
        initial_text: TEXT_1,
        keys: "3G:%s/\\(e\\)\\_s*/\\1\\r/g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: mark split, 3Gma:2s/ /\\r/<CR>'aix<Esc>",
        initial_text: TEXT_1,
        keys: "3Gma:2s/ /\\r/<CR>'aix<Esc>",
    },
    OracleCase {
        name: "substitute: mark join, 4Gma:2s/\\n/ /<CR>'aix<Esc>",
        initial_text: TEXT_1,
        keys: "4Gma:2s/\\n/ /<CR>'aix<Esc>",
    },
    OracleCase {
        name: "substitute: mark swap removed, 3Gma:2s/\\(two two\\)\\n\\(three\\)/\\2\\r\\1/<CR>'aix<Esc>",
        initial_text: TEXT_1,
        keys: "3Gma:2s/\\(two two\\)\\n\\(three\\)/\\2\\r\\1/<CR>'aix<Esc>",
    },
    OracleCase {
        name: "substitute: marks change, gg:2,3s/ /\\r/<CR>`[v`]<Esc>ix<Esc>",
        initial_text: TEXT_1,
        keys: "gg:2,3s/ /\\r/<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "substitute: marks change 2, gg:%s/o/0/g<CR>`[v`]<Esc>ix<Esc>",
        initial_text: TEXT_1,
        keys: "gg:%s/o/0/g<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "substitute: report two, j:%s/bar\\|baz/X/<CR>",
        initial_text: TEXT_0,
        keys: "j:%s/bar\\|baz/X/<CR>",
    },
    OracleCase {
        name: "substitute: print p, j:s/foo/X/p<CR>ix<Esc>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/p<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: print l, j:s/foo/X/l<CR>ix<Esc>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/l<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: print hash, j:s/foo/X/#<CR>ix<Esc>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/#<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute: r flag, j:s/foo/X/<CR>/bar<CR>:s//Y/r<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/X/<CR>/bar<CR>:s//Y/r<CR>",
    },
    OracleCase {
        name: "substitute: unicode, gg:%s/é/e/g<CR>",
        initial_text: TEXT_2,
        keys: "gg:%s/é/e/g<CR>",
    },
    OracleCase {
        name: "substitute: unicode case, gg:%s/é\\+/\\U&/g<CR>",
        initial_text: TEXT_3,
        keys: "gg:%s/é\\+/\\U&/g<CR>",
    },
    OracleCase {
        name: "substitute: empty match unicode, gg:s/x*/-/g<CR>",
        initial_text: TEXT_4,
        keys: "gg:s/x*/-/g<CR>",
    },
    OracleCase {
        name: "substitute: literal cr, j:s/foo/a<C-v><CR>b/<CR>",
        initial_text: TEXT_0,
        keys: "j:s/foo/a<C-v><CR>b/<CR>",
    },
    OracleCase {
        name: "substitute: newline in class, gg:%s/a[^x]b/X/<CR>",
        initial_text: TEXT_5,
        keys: "gg:%s/a[^x]b/X/<CR>",
    },
    OracleCase {
        name: "substitute of line breaks: the cursor after :s/\\n//",
        initial_text: TEXT_6,
        keys: "2Gll:s/\\n//<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: undo of :s/\\n//",
        initial_text: TEXT_6,
        keys: "2Gll:s/\\n//<CR>u",
    },
    OracleCase {
        name: "substitute of line breaks: the cursor after :2,3s/\\n//",
        initial_text: TEXT_6,
        keys: "2Gll:2,3s/\\n//<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: the cursor after :%s/\\n//",
        initial_text: TEXT_6,
        keys: "2Gll:%s/\\n//<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: undo of :%s/\\n//",
        initial_text: TEXT_6,
        keys: "2Gll:%s/\\n//<CR>u",
    },
    OracleCase {
        name: "substitute of line breaks: the cursor after :%s/\\n//g",
        initial_text: TEXT_6,
        keys: "2Gll:%s/\\n//g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: the cursor after :2s/\\n//g",
        initial_text: TEXT_6,
        keys: "2Gll:2s/\\n//g<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: undo of :2s/\\n//g",
        initial_text: TEXT_6,
        keys: "2Gll:2s/\\n//g<CR>u",
    },
    OracleCase {
        name: "substitute of line breaks: the cursor after :$s/\\n//",
        initial_text: TEXT_6,
        keys: "2Gll:$s/\\n//<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: the cursor after :s/\\n//e",
        initial_text: TEXT_6,
        keys: "2Gll:s/\\n//e<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: undo of :s/\\n//e",
        initial_text: TEXT_6,
        keys: "2Gll:s/\\n//e<CR>u",
    },
    OracleCase {
        name: "substitute of line breaks: the cursor after :s/\\n// 3",
        initial_text: TEXT_6,
        keys: "2Gll:s/\\n// 3<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: the cursor after :s#\\n##",
        initial_text: TEXT_6,
        keys: "2Gll:s#\\n##<CR>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: undo of :s#\\n##",
        initial_text: TEXT_6,
        keys: "2Gll:s#\\n##<CR>u",
    },
    OracleCase {
        name: "substitute of line breaks: jmarks, 3Gma:2,3s/\\n//<CR>'aix<Esc>",
        initial_text: TEXT_6,
        keys: "3Gma:2,3s/\\n//<CR>'aix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: jmarks brackets, 2G:2,3s/\\n//<CR>`[v`]<Esc>ix<Esc>",
        initial_text: TEXT_6,
        keys: "2G:2,3s/\\n//<CR>`[v`]<Esc>ix<Esc>",
    },
    OracleCase {
        name: "substitute of line breaks: jrepeat, 2G:s/\\n//<CR>:&<CR>ix<Esc>",
        initial_text: TEXT_6,
        keys: "2G:s/\\n//<CR>:&<CR>ix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yyyyyyyyix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/gc",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yyyyyyyyu",
    },
    OracleCase {
        name: "confirmed substitute: redo of :%s/foo/XY/gc",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yyyyyyyyu<C-r>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>nnnnnnnnix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>nnnnnnnnix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>ynynynynix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>ynynynynix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>ynynynynu",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>ynynynynu",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>aix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>aix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: redo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>au<C-r>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>au<C-r>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>yaix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yaix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>yau",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yau",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>lix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>lix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>nlix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>nlix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>nlu",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>nlu",
    },
    OracleCase {
        name: "confirmed substitute: redo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>nlu<C-r>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>nlu<C-r>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>qix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>qix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>yqix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yqix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>yqu",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yqu",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>y<Esc>ix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>y<Esc>ix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: redo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>y<Esc>u<C-r>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>y<Esc>u<C-r>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR><Esc>ix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR><Esc>ix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR><Esc>u",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR><Esc>u",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>yn<C-c>ix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yn<C-c>ix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/c",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/c<CR>yyyyix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/c",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/c<CR>yyyyu",
    },
    OracleCase {
        name: "confirmed substitute: redo of :%s/foo/XY/c",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/c<CR>yyyyu<C-r>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/c from 3Gll:%s/foo/XY/c<CR>nynyix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/c<CR>nynyix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>zzYy<Space>Ryqix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>zzYy<Space>Ryqix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>zzYy<Space>Ryqu",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>zzYy<Space>Ryqu",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR><C-e><C-y>yqix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR><C-e><C-y>yqix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: redo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR><C-e><C-y>yqu<C-r>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR><C-e><C-y>yqu<C-r>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>yyyyyyynix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yyyyyyynix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>yyyyyyynu",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>yyyyyyynu",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gc from 3Gll:%s/foo/XY/gc<CR>nnnnnnnyix<Esc>",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gc<CR>nnnnnnnyix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: the cursor after :%s/foo/XY/gce",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gce<CR>yqix<Esc>",
    },
    OracleCase {
        name: "confirmed substitute: undo of :%s/foo/XY/gce",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gce<CR>yqu",
    },
    OracleCase {
        name: "confirmed substitute: redo of :%s/foo/XY/gce",
        initial_text: TEXT_7,
        keys: "3Gll:%s/foo/XY/gce<CR>yqu<C-r>",
    },
    OracleCase {
        name: "confirmed substitute: c none, qa:%s/zz/y/gc<CR>xq2G@a",
        initial_text: TEXT_7,
        keys: "qa:%s/zz/y/gc<CR>xq2G@a",
    },
    OracleCase {
        name: "confirmed substitute: c split, gg:%s/foo/a\\rb/gc<CR>yynya",
        initial_text: TEXT_7,
        keys: "gg:%s/foo/a\\rb/gc<CR>yynya",
    },
    OracleCase {
        name: "confirmed substitute: c join, gg:%s/\\n/ /gc<CR>ynya",
        initial_text: TEXT_7,
        keys: "gg:%s/\\n/ /gc<CR>ynya",
    },
    OracleCase {
        name: "confirmed substitute: c join all, gg:%s/\\n/ /gc<CR>a",
        initial_text: TEXT_7,
        keys: "gg:%s/\\n/ /gc<CR>a",
    },
    OracleCase {
        name: "confirmed substitute: c multiline, gg:%s/foo\\nfoo/X/gc<CR>yy",
        initial_text: TEXT_7,
        keys: "gg:%s/foo\\nfoo/X/gc<CR>yy",
    },
    OracleCase {
        name: "confirmed substitute: c empty, gg:%s/x*/-/gc<CR>yyyq",
        initial_text: TEXT_8,
        keys: "gg:%s/x*/-/gc<CR>yyyq",
    },
    OracleCase {
        name: "confirmed substitute: c macro, qa:s/foo/XY/c<CR>yq2G@a",
        initial_text: TEXT_7,
        keys: "qa:s/foo/XY/c<CR>yq2G@a",
    },
    OracleCase {
        name: "confirmed substitute: c macro more, qa:%s/foo/XY/gc<CR>ynqq4G@a",
        initial_text: TEXT_7,
        keys: "qa:%s/foo/XY/gc<CR>ynqq4G@a",
    },
    OracleCase {
        name: "confirmed substitute: c macro pending, qa:s/foo/XY/c<CR>qy3G@ay",
        initial_text: TEXT_7,
        keys: "qa:s/foo/XY/c<CR>qy3G@ay",
    },
    OracleCase {
        name: "confirmed substitute: c then repeat, gg:s/foo/XY/c<CR>yj&&y",
        initial_text: TEXT_7,
        keys: "gg:s/foo/XY/c<CR>yj&&y",
    },
    OracleCase {
        name: "confirmed substitute: c repeat keep, gg:s/foo/XY/c<CR>yj:&&<CR>n",
        initial_text: TEXT_7,
        keys: "gg:s/foo/XY/c<CR>yj:&&<CR>n",
    },
    OracleCase {
        name: "confirmed substitute: c repeat plain, gg:s/foo/XY/c<CR>yj:&<CR>",
        initial_text: TEXT_7,
        keys: "gg:s/foo/XY/c<CR>yj:&<CR>",
    },
    OracleCase {
        name: "confirmed substitute: c bar, gg:s/foo/XY/c|d<CR>y",
        initial_text: TEXT_7,
        keys: "gg:s/foo/XY/c|d<CR>y",
    },
    OracleCase {
        name: "confirmed substitute: c bar q, gg:s/foo/XY/c|d<CR>q",
        initial_text: TEXT_7,
        keys: "gg:s/foo/XY/c|d<CR>q",
    },
    OracleCase {
        name: "confirmed substitute: c global, gg:g/foo/s/foo/XY/c<CR>ynqy",
        initial_text: TEXT_7,
        keys: "gg:g/foo/s/foo/XY/c<CR>ynqy",
    },
    OracleCase {
        name: "confirmed substitute: c global all, gg:g/foo/s/foo/XY/c<CR>aaaa",
        initial_text: TEXT_7,
        keys: "gg:g/foo/s/foo/XY/c<CR>aaaa",
    },
    OracleCase {
        name: "confirmed substitute: c report, gg:%s/foo/XY/gc<CR>ayyy",
        initial_text: TEXT_7,
        keys: "gg:%s/foo/XY/gc<CR>ayyy",
    },
    OracleCase {
        name: "confirmed substitute: c dot, ggx:2s/foo/XY/c<CR>y3G.",
        initial_text: TEXT_7,
        keys: "ggx:2s/foo/XY/c<CR>y3G.",
    },
    OracleCase {
        name: "confirmed substitute: c norm, gg:%norm :s/foo/XY/c<C-v><CR><CR>",
        initial_text: TEXT_7,
        keys: "gg:%norm :s/foo/XY/c<C-v><CR><CR>",
    },
    OracleCase {
        name: "confirmed substitute: c norm y, gg:%norm :s/foo/XY/c<C-v><CR>y<CR>",
        initial_text: TEXT_7,
        keys: "gg:%norm :s/foo/XY/c<C-v><CR>y<CR>",
    },
    OracleCase {
        name: "newline pattern: /b\\n*c<CR>x",
        initial_text: TEXT_9,
        keys: "/b\\n*c<CR>x",
    },
    OracleCase {
        name: "newline pattern: /b\\*\\n*c<CR>x",
        initial_text: TEXT_9,
        keys: "/b\\*\\n*c<CR>x",
    },
    OracleCase {
        name: "newline pattern: /\\n*<CR>nx",
        initial_text: TEXT_9,
        keys: "/\\n*<CR>nx",
    },
    OracleCase {
        name: "newline pattern: /d\\n^\\*<CR>x",
        initial_text: TEXT_9,
        keys: "/d\\n^\\*<CR>x",
    },
    OracleCase {
        name: "newline pattern: /d\\n\\*e<CR>x",
        initial_text: TEXT_9,
        keys: "/d\\n\\*e<CR>x",
    },
    OracleCase {
        name: "newline pattern: /*ef<CR>x",
        initial_text: TEXT_9,
        keys: "/*ef<CR>x",
    },
    OracleCase {
        name: "newline pattern: /\\n\\+<CR>x",
        initial_text: TEXT_9,
        keys: "/\\n\\+<CR>x",
    },
    OracleCase {
        name: "newline pattern: /d\\n\\{1}<CR>x",
        initial_text: TEXT_9,
        keys: "/d\\n\\{1}<CR>x",
    },
    OracleCase {
        name: "newline pattern: :%s/\\n*e/E/<CR>",
        initial_text: TEXT_9,
        keys: ":%s/\\n*e/E/<CR>",
    },
    OracleCase {
        name: "newline pattern: :%s/x\\n*/-/g<CR>",
        initial_text: TEXT_9,
        keys: ":%s/x\\n*/-/g<CR>",
    },
];
