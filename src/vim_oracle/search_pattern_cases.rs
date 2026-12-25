use super::OracleCase;

const TEXT: &str = "foo Bar_9 baz  42 0x1F\n\tfoobar(x) a.b a*b [q] ~q\nfoo\nbar foo^$ end.\nÉté 中文 x+y=z {n} <tag>\n  aaa aaaa  ABC abc oo-oo\n";

/// One case or more for each atom of `:help pattern`. Most select from the
/// start of a match to its end and delete it, so both ends show.
pub(super) const SEARCH_PATTERN_CASES: &[OracleCase] = &[
    OracleCase {
        name: "dot takes any character",
        initial_text: TEXT,
        keys: "/a.b<CR>v//e<CR>d",
    },
    OracleCase {
        name: "very nomagic after very magic turns specials off",
        initial_text: TEXT,
        keys: "/\\va(\\.|x)b\\Va.b<CR>v//e<CR>d",
    },
    OracleCase {
        name: "very magic groups branches and counts",
        initial_text: TEXT,
        keys: "/\\v(foo|bar){2}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "nomagic needs a backslash before dot and star",
        initial_text: TEXT,
        keys: "/\\Ma.b<CR>v//e<CR>d",
    },
    OracleCase {
        name: "nomagic with escaped dot takes any character",
        initial_text: TEXT,
        keys: "/\\Mz\\.b\\|y\\.z<CR>v//e<CR>d",
    },
    OracleCase {
        name: "very nomagic keeps brackets literal",
        initial_text: TEXT,
        keys: "/\\V[q]<CR>v//e<CR>d",
    },
    OracleCase {
        name: "magic can be turned on again in the middle",
        initial_text: TEXT,
        keys: "/\\V*\\mb.\\[<CR>v//e<CR>d",
    },
    OracleCase {
        name: "caret is an anchor at the start of the pattern",
        initial_text: TEXT,
        keys: "/^bar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "caret in the middle is literal",
        initial_text: TEXT,
        keys: "/o^$<CR>v//e<CR>d",
    },
    OracleCase {
        name: "escaped dollar is literal",
        initial_text: TEXT,
        keys: "/\\^\\$<CR>v//e<CR>d",
    },
    OracleCase {
        name: "dollar is an anchor at the end of the pattern",
        initial_text: TEXT,
        keys: "/end.$<CR>v//e<CR>d",
    },
    OracleCase {
        name: "dollar before a branch bar is an anchor",
        initial_text: TEXT,
        keys: "/1F$\\|zzz<CR>v//e<CR>d",
    },
    OracleCase {
        name: "underscore caret anchors inside a pattern",
        initial_text: TEXT,
        keys: "/x\\_s*\\_^bar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "underscore dollar anchors inside a pattern",
        initial_text: TEXT,
        keys: "/end.\\_$<CR>v//e<CR>d",
    },
    OracleCase {
        name: "star at the start of a branch is literal",
        initial_text: TEXT,
        keys: "/*b<CR>v//e<CR>d",
    },
    OracleCase {
        name: "plus takes one or more",
        initial_text: TEXT,
        keys: "/a\\+ <CR>v//e<CR>d",
    },
    OracleCase {
        name: "equals makes an atom optional",
        initial_text: TEXT,
        keys: "/ba\\=r<CR>v//e<CR>d",
    },
    OracleCase {
        name: "question mark makes an atom optional",
        initial_text: TEXT,
        keys: "/ab\\?c<CR>v//e<CR>d",
    },
    OracleCase {
        name: "braces take an exact count",
        initial_text: TEXT,
        keys: "/a\\{3}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "braces take at least a count",
        initial_text: TEXT,
        keys: "/a\\{3,}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "braces take at most a count",
        initial_text: TEXT,
        keys: "/ a\\{,2}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "lazy braces take as few as possible",
        initial_text: TEXT,
        keys: "/a\\{-2,}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "lazy star stops at the first end",
        initial_text: TEXT,
        keys: "/f.\\{-}a<CR>v//e<CR>d",
    },
    OracleCase {
        name: "reversed bounds are the same range",
        initial_text: TEXT,
        keys: "/a\\{4,2}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "groups capture for a back reference",
        initial_text: TEXT,
        keys: "/\\(o\\)\\1-\\1\\1<CR>v//e<CR>d",
    },
    OracleCase {
        name: "group without a number can repeat",
        initial_text: TEXT,
        keys: "/\\%(a\\+ \\)\\{2}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "first branch that matches wins",
        initial_text: TEXT,
        keys: "/a\\|aaaa<CR>v//e<CR>d",
    },
    OracleCase {
        name: "and requires both branches at one place",
        initial_text: TEXT,
        keys: "/foob..\\&...<CR>v//e<CR>d",
    },
    OracleCase {
        name: "word start and end",
        initial_text: TEXT,
        keys: "/\\<lt>foo\\><CR>v//e<CR>d",
    },
    OracleCase {
        name: "word end does not stop before an underscore",
        initial_text: TEXT,
        keys: "/Bar\\><CR>v//e<CR>d",
    },
    OracleCase {
        name: "match start mark drops the lead",
        initial_text: TEXT,
        keys: "/foo\\zsbar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "match end mark drops the tail",
        initial_text: TEXT,
        keys: "/foo\\zebar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "look ahead requires what follows",
        initial_text: TEXT,
        keys: "/foo\\(bar\\)\\@=<CR>v//e<CR>d",
    },
    OracleCase {
        name: "negative look ahead refuses what follows",
        initial_text: TEXT,
        keys: "/foo\\%(bar\\)\\@!.<CR>v//e<CR>d",
    },
    OracleCase {
        name: "look behind requires what precedes",
        initial_text: TEXT,
        keys: "/\\%(foo\\)\\@<lt>=bar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "negative look behind refuses what precedes",
        initial_text: TEXT,
        keys: "/\\%(foo\\)\\@<lt>!bar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "look behind with a byte count",
        initial_text: TEXT,
        keys: "/\\%(foo\\)\\@3<lt>=bar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "look behind count too small finds nothing",
        initial_text: TEXT,
        keys: "/\\%(foo\\)\\@2<lt>=bar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "atomic group gives nothing back",
        initial_text: TEXT,
        keys: "/\\(a*\\)\\@>a\\|z<CR>v//e<CR>d",
    },
    OracleCase {
        name: "collection with a range",
        initial_text: TEXT,
        keys: "/[0-9A-F]\\+x\\=<CR>v//e<CR>d",
    },
    OracleCase {
        name: "negated collection",
        initial_text: TEXT,
        keys: "/[^a-z \\t]\\+<CR>v//e<CR>d",
    },
    OracleCase {
        name: "closing bracket first in a collection is literal",
        initial_text: TEXT,
        keys: "/[]q]\\+<CR>v//e<CR>d",
    },
    OracleCase {
        name: "unclosed bracket is literal",
        initial_text: TEXT,
        keys: "/[q]\\|[t<CR>v//e<CR>d",
    },
    OracleCase {
        name: "collection escapes",
        initial_text: TEXT,
        keys: "/[\\]\\^\\-\\\\]\\+<CR>v//e<CR>d",
    },
    OracleCase {
        name: "collection decimal and hex codes",
        initial_text: TEXT,
        keys: "/[\\d97\\x62]\\+<CR>v//e<CR>d",
    },
    OracleCase {
        name: "collection with a tab escape",
        initial_text: TEXT,
        keys: "/[\\t]foo<CR>v//e<CR>d",
    },
    OracleCase {
        name: "underscore collection crosses lines",
        initial_text: TEXT,
        keys: "/o\\_[x]*\\nbar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "posix alpha",
        initial_text: TEXT,
        keys: "/[[:alpha:]]\\+_[[:digit:]]<CR>v//e<CR>d",
    },
    OracleCase {
        name: "posix upper includes accented letters",
        initial_text: TEXT,
        keys: "/[[:upper:]]t[[:lower:]]<CR>v//e<CR>d",
    },
    OracleCase {
        name: "posix punct",
        initial_text: TEXT,
        keys: "/[[:punct:]]\\{2}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "posix space and xdigit",
        initial_text: TEXT,
        keys: "/[[:space:]][[:xdigit:]]\\{2}[[:space:]]<CR>v//e<CR>d",
    },
    OracleCase {
        name: "identifier class",
        initial_text: TEXT,
        keys: "/\\i\\+<CR>v//e<CR>d",
    },
    OracleCase {
        name: "identifier class without digits",
        initial_text: TEXT,
        keys: "/_\\I*<CR>v//e<CR>d",
    },
    OracleCase {
        name: "keyword class",
        initial_text: TEXT,
        keys: "/\\k\\+=<CR>v//e<CR>d",
    },
    OracleCase {
        name: "keyword class without digits",
        initial_text: TEXT,
        keys: "/x\\K<CR>v//e<CR>d",
    },
    OracleCase {
        name: "file name class",
        initial_text: TEXT,
        keys: "/\\f\\+(<CR>v//e<CR>d",
    },
    OracleCase {
        name: "file name class without digits",
        initial_text: TEXT,
        keys: "/\\F\\+x<CR>v//e<CR>d",
    },
    OracleCase {
        name: "printable class",
        initial_text: TEXT,
        keys: "/x\\p\\+<CR>v//e<CR>d",
    },
    OracleCase {
        name: "printable class without digits",
        initial_text: TEXT,
        keys: "/0\\P\\+<CR>v//e<CR>d",
    },
    OracleCase {
        name: "space and non space",
        initial_text: TEXT,
        keys: "/\\s\\S\\+<CR>v//e<CR>d",
    },
    OracleCase {
        name: "digit and non digit",
        initial_text: TEXT,
        keys: "/\\d\\D<CR>v//e<CR>d",
    },
    OracleCase {
        name: "hex and non hex",
        initial_text: TEXT,
        keys: "/\\x\\+\\X<CR>v//e<CR>d",
    },
    OracleCase {
        name: "octal and non octal",
        initial_text: TEXT,
        keys: "/\\o\\+\\O<CR>v//e<CR>d",
    },
    OracleCase {
        name: "word and non word",
        initial_text: TEXT,
        keys: "/\\w\\+\\W<CR>v//e<CR>d",
    },
    OracleCase {
        name: "head and non head",
        initial_text: TEXT,
        keys: "/\\h\\+\\H<CR>v//e<CR>d",
    },
    OracleCase {
        name: "alpha and non alpha",
        initial_text: TEXT,
        keys: "/\\a\\+\\A<CR>v//e<CR>d",
    },
    OracleCase {
        name: "lower and non lower",
        initial_text: TEXT,
        keys: "/\\l\\+\\L<CR>v//e<CR>d",
    },
    OracleCase {
        name: "upper and non upper",
        initial_text: TEXT,
        keys: "/\\u\\+\\U<CR>v//e<CR>d",
    },
    OracleCase {
        name: "underscore class crosses lines",
        initial_text: TEXT,
        keys: "/foo\\_s\\+bar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "tab escape",
        initial_text: TEXT,
        keys: "/\\tfoo<CR>v//e<CR>d",
    },
    OracleCase {
        name: "newline joins two lines",
        initial_text: TEXT,
        keys: "/o\\nbar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "underscore dot crosses lines",
        initial_text: TEXT,
        keys: "/x)\\_.\\{-}end<CR>v//e<CR>d",
    },
    OracleCase {
        name: "decimal hex and unicode codes",
        initial_text: TEXT,
        keys: "/\\%d102\\%x6f\\%u006f\\%U00000062<CR>v//e<CR>d",
    },
    OracleCase {
        name: "octal code",
        initial_text: TEXT,
        keys: "/\\%o146oo<CR>v//e<CR>d",
    },
    OracleCase {
        name: "optional sequence takes what matches",
        initial_text: TEXT,
        keys: "/f\\%[oobaz]<CR>v//e<CR>d",
    },
    OracleCase {
        name: "combining and engine atoms are accepted",
        initial_text: TEXT,
        keys: "/\\%#=1fo\\Zo\\%C<CR>v//e<CR>d",
    },
    OracleCase {
        name: "ignore case atom",
        initial_text: TEXT,
        keys: "/abc\\c d\\=<CR>v//e<CR>d",
    },
    OracleCase {
        name: "match case atom beats ignorecase",
        initial_text: TEXT,
        keys: "/ABC\\C<CR>v//e<CR>d",
    },
    OracleCase {
        name: "tilde is the last replacement",
        initial_text: TEXT,
        keys: ":s/foo/./<CR>gg/a~b<CR>v//e<CR>d",
    },
    OracleCase {
        name: "escaped tilde is literal",
        initial_text: TEXT,
        keys: "/\\~q<CR>v//e<CR>d",
    },
    OracleCase {
        name: "start of file atom",
        initial_text: TEXT,
        keys: "/\\%^...<CR>v//e<CR>d",
    },
    OracleCase {
        name: "end of file atom",
        initial_text: TEXT,
        keys: "/..\\%$<CR>v//e<CR>d",
    },
    OracleCase {
        name: "line number atom",
        initial_text: TEXT,
        keys: "/\\%3lf<CR>v//e<CR>d",
    },
    OracleCase {
        name: "lines after a number",
        initial_text: TEXT,
        keys: "/\\%>3lfoo<CR>v//e<CR>d",
    },
    OracleCase {
        name: "lines before a number",
        initial_text: TEXT,
        keys: "/\\%<lt>2lB..<CR>v//e<CR>d",
    },
    OracleCase {
        name: "column atom",
        initial_text: TEXT,
        keys: "/\\%3c..<CR>v//e<CR>d",
    },
    OracleCase {
        name: "columns after a number",
        initial_text: TEXT,
        keys: "/\\%>20c.<CR>v//e<CR>d",
    },
    OracleCase {
        name: "virtual column atom",
        initial_text: TEXT,
        keys: "/\\%5vfoo<CR>v//e<CR>d",
    },
    OracleCase {
        name: "cursor line atom",
        initial_text: TEXT,
        keys: "3G/\\%.lf..<CR>v//e<CR>d",
    },
    OracleCase {
        name: "cursor position atom",
        initial_text: TEXT,
        keys: "2Gw/\\%#..<CR>x",
    },
    OracleCase {
        name: "mark line atom",
        initial_text: TEXT,
        keys: "3Gmmgg/\\%'mfoo<CR>x",
    },
    OracleCase {
        name: "visual area atom",
        initial_text: TEXT,
        keys: "2Gfove<Esc>gg0/\\%Vo<CR>x",
    },
    OracleCase {
        name: "ignorecase folds a range",
        initial_text: TEXT,
        keys: ":set ignorecase<CR>/[a-c]\\{3}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "ignorecase keeps lower class",
        initial_text: TEXT,
        keys: ":set ignorecase<CR>/\\l\\{3}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "ignorecase keeps upper class",
        initial_text: TEXT,
        keys: ":set ignorecase<CR>/\\u\\{2}<CR>v//e<CR>d",
    },
    OracleCase {
        name: "smartcase ignores the letter of an atom",
        initial_text: TEXT,
        keys: ":set ignorecase smartcase<CR>/\\Sar<CR>v//e<CR>d",
    },
    OracleCase {
        name: "smartcase counts a letter in a collection",
        initial_text: TEXT,
        keys: ":set ignorecase smartcase<CR>/[A]b<CR>v//e<CR>d",
    },
    OracleCase {
        name: "ignorecase folds accented letters",
        initial_text: TEXT,
        keys: ":set ignorecase<CR>/été<CR>v//e<CR>d",
    },
    OracleCase {
        name: "unknown escape is the letter",
        initial_text: TEXT,
        keys: "/\\qq\\|\\y+<CR>v//e<CR>d",
    },
    OracleCase {
        name: "invalid pattern does not move",
        initial_text: TEXT,
        keys: "2G/\\(foo<CR>x",
    },
    OracleCase {
        name: "unmatched close paren does not move",
        initial_text: TEXT,
        keys: "2Gw/o\\)<CR>x",
    },
    OracleCase {
        name: "multi after multi does not move",
        initial_text: TEXT,
        keys: "2G/a**<CR>x",
    },
    OracleCase {
        name: "caret alone lands on the next line start",
        initial_text: TEXT,
        keys: "w/^<CR>x",
    },
    OracleCase {
        name: "dollar lands on the last character",
        initial_text: TEXT,
        keys: "/$<CR>x",
    },
    OracleCase {
        name: "dollar repeats onto following lines",
        initial_text: TEXT,
        keys: "/$<CR>nnx",
    },
    OracleCase {
        name: "empty match of star moves one on",
        initial_text: TEXT,
        keys: "/z*<CR>x",
    },
    OracleCase {
        name: "newline pattern lands on the last character",
        initial_text: TEXT,
        keys: "/\\n<CR>x",
    },
    OracleCase {
        name: "two newlines find an empty line",
        initial_text: "one two\n\nthree\n",
        keys: "/\\n\\n<CR>x",
    },
    OracleCase {
        name: "newline with match start lands on the next line",
        initial_text: TEXT,
        keys: "/\\n\\zs<CR>nx",
    },
    OracleCase {
        name: "end of file is found once",
        initial_text: TEXT,
        keys: "/\\%$<CR>nx",
    },
    OracleCase {
        name: "backward dollar finds the line end above",
        initial_text: TEXT,
        keys: "G?$<CR>x",
    },
    OracleCase {
        name: "non overlapping matches from the line start",
        initial_text: "aaaaa aaa\n",
        keys: "/aa<CR>nx",
    },
    OracleCase {
        name: "backward search walks non overlapping matches",
        initial_text: "aaaaa aaa\n",
        keys: "$?aa<CR>x",
    },
    OracleCase {
        name: "backward search takes a match ending after the cursor",
        initial_text: "abcabc\n",
        keys: "ll?abc<CR>x",
    },
];
