use super::OracleCase;

const THREE_LINES: &str = "abcdef ghi\nsecond line here\nthird one\n";

const LETTERS: &str = "abcdefghijklmnop\nsecond line here\nthird one\n";

const EMPTY_FIRST_LINE: &str = "\nabc\ndef\n";

const PARAGRAPHS: &str = "One. Two.\n\nfoo {\n    bar\n}\n\nbaz\n";

/// What a failing command, the queue of keys a macro plays from, and the
/// keys of a playback do, verified against real Neovim.
pub(super) const PLAYBACK_CASES: &[OracleCase] = &[
    OracleCase {
        name: "dot with a failing till drops the rest of the change",
        initial_text: "abdc\nxyz\n",
        keys: "ctdx<Esc>j0.",
    },
    OracleCase {
        name: "dot with a missing text object leaves the line alone",
        initial_text: "(a)\nxyz\n",
        keys: "ci(x<Esc>j0.",
    },
    OracleCase {
        name: "a failed find stops the macro",
        initial_text: "a(b\n",
        keys: "qaf(xq@a",
    },
    OracleCase {
        name: "a counted macro stops on the last line",
        initial_text: LETTERS,
        keys: "qaxjq10@a",
    },
    OracleCase {
        name: "a counted macro stops where the find fails",
        initial_text: "a,b,c,d,e\n",
        keys: "qa0f,xjq9@a",
    },
    OracleCase {
        name: "a failure in one run drops the remaining runs",
        initial_text: LETTERS,
        keys: "qa0fbxjq9@a",
    },
    OracleCase {
        name: "a recursive macro runs until the last line",
        initial_text: "one\ntwo\nthree\nfour\n",
        keys: "qaqqaxj@aq@a",
    },
    OracleCase {
        name: "a recursive macro runs until the find fails",
        initial_text: "a,b,c,d,e,f\n",
        keys: "qaqqaf,x@aq0@a",
    },
    OracleCase {
        name: "mutually recursive macros stop at the last line",
        initial_text: "one\ntwo\nthree\nfour\nfive\n",
        keys: "qaqqbqqax@bqqbj@aq@a",
    },
    OracleCase {
        name: "h at the first column stops the macro",
        initial_text: THREE_LINES,
        keys: "qahxq@a",
    },
    OracleCase {
        name: "a counted h that moves part way goes on",
        initial_text: THREE_LINES,
        keys: "llqa5hxqll@a",
    },
    OracleCase {
        name: "l at the line end stops the macro",
        initial_text: THREE_LINES,
        keys: "$qalxq@a",
    },
    OracleCase {
        name: "a counted l that moves part way goes on",
        initial_text: THREE_LINES,
        keys: "qa50lxq0@a",
    },
    OracleCase {
        name: "the right arrow at the line end stops the macro",
        initial_text: THREE_LINES,
        keys: "$qa<Right>xq@a",
    },
    OracleCase {
        name: "k on the first line stops the macro",
        initial_text: THREE_LINES,
        keys: "qakxq@a",
    },
    OracleCase {
        name: "a counted k that moves part way goes on",
        initial_text: THREE_LINES,
        keys: "jqa9kxqj@a",
    },
    OracleCase {
        name: "j on the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqajxq@a",
    },
    OracleCase {
        name: "minus on the first line stops and stays put",
        initial_text: THREE_LINES,
        keys: "$qa-xq@a",
    },
    OracleCase {
        name: "plus on the last line stops and stays put",
        initial_text: THREE_LINES,
        keys: "G$qa+xq@a",
    },
    OracleCase {
        name: "underscore past the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqa2_xq@a",
    },
    OracleCase {
        name: "a counted dollar goes down as far as it can",
        initial_text: THREE_LINES,
        keys: "qa9$xqgg@a",
    },
    OracleCase {
        name: "a counted dollar from the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqa3$xq@a",
    },
    OracleCase {
        name: "a counted g underscore from the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqa3g_xq@a",
    },
    OracleCase {
        name: "a counted d dollar goes down as far as it can",
        initial_text: THREE_LINES,
        keys: "qa9d$iz<Esc>q@a",
    },
    OracleCase {
        name: "display line j at the bottom stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqagjxq@a",
    },
    OracleCase {
        name: "display line k at the top stops the macro",
        initial_text: THREE_LINES,
        keys: "qagkxq@a",
    },
    OracleCase {
        name: "w at the end of the text stops the macro",
        initial_text: THREE_LINES,
        keys: "G$qawxq@a",
    },
    OracleCase {
        name: "e running out of text part way stops the macro",
        initial_text: THREE_LINES,
        keys: "qa99exqgg@a",
    },
    OracleCase {
        name: "a counted w that ends at the last character goes on",
        initial_text: THREE_LINES,
        keys: "qa6wxqgg@a",
    },
    OracleCase {
        name: "b at the start of the text stops the macro",
        initial_text: THREE_LINES,
        keys: "qabxq@a",
    },
    OracleCase {
        name: "ge at the start of the text stops the macro",
        initial_text: THREE_LINES,
        keys: "qagexq@a",
    },
    OracleCase {
        name: "a missing f target stops the macro",
        initial_text: THREE_LINES,
        keys: "qafzxq@a",
    },
    OracleCase {
        name: "a count with too few f targets stops the macro",
        initial_text: THREE_LINES,
        keys: "qa2fdxq0@a",
    },
    OracleCase {
        name: "semicolon with nothing further stops the macro",
        initial_text: THREE_LINES,
        keys: "qafd;xq0@a",
    },
    OracleCase {
        name: "comma with nothing before stops the macro",
        initial_text: THREE_LINES,
        keys: "qafd,xq0@a",
    },
    OracleCase {
        name: "a repeated till beside its target stops the macro",
        initial_text: "ab,cd\n",
        keys: "qat,;xq0@a",
    },
    OracleCase {
        name: "percent without a bracket stops the macro",
        initial_text: THREE_LINES,
        keys: "qa%xq@a",
    },
    OracleCase {
        name: "a percentage over 100 stops the macro",
        initial_text: THREE_LINES,
        keys: "qa101%xq@a",
    },
    OracleCase {
        name: "a paragraph count past the end stops the macro",
        initial_text: PARAGRAPHS,
        keys: "qa9}xq@a",
    },
    OracleCase {
        name: "a paragraph motion at the end goes on",
        initial_text: THREE_LINES,
        keys: "G$qa}xq@a",
    },
    OracleCase {
        name: "a sentence count past the start stops the macro",
        initial_text: PARAGRAPHS,
        keys: "qa9(xq@a",
    },
    OracleCase {
        name: "an unmatched open paren motion stops the macro",
        initial_text: THREE_LINES,
        keys: "qa[(xq@a",
    },
    OracleCase {
        name: "an unmatched close brace motion stops the macro",
        initial_text: THREE_LINES,
        keys: "qa]}xq@a",
    },
    OracleCase {
        name: "a search that finds nothing stops the macro",
        initial_text: LETTERS,
        keys: "qa/zz<CR>xq@a",
    },
    OracleCase {
        name: "a backward search that finds nothing stops the macro",
        initial_text: LETTERS,
        keys: "qa?zz<CR>xq@a",
    },
    OracleCase {
        name: "n for a missing pattern stops the macro",
        initial_text: LETTERS,
        keys: "/zz<CR>qanxq@a",
    },
    OracleCase {
        name: "N without a pattern stops the macro",
        initial_text: THREE_LINES,
        keys: "qaNxq@a",
    },
    OracleCase {
        name: "a search prompt closed with no pattern stops the macro",
        initial_text: THREE_LINES,
        keys: "qa/<CR>xq@a",
    },
    OracleCase {
        name: "a mark that is not set stops the macro",
        initial_text: THREE_LINES,
        keys: "qa'zxq@a",
    },
    OracleCase {
        name: "an exact mark that is not set stops the macro",
        initial_text: THREE_LINES,
        keys: "qa`zxq@a",
    },
    OracleCase {
        name: "an invalid mark name stops the macro",
        initial_text: THREE_LINES,
        keys: "qam!xq@a",
    },
    OracleCase {
        name: "the oldest jump stops the macro",
        initial_text: THREE_LINES,
        keys: "qa<C-o>xq@a",
    },
    OracleCase {
        name: "the newest jump stops the macro",
        initial_text: THREE_LINES,
        keys: "qa<C-i>xq@a",
    },
    OracleCase {
        name: "the oldest change position stops the macro",
        initial_text: THREE_LINES,
        keys: "qag;xq@a",
    },
    OracleCase {
        name: "the newest change position stops the macro",
        initial_text: THREE_LINES,
        keys: "xqag;g,xq@a",
    },
    OracleCase {
        name: "g comma right after a change goes to it",
        initial_text: THREE_LINES,
        keys: "xjqag,xq@a",
    },
    OracleCase {
        name: "g comma after a change in a macro goes to it",
        initial_text: THREE_LINES,
        keys: "qax0g,jq@a",
    },
    OracleCase {
        name: "no last change mark stops the macro",
        initial_text: THREE_LINES,
        keys: "qa'.xq@a",
    },
    OracleCase {
        name: "gv without a selection stops the macro",
        initial_text: THREE_LINES,
        keys: "qagvxq@a",
    },
    OracleCase {
        name: "no alternate buffer stops the macro",
        initial_text: THREE_LINES,
        keys: "qa<C-^>xq@a",
    },
    OracleCase {
        name: "gn without a match stops the macro",
        initial_text: THREE_LINES,
        keys: "qagnxq@a",
    },
    OracleCase {
        name: "gi with no earlier insert does not stop the macro",
        initial_text: THREE_LINES,
        keys: "qagi<Esc>xq@a",
    },
    OracleCase {
        name: "a delete whose find fails stops the macro",
        initial_text: THREE_LINES,
        keys: "qadfzxq@a",
    },
    OracleCase {
        name: "a change whose find fails types nothing",
        initial_text: THREE_LINES,
        keys: "qacfzxq@a",
    },
    OracleCase {
        name: "a yank whose text object fails stops the macro",
        initial_text: THREE_LINES,
        keys: "qayi(xq@a",
    },
    OracleCase {
        name: "a missing paren object stops the macro",
        initial_text: THREE_LINES,
        keys: "qadibxq@a",
    },
    OracleCase {
        name: "a missing quote object stops the macro",
        initial_text: THREE_LINES,
        keys: "qaci\"Z<Esc>q@a",
    },
    OracleCase {
        name: "a missing tag object stops the macro",
        initial_text: THREE_LINES,
        keys: "qaditxq@a",
    },
    OracleCase {
        name: "a missing paren on an empty line stops the macro",
        initial_text: EMPTY_FIRST_LINE,
        keys: "qadi(jq@a",
    },
    OracleCase {
        name: "an inner word on an empty line goes on",
        initial_text: EMPTY_FIRST_LINE,
        keys: "qadiwA!<Esc>q@a",
    },
    OracleCase {
        name: "dj on the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqadjxq@a",
    },
    OracleCase {
        name: "dk on the first line stops the macro",
        initial_text: THREE_LINES,
        keys: "qadkxq@a",
    },
    OracleCase {
        name: "a counted dj that runs out part way goes on",
        initial_text: THREE_LINES,
        keys: "qad9jiz<Esc>q@a",
    },
    OracleCase {
        name: "dh at the first column does not stop the macro",
        initial_text: THREE_LINES,
        keys: "qadhxq@a",
    },
    OracleCase {
        name: "cb at the start of the text stops the macro",
        initial_text: THREE_LINES,
        keys: "qacbxq@a",
    },
    OracleCase {
        name: "percent delete without a bracket stops the macro",
        initial_text: THREE_LINES,
        keys: "qad%xq@a",
    },
    OracleCase {
        name: "dw at the end of the text does not stop the macro",
        initial_text: THREE_LINES,
        keys: "G$qadwA!<Esc>q@a",
    },
    OracleCase {
        name: "de at the end of the text does not stop the macro",
        initial_text: THREE_LINES,
        keys: "G$qadeA!<Esc>q@a",
    },
    OracleCase {
        name: "two yy on the last line stop the macro",
        initial_text: THREE_LINES,
        keys: "Gqa2yyxq@a",
    },
    OracleCase {
        name: "another operator after d stops the macro",
        initial_text: THREE_LINES,
        keys: "qad>jq@a",
    },
    OracleCase {
        name: "x after d stops the macro and deletes nothing",
        initial_text: THREE_LINES,
        keys: "qadxjq@a",
    },
    OracleCase {
        name: "z after an operator takes the next key then stops",
        initial_text: THREE_LINES,
        keys: "qadzzjq@a",
    },
    OracleCase {
        name: "gd after an operator stops the macro",
        initial_text: THREE_LINES,
        keys: "qadgdjq@a",
    },
    OracleCase {
        name: "Esc after an operator does not stop the macro",
        initial_text: THREE_LINES,
        keys: "qad<Esc>xq@a",
    },
    OracleCase {
        name: "Esc after a count does not stop the macro",
        initial_text: THREE_LINES,
        keys: "qa3<Esc>xq@a",
    },
    OracleCase {
        name: "Esc after f does not stop the macro",
        initial_text: THREE_LINES,
        keys: "qaf<Esc>xq@a",
    },
    OracleCase {
        name: "Esc after g does not stop the macro",
        initial_text: THREE_LINES,
        keys: "qag<Esc>xq@a",
    },
    OracleCase {
        name: "two dd on the last line stop the macro",
        initial_text: THREE_LINES,
        keys: "Gqa2ddxq@a",
    },
    OracleCase {
        name: "a counted indent on the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqa2>>xq@a",
    },
    OracleCase {
        name: "a counted uppercase line on the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqa2gUUxq@a",
    },
    OracleCase {
        name: "a counted change line on the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqa2ccxq@a",
    },
    OracleCase {
        name: "a counted D on the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqa2Dxq@a",
    },
    OracleCase {
        name: "J on the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "GqaJxq@a",
    },
    OracleCase {
        name: "2J on the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqa2Jxq@a",
    },
    OracleCase {
        name: "a count that J cannot fill joins and goes on",
        initial_text: THREE_LINES,
        keys: "jqa9Jq@a",
    },
    OracleCase {
        name: "r past the line end stops the macro",
        initial_text: THREE_LINES,
        keys: "$qa5rzxq0@a",
    },
    OracleCase {
        name: "tilde on an empty line stops the macro",
        initial_text: EMPTY_FIRST_LINE,
        keys: "qa~jq@a",
    },
    OracleCase {
        name: "x on an empty line does not stop the macro",
        initial_text: EMPTY_FIRST_LINE,
        keys: "qaxjq@a",
    },
    OracleCase {
        name: "p from an empty register stops the macro",
        initial_text: THREE_LINES,
        keys: "qa\"zpxq@a",
    },
    OracleCase {
        name: "P from an empty register stops the macro",
        initial_text: THREE_LINES,
        keys: "qa\"zPxq@a",
    },
    OracleCase {
        name: "ctrl-a with no number stops the macro",
        initial_text: THREE_LINES,
        keys: "qa<C-a>xq@a",
    },
    OracleCase {
        name: "undo with nothing to undo stops the macro",
        initial_text: THREE_LINES,
        keys: "qauxq@a",
    },
    OracleCase {
        name: "redo with nothing to redo stops the macro",
        initial_text: THREE_LINES,
        keys: "qa<C-r>xq@a",
    },
    OracleCase {
        name: "dot with no change stops the macro",
        initial_text: THREE_LINES,
        keys: "qa.xq@a",
    },
    OracleCase {
        name: "an ampersand with no substitute stops the macro",
        initial_text: THREE_LINES,
        keys: "qa&xq@a",
    },
    OracleCase {
        name: "an empty register stops the macro",
        initial_text: THREE_LINES,
        keys: "qa@zxq@a",
    },
    OracleCase {
        name: "an invalid macro register stops the macro",
        initial_text: THREE_LINES,
        keys: "qa@!xq@a",
    },
    OracleCase {
        name: "at colon with no command stops the macro",
        initial_text: THREE_LINES,
        keys: "qa@:xq@a",
    },
    OracleCase {
        name: "an invalid register name stops the macro",
        initial_text: THREE_LINES,
        keys: "qa\"!xq@a",
    },
    OracleCase {
        name: "an unknown g command stops the macro",
        initial_text: THREE_LINES,
        keys: "qagzxq@a",
    },
    OracleCase {
        name: "an unknown z command stops the macro",
        initial_text: THREE_LINES,
        keys: "qazQxq@a",
    },
    OracleCase {
        name: "an unknown bracket command stops the macro",
        initial_text: THREE_LINES,
        keys: "qa]&xq@a",
    },
    OracleCase {
        name: "half a page down on the last line stops the macro",
        initial_text: THREE_LINES,
        keys: "Gqa<C-d>xq@a",
    },
    OracleCase {
        name: "half a page up on the first line stops the macro",
        initial_text: THREE_LINES,
        keys: "qa<C-u>xq@a",
    },
    OracleCase {
        name: "a page up at the top of the text stops the macro",
        initial_text: THREE_LINES,
        keys: "jqa<C-b>xq@a",
    },
    OracleCase {
        name: "a page down in a one line text stops the macro",
        initial_text: "only line\n",
        keys: "qa<C-f>xq@a",
    },
    OracleCase {
        name: "a substitute that finds nothing stops the macro",
        initial_text: THREE_LINES,
        keys: "qa:s/zzz/y/<CR>xq@a",
    },
    OracleCase {
        name: "a substitute with the e flag goes on",
        initial_text: THREE_LINES,
        keys: "qa:s/zzz/y/e<CR>xq@a",
    },
    OracleCase {
        name: "an unknown command stops the macro",
        initial_text: THREE_LINES,
        keys: "qa:qqqq<CR>xq@a",
    },
    OracleCase {
        name: "a failed find keeps Visual mode and drops the rest",
        initial_text: LETTERS,
        keys: "qavfZdqx<Esc>@ald",
    },
    OracleCase {
        name: "l past the line break stops a Visual macro",
        initial_text: THREE_LINES,
        keys: "$qavlldq@a",
    },
    OracleCase {
        name: "k on the first line stops a Visual macro",
        initial_text: THREE_LINES,
        keys: "qavkdqu@a",
    },
    OracleCase {
        name: "a missing text object stops a Visual macro",
        initial_text: THREE_LINES,
        keys: "qavi(dq@a",
    },
    OracleCase {
        name: "a search that fails stops a Visual macro",
        initial_text: THREE_LINES,
        keys: "qavnd<Esc>q@a",
    },
    OracleCase {
        name: "O in characterwise Visual mode swaps the ends",
        initial_text: THREE_LINES,
        keys: "llqavllOhdq0@a",
    },
    OracleCase {
        name: "an empty register in Insert mode does not stop the macro",
        initial_text: THREE_LINES,
        keys: "qai<C-r>zZ<Esc>q@a",
    },
    OracleCase {
        name: "arrows at the edges in Insert mode do not stop the macro",
        initial_text: THREE_LINES,
        keys: "qai<Up><Left>Z<Esc>q@a",
    },
    OracleCase {
        name: "backspace at the start in Insert mode does not stop the macro",
        initial_text: THREE_LINES,
        keys: "qai<BS>Z<Esc>q@a",
    },
    OracleCase {
        name: "a failing Ctrl-O command still returns to Insert mode",
        initial_text: THREE_LINES,
        keys: "qai<C-o>hZ<Esc>q0@aQ<Esc>",
    },
    OracleCase {
        name: "PageUp at the top stops the macro in Insert mode",
        initial_text: THREE_LINES,
        keys: "qai<PageUp>Z<Esc>q@aQ<Esc>",
    },
    OracleCase {
        name: "keys after a nested macro run after its keys",
        initial_text: "x\n",
        keys: "qbAb<Esc>qqa@bAa<Esc>q0@a",
    },
    OracleCase {
        name: "a failure in a nested macro stops the caller",
        initial_text: LETTERS,
        keys: "qblhhhhq0qa@bAa<Esc>q0@a",
    },
    OracleCase {
        name: "a counted nested macro finishes before its caller goes on",
        initial_text: "x\n",
        keys: "qbAb<Esc>qqa3@bAa<Esc>q2@a",
    },
    OracleCase {
        name: "at at repeats the macro last played",
        initial_text: LETTERS,
        keys: "qaxq@a3@@",
    },
    OracleCase {
        name: "Q in a macro plays the macro last recorded",
        initial_text: "x\n",
        keys: "qbAb<Esc>qqaQAa<Esc>qqcAc<Esc>q0@a",
    },
    OracleCase {
        name: "a failure inside dot drops the rest of the macro",
        initial_text: LETTERS,
        keys: "ctzQ<Esc>qa.xq@a",
    },
    OracleCase {
        name: "at colon repeats the substitute inside a macro",
        initial_text: "a\na\na\na\n",
        keys: ":s/a/b/<CR>qaj@:q@a",
    },
    OracleCase {
        name: "a failure ends that line only",
        initial_text: LETTERS,
        keys: "qa0fdxA!<Esc>q2GVj@a",
    },
    OracleCase {
        name: "an unfinished command is dropped for each line",
        initial_text: THREE_LINES,
        keys: "qaA!<Esc>0dq<Esc>ggVj@a",
    },
    OracleCase {
        name: "ctrl-o runs the whole macro before Insert mode",
        initial_text: THREE_LINES,
        keys: "qallxq0i<C-o>@aZ<Esc>",
    },
    OracleCase {
        name: "ctrl-o counted macro runs every time before Insert mode",
        initial_text: THREE_LINES,
        keys: "qaxq0i<C-o>3@aZ<Esc>",
    },
    OracleCase {
        name: "a failed macro after ctrl-o stays in Normal mode",
        initial_text: THREE_LINES,
        keys: "qahxq0i<C-o>@aiZ<Esc>",
    },
    OracleCase {
        name: "ctrl-o at an empty register goes back to Insert mode",
        initial_text: THREE_LINES,
        keys: "i<C-o>@zZ<Esc>",
    },
    OracleCase {
        name: "one undo takes back a macro and what is typed after it",
        initial_text: THREE_LINES,
        keys: "qaxq0i<C-o>@aZ<Esc>u",
    },
    OracleCase {
        name: "playing a macro while recording records only the at command",
        initial_text: LETTERS,
        keys: "qaxqqb@aq0@b",
    },
    OracleCase {
        name: "the recorded at command reads the register when played",
        initial_text: LETTERS,
        keys: "qaxqqb@aqqaA!<Esc>q@b",
    },
    OracleCase {
        name: "dot while recording records only the dot",
        initial_text: LETTERS,
        keys: "xqb.qx@b",
    },
    OracleCase {
        name: "a recorded dot repeats the latest change",
        initial_text: LETTERS,
        keys: "xqb.qiZ<Esc>@b",
    },
    OracleCase {
        name: "a counted macro while recording is recorded once",
        initial_text: LETTERS,
        keys: "qaxqqb3@aqqaA!<Esc>q@b",
    },
    OracleCase {
        name: "dot after a macro made of dot keeps the count",
        initial_text: LETTERS,
        keys: "d2lqq3.q@q.",
    },
    OracleCase {
        name: "a failure while recording drops only the played keys",
        initial_text: LETTERS,
        keys: "qbhxqqa@bxq@a",
    },
    OracleCase {
        name: "a recording started inside normal goes on after the command",
        initial_text: "abcdef\ncd\nef\n",
        keys: ":normal qax<CR>lq\"ap",
    },
    OracleCase {
        name: "normal stops the recording it started",
        initial_text: "abcdef\ncd\nef\n",
        keys: ":normal qaxq<CR>j\"ap",
    },
    OracleCase {
        name: "normal ends a recording with the typed keys in the register",
        initial_text: "abcdef\ncd\nef\n",
        keys: "qa:normal q<CR>\"ap",
    },
    OracleCase {
        name: "normal stops a recording and then runs the rest of its keys",
        initial_text: "abcdef\ncd\nef\n",
        keys: "qa:normal qx<CR>\"ap",
    },
    OracleCase {
        name: "normal over a range starts and stops a recording line by line",
        initial_text: "abcdef\ncd\nef\n",
        keys: ":%normal qax<CR>q\"ap",
    },
    OracleCase {
        name: "normal in a global command appends to a register",
        initial_text: "ab\ncd\nef\n",
        keys: "qaxq:g/c/normal qAx<CR>lq\"ap",
    },
    OracleCase {
        name: "a register run by normal cannot start a recording",
        initial_text: "abcdef\ncd\nef\n",
        keys: "jj:normal @z<CR>\"ap",
    },
    OracleCase {
        name: "a played register keeps normal from starting a recording",
        initial_text: ":normal qax\nabcdef\n",
        keys: "\"zyyj@zlq\"ap<Esc>",
    },
    OracleCase {
        name: "a register run inside normal cannot start a recording",
        initial_text: ":normal @z\nabcdef\n",
        keys: "\"yyy\"zyyj@z\"ap",
    },
];
