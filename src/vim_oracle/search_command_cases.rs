use super::OracleCase;

const TEXT: &str = "one two one two\n  three one\nfour one five\n\nsix one one\n";
const TEXT_1: &str = "one two three\nfour two five\n  six seven\neight two nine\n";
const TEXT_2: &str = "foo foobar foo\nfoo x.y x.y *p *p\n  == != ==\nfoo== bar==\nAbc abc ABC\n";
const TEXT_3: &str = "one two one\ntwo one two\nxx one\n";

/// Search offsets, counts, operators with a search as their motion, Visual
/// mode, `*` and `#`, and `gn`.
pub(super) const SEARCH_COMMAND_CASES: &[OracleCase] = &[
    OracleCase {
        name: "end offset lands on the last character",
        initial_text: TEXT,
        keys: "/one/e<CR>ix<Esc>",
    },
    OracleCase {
        name: "end offset plus one",
        initial_text: TEXT,
        keys: "/one/e+1<CR>x",
    },
    OracleCase {
        name: "end offset minus one",
        initial_text: TEXT,
        keys: "/one/e-1<CR>x",
    },
    OracleCase {
        name: "end offset bare number",
        initial_text: TEXT,
        keys: "/one/e2<CR>x",
    },
    OracleCase {
        name: "end offset past the start",
        initial_text: TEXT,
        keys: "/one/e-9<CR>x",
    },
    OracleCase {
        name: "end offset across lines",
        initial_text: TEXT,
        keys: "/one/e+20<CR>x",
    },
    OracleCase {
        name: "end offset repeat moves on",
        initial_text: TEXT,
        keys: "/one/e<CR>nx",
    },
    OracleCase {
        name: "end offset repeat backward",
        initial_text: TEXT,
        keys: "/one/e<CR>Nx",
    },
    OracleCase {
        name: "end offset plus repeat moves on",
        initial_text: TEXT,
        keys: "/one/e+1<CR>nnx",
    },
    OracleCase {
        name: "start offset",
        initial_text: TEXT,
        keys: "/one/s<CR>x",
    },
    OracleCase {
        name: "start offset plus repeat",
        initial_text: TEXT,
        keys: "/one/s+1<CR>nx",
    },
    OracleCase {
        name: "start offset minus repeat",
        initial_text: TEXT,
        keys: "/one/s-1<CR>nnx",
    },
    OracleCase {
        name: "begin offset minus",
        initial_text: TEXT,
        keys: "/one/b-1<CR>x",
    },
    OracleCase {
        name: "bare plus after e",
        initial_text: TEXT,
        keys: "/one/e+<CR>x",
    },
    OracleCase {
        name: "bare minus after e",
        initial_text: TEXT,
        keys: "/one/e-<CR>x",
    },
    OracleCase {
        name: "line offset down",
        initial_text: TEXT,
        keys: "/one/+1<CR>x",
    },
    OracleCase {
        name: "line offset repeat",
        initial_text: TEXT,
        keys: "/one/+1<CR>nnx",
    },
    OracleCase {
        name: "line offset up",
        initial_text: TEXT,
        keys: "/one/-1<CR>x",
    },
    OracleCase {
        name: "line offset number",
        initial_text: TEXT,
        keys: "/one/2<CR>x",
    },
    OracleCase {
        name: "line offset bare plus",
        initial_text: TEXT,
        keys: "/one/+<CR>x",
    },
    OracleCase {
        name: "line offset bare minus",
        initial_text: TEXT,
        keys: "/one/-<CR>x",
    },
    OracleCase {
        name: "line offset zero",
        initial_text: TEXT,
        keys: "/one/0<CR>x",
    },
    OracleCase {
        name: "line offset past the end",
        initial_text: TEXT,
        keys: "/one/+99<CR>x",
    },
    OracleCase {
        name: "empty search keeps the offset",
        initial_text: TEXT,
        keys: "/one/e<CR>/<CR>x",
    },
    OracleCase {
        name: "two slashes drop the offset",
        initial_text: TEXT,
        keys: "/one/e<CR>//<CR>x",
    },
    OracleCase {
        name: "new pattern drops the offset",
        initial_text: TEXT,
        keys: "/one/e<CR>/two<CR>x",
    },
    OracleCase {
        name: "empty pattern with an offset",
        initial_text: TEXT,
        keys: "/one<CR>//e<CR>x",
    },
    OracleCase {
        name: "question mark reuses the pattern and offset",
        initial_text: TEXT,
        keys: "/one/e<CR>?<CR>x",
    },
    OracleCase {
        name: "two question marks",
        initial_text: TEXT,
        keys: "/one/e<CR>??<CR>x",
    },
    OracleCase {
        name: "backward end offset",
        initial_text: TEXT,
        keys: "G?one?e<CR>x",
    },
    OracleCase {
        name: "backward begin offset repeat",
        initial_text: TEXT,
        keys: "G?one?b+1<CR>nx",
    },
    OracleCase {
        name: "backward line offset",
        initial_text: TEXT,
        keys: "G?one?-1<CR>x",
    },
    OracleCase {
        name: "backward start offset repeat",
        initial_text: TEXT,
        keys: "G?one?s-2<CR>nx",
    },
    OracleCase {
        name: "semicolon runs a second search",
        initial_text: TEXT,
        keys: "/one/;/two<CR>x",
    },
    OracleCase {
        name: "semicolon backward",
        initial_text: TEXT,
        keys: "/three/;?two<CR>x",
    },
    OracleCase {
        name: "semicolon second search fails",
        initial_text: TEXT,
        keys: "/one/;/zzz<CR>x",
    },
    OracleCase {
        name: "semicolon first search fails",
        initial_text: TEXT,
        keys: "/zzz/;/one<CR>x",
    },
    OracleCase {
        name: "semicolon with offsets",
        initial_text: TEXT,
        keys: "/three/+1;/one/e<CR>x",
    },
    OracleCase {
        name: "semicolon keeps the last pattern",
        initial_text: TEXT,
        keys: "/three/;/one<CR>nx",
    },
    OracleCase {
        name: "semicolon without a slash is literal",
        initial_text: TEXT,
        keys: "/one;two<CR>x",
    },
    OracleCase {
        name: "semicolon not followed by a search",
        initial_text: TEXT,
        keys: "/one/;two<CR>x",
    },
    OracleCase {
        name: "trailing text after the offset is ignored",
        initial_text: TEXT,
        keys: "/one/exyz<CR>x",
    },
    OracleCase {
        name: "semicolon after an offset alone is an error",
        initial_text: TEXT,
        keys: "/one/e;<CR>x",
    },
    OracleCase {
        name: "count before the prompt",
        initial_text: TEXT,
        keys: "2/one<CR>x",
    },
    OracleCase {
        name: "count with an end offset",
        initial_text: TEXT,
        keys: "2/one/e<CR>x",
    },
    OracleCase {
        name: "count with a line offset",
        initial_text: TEXT,
        keys: "3/one/+1<CR>x",
    },
    OracleCase {
        name: "count with an empty prompt",
        initial_text: TEXT,
        keys: "/one/e<CR>gg02/<CR>x",
    },
    OracleCase {
        name: "count before question mark",
        initial_text: TEXT,
        keys: "G2?one<CR>x",
    },
    OracleCase {
        name: "count before n",
        initial_text: TEXT,
        keys: "/one<CR>3nx",
    },
    OracleCase {
        name: "count before N",
        initial_text: TEXT,
        keys: "/one<CR>2Nx",
    },
    OracleCase {
        name: "count larger than the matches",
        initial_text: TEXT,
        keys: "99/one<CR>x",
    },
    OracleCase {
        name: "separator inside a collection",
        initial_text: "a b/c d/e\n",
        keys: "/[/]<CR>x",
    },
    OracleCase {
        name: "escaped separator",
        initial_text: "a b/c d\n",
        keys: "/b\\/c<CR>x",
    },
    OracleCase {
        name: "escaped question mark in a backward search",
        initial_text: "ax x? x b\n",
        keys: "$?x\\?<CR>x",
    },
    OracleCase {
        name: "unclosed bracket takes the separator",
        initial_text: "xx a[/e b\n",
        keys: "/a[/e<CR>x",
    },
    OracleCase {
        name: "escaped bracket leaves the separator",
        initial_text: "a [x] b\n",
        keys: "/\\[/e<CR>x",
    },
    OracleCase {
        name: "empty line dollar",
        initial_text: "ab\n\ncd\n",
        keys: "/^$<CR>ix<Esc>",
    },
    OracleCase {
        name: "offset on a zero width match",
        initial_text: "ab\ncd\n",
        keys: "/$/e<CR>x",
    },
    OracleCase {
        name: "search history keeps the offset",
        initial_text: TEXT_1,
        keys: "/two/e<CR>gg0/<Up><CR>x",
    },
    OracleCase {
        name: "incomplete pattern while typing",
        initial_text: TEXT_1,
        keys: "/t\\(wo\\)<CR>x",
    },
    OracleCase {
        name: "escape restores after a regex preview",
        initial_text: TEXT_1,
        keys: "/t\\w<Esc>x",
    },
    OracleCase {
        name: "failed pattern restores the cursor",
        initial_text: TEXT_1,
        keys: "w/s\\d<CR>x",
    },
    OracleCase {
        name: "delete to a search",
        initial_text: TEXT_1,
        keys: "d/two<CR>",
    },
    OracleCase {
        name: "delete to a search from inside a line",
        initial_text: TEXT_1,
        keys: "ld/two<CR>",
    },
    OracleCase {
        name: "delete to the end of a match",
        initial_text: TEXT_1,
        keys: "d/two/e<CR>",
    },
    OracleCase {
        name: "delete with line offset zero",
        initial_text: TEXT_1,
        keys: "d/two/+0<CR>",
    },
    OracleCase {
        name: "delete with line offset",
        initial_text: TEXT_1,
        keys: "d/two/+1<CR>",
    },
    OracleCase {
        name: "delete backward to a search",
        initial_text: TEXT_1,
        keys: "jwd?two<CR>",
    },
    OracleCase {
        name: "delete to a later line is charwise",
        initial_text: TEXT_1,
        keys: "d/five<CR>",
    },
    OracleCase {
        name: "delete to a line start is linewise",
        initial_text: TEXT_1,
        keys: "d/four<CR>",
    },
    OracleCase {
        name: "delete to an indented line start",
        initial_text: TEXT_1,
        keys: "d/six<CR>",
    },
    OracleCase {
        name: "delete to a missing pattern does nothing",
        initial_text: TEXT_1,
        keys: "d/zzz<CR>x",
    },
    OracleCase {
        name: "escape cancels the operator prompt",
        initial_text: TEXT_1,
        keys: "d/two<Esc>x",
    },
    OracleCase {
        name: "backspace cancels the operator prompt",
        initial_text: TEXT_1,
        keys: "d/<BS>x",
    },
    OracleCase {
        name: "change to a search",
        initial_text: TEXT_1,
        keys: "c/two<CR>X<Esc>",
    },
    OracleCase {
        name: "yank to a search",
        initial_text: TEXT_1,
        keys: "y/two<CR>P",
    },
    OracleCase {
        name: "indent to a search",
        initial_text: TEXT_1,
        keys: ">/four<CR>",
    },
    OracleCase {
        name: "dedent to a search",
        initial_text: TEXT_1,
        keys: "3G<lt>/nine<CR>",
    },
    OracleCase {
        name: "upper case to a search",
        initial_text: TEXT_1,
        keys: "gU/two<CR>",
    },
    OracleCase {
        name: "lower case to a search",
        initial_text: TEXT_1,
        keys: "gu/TWO<CR>x",
    },
    OracleCase {
        name: "toggle case to a search",
        initial_text: TEXT_1,
        keys: "g~/five<CR>",
    },
    OracleCase {
        name: "comment to a search",
        initial_text: TEXT_1,
        keys: "gc/five<CR>",
    },
    OracleCase {
        name: "count before the operator",
        initial_text: TEXT_1,
        keys: "2d/two<CR>",
    },
    OracleCase {
        name: "count before the search",
        initial_text: TEXT_1,
        keys: "d2/two<CR>",
    },
    OracleCase {
        name: "counts multiply",
        initial_text: TEXT_1,
        keys: "2d2/o<CR>",
    },
    OracleCase {
        name: "dot repeats an operator search",
        initial_text: TEXT_1,
        keys: "d/e<CR>.",
    },
    OracleCase {
        name: "dot searches for the typed pattern again",
        initial_text: TEXT_1,
        keys: "d/e<CR>/o<CR>.",
    },
    OracleCase {
        name: "dot after another operator search",
        initial_text: TEXT_1,
        keys: "d/two<CR>/five<CR>gg0.",
    },
    OracleCase {
        name: "dot repeats an end offset",
        initial_text: TEXT_1,
        keys: "d/two/e<CR>..",
    },
    OracleCase {
        name: "dot repeats a change to a search",
        initial_text: TEXT_1,
        keys: "c/o<CR>X<Esc>.",
    },
    OracleCase {
        name: "count before dot",
        initial_text: TEXT_1,
        keys: "d/o<CR>2.",
    },
    OracleCase {
        name: "empty pattern after an operator",
        initial_text: TEXT_1,
        keys: "/two<CR>0d//e<CR>",
    },
    OracleCase {
        name: "delete with n",
        initial_text: TEXT_1,
        keys: "/two<CR>0dn",
    },
    OracleCase {
        name: "delete with n from a match",
        initial_text: TEXT_1,
        keys: "/two<CR>dn",
    },
    OracleCase {
        name: "delete with N",
        initial_text: TEXT_1,
        keys: "G/two<CR>dN",
    },
    OracleCase {
        name: "dot repeats delete with n",
        initial_text: TEXT_1,
        keys: "/two<CR>0dn.",
    },
    OracleCase {
        name: "count with delete n",
        initial_text: TEXT_1,
        keys: "/two<CR>02dn",
    },
    OracleCase {
        name: "change with n and repeat",
        initial_text: TEXT_1,
        keys: "/two<CR>0cnX<Esc>n.",
    },
    OracleCase {
        name: "delete with n and an end offset",
        initial_text: TEXT_1,
        keys: "/two/e<CR>0dn",
    },
    OracleCase {
        name: "delete with n and a line offset",
        initial_text: TEXT_1,
        keys: "/two/+1<CR>ggdn",
    },
    OracleCase {
        name: "delete with n that comes back does nothing",
        initial_text: TEXT_1,
        keys: "/two<CR>/one<CR>0dn",
    },
    OracleCase {
        name: "delete with star",
        initial_text: TEXT_1,
        keys: "d*",
    },
    OracleCase {
        name: "delete with star on a repeated word",
        initial_text: TEXT_1,
        keys: "wd*",
    },
    OracleCase {
        name: "delete with hash",
        initial_text: TEXT_1,
        keys: "4Gwd#",
    },
    OracleCase {
        name: "delete with g star",
        initial_text: TEXT_1,
        keys: "lllldg*",
    },
    OracleCase {
        name: "change with star on one occurrence",
        initial_text: TEXT_1,
        keys: "c*X<Esc>",
    },
    OracleCase {
        name: "upper case with star on one occurrence",
        initial_text: TEXT_1,
        keys: "gU*",
    },
    OracleCase {
        name: "yank with g star",
        initial_text: TEXT_1,
        keys: "lllyg*P",
    },
    OracleCase {
        name: "small delete goes to register one",
        initial_text: TEXT_1,
        keys: "d/two<CR>\"1p",
    },
    OracleCase {
        name: "small delete goes to the minus register too",
        initial_text: TEXT_1,
        keys: "d/two<CR>\"-p",
    },
    OracleCase {
        name: "named register delete also fills one",
        initial_text: TEXT_1,
        keys: "\"ad/two<CR>G\"1p",
    },
    OracleCase {
        name: "yank to a search fills zero",
        initial_text: TEXT_1,
        keys: "y/two<CR>G\"0p",
    },
    OracleCase {
        name: "delete up to the line end",
        initial_text: TEXT_1,
        keys: "d/$<CR>",
    },
    OracleCase {
        name: "delete through the line end with e",
        initial_text: TEXT_1,
        keys: "d/$/e<CR>",
    },
    OracleCase {
        name: "delete at the line end does nothing",
        initial_text: TEXT_1,
        keys: "$d/$<CR>",
    },
    OracleCase {
        name: "delete to a newline",
        initial_text: TEXT_1,
        keys: "d/\\n<CR>",
    },
    OracleCase {
        name: "yank to a newline",
        initial_text: TEXT_1,
        keys: "y/\\n<CR>P",
    },
    OracleCase {
        name: "delete an empty match",
        initial_text: TEXT_1,
        keys: "d/x*<CR>",
    },
    OracleCase {
        name: "delete to the line number atom",
        initial_text: TEXT_1,
        keys: "d/\\%3l<CR>",
    },
    OracleCase {
        name: "delete to the end of file atom",
        initial_text: TEXT_1,
        keys: "d/\\%$<CR>",
    },
    OracleCase {
        name: "jump back after an operator search",
        initial_text: TEXT_1,
        keys: "3Gwy?two<CR>``x",
    },
    OracleCase {
        name: "visual search extends the selection",
        initial_text: TEXT_1,
        keys: "v/two<CR>d",
    },
    OracleCase {
        name: "visual line search",
        initial_text: TEXT_1,
        keys: "V/six<CR>d",
    },
    OracleCase {
        name: "visual line search with line offset",
        initial_text: TEXT_1,
        keys: "V/two/+1<CR>d",
    },
    OracleCase {
        name: "visual search with end offset",
        initial_text: TEXT_1,
        keys: "v/two/e<CR>d",
    },
    OracleCase {
        name: "visual n extends",
        initial_text: TEXT_1,
        keys: "v/two<CR>nd",
    },
    OracleCase {
        name: "visual count search",
        initial_text: TEXT_1,
        keys: "v2/two<CR>d",
    },
    OracleCase {
        name: "visual backward search",
        initial_text: TEXT_1,
        keys: "Gwv?two<CR>d",
    },
    OracleCase {
        name: "visual search cancelled stays visual",
        initial_text: TEXT_1,
        keys: "v/two<Esc>d",
    },
    OracleCase {
        name: "visual failed search stays visual",
        initial_text: TEXT_1,
        keys: "v/zzz<CR>d",
    },
    OracleCase {
        name: "block visual search",
        initial_text: TEXT_1,
        keys: "<C-v>/six<CR>d",
    },
    OracleCase {
        name: "search records a jump",
        initial_text: TEXT_1,
        keys: "/nine<CR><C-o>x",
    },
    OracleCase {
        name: "star records a jump",
        initial_text: TEXT_1,
        keys: "w*<C-o>x",
    },
    OracleCase {
        name: "star on punctuation takes the next keyword",
        initial_text: "a == bb\nbb a\n",
        keys: "lqa*xq@a",
    },
    OracleCase {
        name: "star on a blank takes the next keyword",
        initial_text: TEXT_2,
        keys: "3G^*x",
    },
    OracleCase {
        name: "star without a keyword takes the text",
        initial_text: "x\ny\n== != ==\n== !=\n",
        keys: "3G0*x",
    },
    OracleCase {
        name: "star after the last keyword takes the nonblank text",
        initial_text: TEXT_2,
        keys: "4G3l*x",
    },
    OracleCase {
        name: "star escapes special characters",
        initial_text: TEXT_2,
        keys: "2G4w*x",
    },
    OracleCase {
        name: "star on an operator character",
        initial_text: TEXT_2,
        keys: "2Gfy*x",
    },
    OracleCase {
        name: "hash escapes a question mark",
        initial_text: "?? ab ??\n",
        keys: "$#x",
    },
    OracleCase {
        name: "star inside a word backs up to its start",
        initial_text: TEXT_2,
        keys: "ll*x",
    },
    OracleCase {
        name: "hash from inside a word skips itself",
        initial_text: TEXT_2,
        keys: "fbl#x",
    },
    OracleCase {
        name: "star with a count",
        initial_text: TEXT_2,
        keys: "2*x",
    },
    OracleCase {
        name: "star with a count after",
        initial_text: TEXT_2,
        keys: "2g*x",
    },
    OracleCase {
        name: "hash with a count",
        initial_text: TEXT_2,
        keys: "2#x",
    },
    OracleCase {
        name: "star leaves smartcase aside",
        initial_text: TEXT_2,
        keys: ":set ignorecase smartcase<CR>5G*x",
    },
    OracleCase {
        name: "star on an empty line fails",
        initial_text: "ab\n\ncd\n",
        keys: "j*x",
    },
    OracleCase {
        name: "star on the last column of a line of symbols",
        initial_text: "a ==\n== b\n",
        keys: "$*x",
    },
    OracleCase {
        name: "visual star over two lines",
        initial_text: "one\ntwo one\ntwo\n",
        keys: "vj*x",
    },
    OracleCase {
        name: "visual star with lines",
        initial_text: "one\ntwo\nx\none\ntwo\n",
        keys: "Vj*x",
    },
    OracleCase {
        name: "visual star to the line end",
        initial_text: "ab\ncd\nab\n",
        keys: "v$*x",
    },
    OracleCase {
        name: "visual star across the line end",
        initial_text: "ab\ncd\nab\ncd\n",
        keys: "vj$*x",
    },
    OracleCase {
        name: "visual block star",
        initial_text: "ab\ncd\nx ab\ncd\n",
        keys: "<C-v>jl*x",
    },
    OracleCase {
        name: "visual star escapes a slash",
        initial_text: "/a/ x /a/\n",
        keys: "viw*x",
    },
    OracleCase {
        name: "visual hash skips the selection",
        initial_text: "foo bar foo bar\n",
        keys: "wwve#x",
    },
    OracleCase {
        name: "visual hash from the selection start",
        initial_text: "foo bar foo bar\n",
        keys: "wwveo#x",
    },
    OracleCase {
        name: "visual star with a count",
        initial_text: TEXT_2,
        keys: "ve2*x",
    },
    OracleCase {
        name: "visual star takes a backslash",
        initial_text: "a\\ b a\\ c\n",
        keys: "vf\\*x",
    },
    OracleCase {
        name: "visual star on an empty line fails",
        initial_text: "ab\n\ncd\n",
        keys: "jv*x",
    },
    OracleCase {
        name: "visual star keeps n going",
        initial_text: TEXT_2,
        keys: "ve*nx",
    },
    OracleCase {
        name: "gn selects the match under the cursor",
        initial_text: "one two one\n",
        keys: "/one<CR>0vgnd",
    },
    OracleCase {
        name: "dgn deletes the match under the cursor",
        initial_text: TEXT_3,
        keys: "/one<CR>0dgn",
    },
    OracleCase {
        name: "dgn from inside a match takes it",
        initial_text: TEXT_3,
        keys: "/one<CR>0lldgn",
    },
    OracleCase {
        name: "dgn after a match takes the next",
        initial_text: TEXT_3,
        keys: "/one<CR>0llldgn",
    },
    OracleCase {
        name: "dgn with a count",
        initial_text: TEXT_3,
        keys: "/one<CR>0d2gn",
    },
    OracleCase {
        name: "count before dgn",
        initial_text: TEXT_3,
        keys: "/one<CR>02dgn",
    },
    OracleCase {
        name: "visual gn extends to the match",
        initial_text: TEXT_3,
        keys: "/one<CR>0v2gnd",
    },
    OracleCase {
        name: "visual gN extends backward",
        initial_text: TEXT_3,
        keys: "/one<CR>0vgNd",
    },
    OracleCase {
        name: "visual gN from later in the line",
        initial_text: TEXT_3,
        keys: "/one<CR>0lllllllllvgNd",
    },
    OracleCase {
        name: "visual gN twice",
        initial_text: TEXT_3,
        keys: "/one<CR>0lllllllllvgNgNd",
    },
    OracleCase {
        name: "visual gN then gn",
        initial_text: TEXT_3,
        keys: "/one<CR>0lllllllllvgNgnd",
    },
    OracleCase {
        name: "linewise visual gn turns characterwise",
        initial_text: TEXT_3,
        keys: "/one<CR>0Vgnd",
    },
    OracleCase {
        name: "block visual gn turns characterwise",
        initial_text: TEXT_3,
        keys: "/one<CR>0<C-v>gnd",
    },
    OracleCase {
        name: "visual gn after a motion",
        initial_text: TEXT_3,
        keys: "/one<CR>0vlgnd",
    },
    OracleCase {
        name: "cgn repeats",
        initial_text: TEXT_3,
        keys: "/one<CR>0cgnX<Esc>..",
    },
    OracleCase {
        name: "cgn with a count on dot",
        initial_text: TEXT_3,
        keys: "/one<CR>0cgnX<Esc>2.",
    },
    OracleCase {
        name: "dgn leaves register one alone",
        initial_text: TEXT_3,
        keys: "/one<CR>0dgn\"1p",
    },
    OracleCase {
        name: "dgn into a named register",
        initial_text: TEXT_3,
        keys: "/one<CR>0\"adgn\"ap",
    },
    OracleCase {
        name: "gn on a missing pattern does nothing",
        initial_text: TEXT_3,
        keys: "/zzz<CR>0dgnx",
    },
    OracleCase {
        name: "gn on end of line joins the lines",
        initial_text: "ab\ncd\n",
        keys: "/$<CR>0dgn",
    },
    OracleCase {
        name: "gn on start of line",
        initial_text: "ab\ncd\n",
        keys: "/^<CR>0dgn",
    },
    OracleCase {
        name: "gn on a zero width star",
        initial_text: "one\n",
        keys: "/x*<CR>0dgn",
    },
    OracleCase {
        name: "cgn on newlines repeats",
        initial_text: "a\nb\nc\nd\n",
        keys: "/\\n<CR>0cgnX<Esc>..",
    },
    OracleCase {
        name: "gn across lines",
        initial_text: "one\ntwo\n",
        keys: "/e\\nt<CR>0dgn",
    },
    OracleCase {
        name: "gn ignores the offset",
        initial_text: TEXT_3,
        keys: "/two/e<CR>0dgn",
    },
    OracleCase {
        name: "gn ignores a line offset",
        initial_text: TEXT_3,
        keys: "/two/+1<CR>0dgn",
    },
    OracleCase {
        name: "gn inside a non overlapping run",
        initial_text: "aaaaaaa b\n",
        keys: "/aa<CR>0lldgn",
    },
    OracleCase {
        name: "gN takes a whole run",
        initial_text: "aaaaaaa b\n",
        keys: "/a\\+<CR>0llgNd",
    },
    OracleCase {
        name: "gn does not record a jump",
        initial_text: TEXT_1,
        keys: "/two<CR>$gn<Esc>``x",
    },
    OracleCase {
        name: "gUgn upper cases the match",
        initial_text: TEXT_1,
        keys: "/two<CR>0gUgn",
    },
    OracleCase {
        name: "ygn yanks the match",
        initial_text: TEXT_1,
        keys: "/two<CR>0ygnP",
    },
    OracleCase {
        name: "indent gn",
        initial_text: TEXT_1,
        keys: "/two<CR>0>gn",
    },
    OracleCase {
        name: "comment gn",
        initial_text: TEXT_1,
        keys: "/two<CR>0gcgn",
    },
    OracleCase {
        name: "dot repeats gUgn",
        initial_text: TEXT_1,
        keys: "/two<CR>0gUgn.",
    },
    OracleCase {
        name: "escape from a macro runs the search",
        initial_text: "one\nsee\nxyz\n",
        keys: "qa/se<Esc>xq@a",
    },
    OracleCase {
        name: "escape from a macro runs the command line",
        initial_text: "one\nsee\nxyz\n",
        keys: "qa:2<Esc>xq@a",
    },
    OracleCase {
        name: "ignorecase finds any case",
        initial_text: TEXT_2,
        keys: ":set ignorecase<CR>5G0/abc<CR>x",
    },
    OracleCase {
        name: "smartcase with an uppercase letter",
        initial_text: "abc\nabc Abc\n",
        keys: ":set ignorecase smartcase<CR>/Abc<CR>x",
    },
    OracleCase {
        name: "case atom beats the options",
        initial_text: "x ABC abc\n",
        keys: ":set ignorecase<CR>/abc\\C<CR>x",
    },
    OracleCase {
        name: "visual gn indent keeps the column",
        initial_text: TEXT_1,
        keys: "/two<CR>0vgn>jx",
    },
    OracleCase {
        name: "caret pattern finds the next line starting with s",
        initial_text: "as\nsit sat\nset\n",
        keys: "/^s<CR>x",
    },
    OracleCase {
        name: "e with a dollar anchor finds the line end",
        initial_text: "see the\nbee\n",
        keys: "/e$<CR>x",
    },
    OracleCase {
        name: "collection of two letters",
        initial_text: "abc yx\n",
        keys: "/[xy]<CR>x",
    },
    OracleCase {
        name: "alpha class finds a letter",
        initial_text: "12 3b4\n",
        keys: "/\\a<CR>x",
    },
    OracleCase {
        name: "branch finds either letter",
        initial_text: "a ship\n",
        keys: "/i\\|h<CR>x",
    },
    OracleCase {
        name: "e then end offset",
        initial_text: "see me\n",
        keys: "/e/e<CR>x",
    },
    OracleCase {
        name: "e then line offset",
        initial_text: "see\nabc\nde\n",
        keys: "/e/+1<CR>x",
    },
    OracleCase {
        name: "visual selection to the second match end",
        initial_text: "see the tree\n",
        keys: "v2/e<CR>d",
    },
    OracleCase {
        name: "delete to a word",
        initial_text: "one two three\n",
        keys: "d/two<CR>",
    },
    OracleCase {
        name: "delete with n after the first match",
        initial_text: "one two one two\n",
        keys: "/two<CR>0dn",
    },
    OracleCase {
        name: "macro with star on punctuation",
        initial_text: "a == bb\nbb\n",
        keys: "lqa*xq@a",
    },
    OracleCase {
        name: "visual gn from the line start",
        initial_text: "one two one\n",
        keys: "/one<CR>0vgnd",
    },
];
