use super::OracleCase;

const WORDS: &str = concat!(
    "alpha beta gamma delta\n",
    "  second line here\n",
    "third (x y) line\n",
    "\n",
    "foo (bar baz) qux\n",
    "One a. Two b. Three c.\n",
    "last line\n",
);

const SECTIONS: &str = "a\n{\n  b\n}\nc\n{\n  (d [e] f)\n}\ng\n";

const LETTERS: &str = "abcdefghij\nklmnopqrst\nuvwxyzabcd\nefgh\n\nijklmn\n";

const SHORT: &str = "alpha beta\nsecond line\nthird\n";

/// Two-key commands and motions typed in Visual mode, verified against real
/// Neovim. Each case ends with an operator or a cursor move, so the snapshot
/// shows what the selection was.
pub(super) const VISUAL_PREFIX_CASES: &[OracleCase] = &[
    OracleCase {
        name: "visual counted ge walks back over words",
        initial_text: WORDS,
        keys: "wwv2ged",
    },
    OracleCase {
        name: "visual counted gE walks back over WORDS",
        initial_text: WORDS,
        keys: "jjwwv2gEd",
    },
    OracleCase {
        name: "visual g underscore stops at the last non-blank",
        initial_text: WORDS,
        keys: "vg_d",
    },
    OracleCase {
        name: "visual counted g underscore goes down lines",
        initial_text: WORDS,
        keys: "Vjv2g_d",
    },
    OracleCase {
        name: "visual block g underscore",
        initial_text: WORDS,
        keys: "w<C-v>jg_d",
    },
    OracleCase {
        name: "visual g zero goes to the start of the screen line",
        initial_text: WORDS,
        keys: "jwwvg0d",
    },
    OracleCase {
        name: "visual g caret goes to the first non-blank",
        initial_text: WORDS,
        keys: "jwwvg^d",
    },
    OracleCase {
        name: "visual g dollar takes the line break",
        initial_text: SHORT,
        keys: "wvg$d",
    },
    OracleCase {
        name: "visual counted g dollar goes down lines",
        initial_text: SHORT,
        keys: "v2g$d",
    },
    OracleCase {
        name: "visual g dollar keeps its column for j",
        initial_text: SHORT,
        keys: "vg$jd",
    },
    OracleCase {
        name: "visual gm past a short line takes the line break",
        initial_text: SHORT,
        keys: "wvgmd",
    },
    OracleCase {
        name: "visual counted gM is a percentage of the line",
        initial_text: SHORT,
        keys: "v3gMd",
    },
    OracleCase {
        name: "visual gM goes to the middle of the line",
        initial_text: WORDS,
        keys: "vgMd",
    },
    OracleCase {
        name: "visual go goes to the first byte",
        initial_text: WORDS,
        keys: "jwvgod",
    },
    OracleCase {
        name: "visual counted go goes to that byte",
        initial_text: WORDS,
        keys: "v15god",
    },
    OracleCase {
        name: "visual counted gg",
        initial_text: WORDS,
        keys: "jjwv2ggd",
    },
    OracleCase {
        name: "visual gj keeps the column across a short line",
        initial_text: SHORT,
        keys: "wwwwwwwwv2gjd",
    },
    OracleCase {
        name: "visual gk moves up a screen line",
        initial_text: SHORT,
        keys: "jjllvgkd",
    },
    OracleCase {
        name: "linewise visual gj extends the lines",
        initial_text: WORDS,
        keys: "Vgjd",
    },
    OracleCase {
        name: "block visual gj extends the block",
        initial_text: WORDS,
        keys: "w<C-v>2gjd",
    },
    OracleCase {
        name: "visual gv swaps with the previous selection",
        initial_text: WORDS,
        keys: "vl<Esc>jwv2lgvd",
    },
    OracleCase {
        name: "visual gv twice swaps back",
        initial_text: WORDS,
        keys: "vl<Esc>jwv2lgvgvd",
    },
    OracleCase {
        name: "visual gv restores the previous kind",
        initial_text: WORDS,
        keys: "Vj<Esc>jjj<C-v>lgvd",
    },
    OracleCase {
        name: "visual gv without a previous selection does nothing",
        initial_text: WORDS,
        keys: "lllvlgvd",
    },
    OracleCase {
        name: "visual swallows the key after an unused g command",
        initial_text: WORDS,
        keys: "vgsd",
    },
    OracleCase {
        name: "visual swallows gz",
        initial_text: WORDS,
        keys: "vgzd",
    },
    OracleCase {
        name: "visual g with Escape keeps the selection",
        initial_text: WORDS,
        keys: "vg<Esc>d",
    },
    OracleCase {
        name: "visual ZZ does nothing",
        initial_text: WORDS,
        keys: "vZZd",
    },
    OracleCase {
        name: "visual ZQ does nothing",
        initial_text: WORDS,
        keys: "vZQd",
    },
    OracleCase {
        name: "visual unknown z command does nothing",
        initial_text: WORDS,
        keys: "vzqd",
    },
    OracleCase {
        name: "visual z with Escape keeps the selection",
        initial_text: WORDS,
        keys: "vz<Esc>d",
    },
    OracleCase {
        name: "visual unused bracket command does nothing",
        initial_text: WORDS,
        keys: "v]xd",
    },
    OracleCase {
        name: "visual open bracket b does nothing",
        initial_text: WORDS,
        keys: "v[bd",
    },
    OracleCase {
        name: "visual bracket space does nothing",
        initial_text: WORDS,
        keys: "v]<Space>d",
    },
    OracleCase {
        name: "visual zz keeps the selection",
        initial_text: WORDS,
        keys: "jvlzzd",
    },
    OracleCase {
        name: "visual zb keeps the selection",
        initial_text: WORDS,
        keys: "jvlzbd",
    },
    OracleCase {
        name: "visual counted zt moves the selection end to that line",
        initial_text: WORDS,
        keys: "jjv5ztd",
    },
    OracleCase {
        name: "visual counted z dot goes to the first non-blank",
        initial_text: WORDS,
        keys: "wv3z.d",
    },
    OracleCase {
        name: "visual counted z minus goes to the first non-blank",
        initial_text: WORDS,
        keys: "wv3z-d",
    },
    OracleCase {
        name: "visual counted z Enter goes to the first non-blank",
        initial_text: WORDS,
        keys: "wv3z<CR>d",
    },
    OracleCase {
        name: "linewise visual counted zz extends the lines",
        initial_text: WORDS,
        keys: "V4zzd",
    },
    OracleCase {
        name: "visual m sets a mark and keeps the selection",
        initial_text: WORDS,
        keys: "wvllmbld`bx",
    },
    OracleCase {
        name: "visual jumps to a mark line",
        initial_text: WORDS,
        keys: "jjwwmakkv'ad",
    },
    OracleCase {
        name: "visual jumps to an exact mark",
        initial_text: WORDS,
        keys: "jjwwmakkv`ad",
    },
    OracleCase {
        name: "linewise visual jumps to a mark",
        initial_text: WORDS,
        keys: "jjmakkV'ad",
    },
    OracleCase {
        name: "block visual jumps to an exact mark",
        initial_text: WORDS,
        keys: "jjwwmakk<C-v>`ad",
    },
    OracleCase {
        name: "visual jumps to the previous context mark",
        initial_text: WORDS,
        keys: "vjjj<Esc>kkkv''d",
    },
    OracleCase {
        name: "visual jumps to the last change",
        initial_text: WORDS,
        keys: "jjixx<Esc>kkv`.d",
    },
    OracleCase {
        name: "visual jumps to the last insert",
        initial_text: WORDS,
        keys: "jjixx<Esc>kkv`^d",
    },
    OracleCase {
        name: "visual jumps to the start of the last change",
        initial_text: WORDS,
        keys: "jjyiwkkv`[d",
    },
    OracleCase {
        name: "visual jumps to the end of the last change",
        initial_text: WORDS,
        keys: "jjyiwkkv`]d",
    },
    OracleCase {
        name: "visual jumps to the start of the last selection",
        initial_text: WORDS,
        keys: "jjwv3l<Esc>kv`<lt>d",
    },
    OracleCase {
        name: "visual jumps to the end of the last selection",
        initial_text: WORDS,
        keys: "jjwv3l<Esc>kv`>d",
    },
    OracleCase {
        name: "visual unset mark keeps the selection",
        initial_text: WORDS,
        keys: "v'zd",
    },
    OracleCase {
        name: "visual previous section start",
        initial_text: SECTIONS,
        keys: "jjjjjjv[[d",
    },
    OracleCase {
        name: "visual next section start",
        initial_text: SECTIONS,
        keys: "v]]d",
    },
    OracleCase {
        name: "visual next section end",
        initial_text: SECTIONS,
        keys: "v][d",
    },
    OracleCase {
        name: "visual previous section end",
        initial_text: SECTIONS,
        keys: "jjjjjjv[]d",
    },
    OracleCase {
        name: "visual previous unmatched brace",
        initial_text: SECTIONS,
        keys: "jjv[{d",
    },
    OracleCase {
        name: "visual next unmatched brace",
        initial_text: SECTIONS,
        keys: "jjv]}d",
    },
    OracleCase {
        name: "visual previous unmatched paren",
        initial_text: SECTIONS,
        keys: "jjjjjjwwv[(d",
    },
    OracleCase {
        name: "visual next unmatched paren",
        initial_text: SECTIONS,
        keys: "jjjjjjwwv])d",
    },
    OracleCase {
        name: "linewise visual next section",
        initial_text: SECTIONS,
        keys: "Vj]]d",
    },
    OracleCase {
        name: "visual n extends to the next match",
        initial_text: WORDS,
        keys: "/line<CR>kvnd",
    },
    OracleCase {
        name: "visual counted n",
        initial_text: WORDS,
        keys: "/a<CR>v3nd",
    },
    OracleCase {
        name: "visual N extends backward",
        initial_text: WORDS,
        keys: "/a<CR>jvNd",
    },
    OracleCase {
        name: "linewise visual n",
        initial_text: WORDS,
        keys: "/line<CR>kVnd",
    },
    OracleCase {
        name: "visual sentence backward",
        initial_text: WORDS,
        keys: "5j$v(d",
    },
    OracleCase {
        name: "visual sentence forward",
        initial_text: WORDS,
        keys: "jjjjjv)d",
    },
    OracleCase {
        name: "visual H keeps the column",
        initial_text: WORDS,
        keys: "jjjjwwvHd",
    },
    OracleCase {
        name: "visual M keeps the column",
        initial_text: WORDS,
        keys: "wwvMd",
    },
    OracleCase {
        name: "visual L keeps the column",
        initial_text: WORDS,
        keys: "wwvLd",
    },
    OracleCase {
        name: "visual counted L counts up from the last line",
        initial_text: WORDS,
        keys: "wwv2Ld",
    },
    OracleCase {
        name: "visual counted H counts down from the first line",
        initial_text: WORDS,
        keys: "jjjjwwv2Hd",
    },
    OracleCase {
        name: "visual bar goes to the column",
        initial_text: WORDS,
        keys: "v6|d",
    },
    OracleCase {
        name: "visual bar past the line takes the line break",
        initial_text: SHORT,
        keys: "wv99|d",
    },
    OracleCase {
        name: "visual Enter goes to the next first non-blank",
        initial_text: WORDS,
        keys: "v<CR>d",
    },
    OracleCase {
        name: "visual counted plus",
        initial_text: WORDS,
        keys: "v2+d",
    },
    OracleCase {
        name: "visual minus goes to the previous first non-blank",
        initial_text: WORDS,
        keys: "jjwwv-d",
    },
    OracleCase {
        name: "visual minus on the first line does not move",
        initial_text: WORDS,
        keys: "wv-d",
    },
    OracleCase {
        name: "visual Space moves over characters",
        initial_text: WORDS,
        keys: "v3<Space>d",
    },
    OracleCase {
        name: "visual Space takes the line break",
        initial_text: WORDS,
        keys: "$v<Space>d",
    },
    OracleCase {
        name: "visual Space wraps to the next line",
        initial_text: WORDS,
        keys: "$v<Space><Space>d",
    },
    OracleCase {
        name: "visual counted Space wraps over lines",
        initial_text: WORDS,
        keys: "v24<Space>d",
    },
    OracleCase {
        name: "visual Backspace moves back",
        initial_text: WORDS,
        keys: "wv<BS>d",
    },
    OracleCase {
        name: "visual Backspace wraps to the line break above",
        initial_text: WORDS,
        keys: "jv3<BS>d",
    },
    OracleCase {
        name: "linewise visual Space wraps to the next line",
        initial_text: WORDS,
        keys: "$hV3<Space>d",
    },
    OracleCase {
        name: "visual Del deletes the selection",
        initial_text: WORDS,
        keys: "vll<Del>",
    },
    OracleCase {
        name: "visual Del takes a digit off the count",
        initial_text: WORDS,
        keys: "v21<Del>ld",
    },
    OracleCase {
        name: "visual search extends to the match",
        initial_text: WORDS,
        keys: "v/line<CR>d",
    },
    OracleCase {
        name: "visual backward search extends to the match",
        initial_text: WORDS,
        keys: "jjwv?beta<CR>d",
    },
    OracleCase {
        name: "visual search can swap ends afterwards",
        initial_text: WORDS,
        keys: "v/line<CR>ohd",
    },
    OracleCase {
        name: "linewise visual search stays linewise",
        initial_text: WORDS,
        keys: "V/foo<CR>d",
    },
    OracleCase {
        name: "block visual search stays blockwise",
        initial_text: WORDS,
        keys: "<C-v>/line<CR>d",
    },
    OracleCase {
        name: "visual search Escape restores the selection",
        initial_text: WORDS,
        keys: "vl/line<Esc>d",
    },
    OracleCase {
        name: "visual search Backspace on an empty prompt cancels",
        initial_text: WORDS,
        keys: "vl/<BS>d",
    },
    OracleCase {
        name: "visual search without a match keeps the selection",
        initial_text: WORDS,
        keys: "wvl/zzz<CR>d",
    },
    OracleCase {
        name: "visual empty search repeats the last pattern",
        initial_text: WORDS,
        keys: "v/a<CR>/<CR>d",
    },
    OracleCase {
        name: "visual search then n",
        initial_text: WORDS,
        keys: "v/line<CR>nd",
    },
    OracleCase {
        name: "visual search then gv",
        initial_text: WORDS,
        keys: "v/line<CR><Esc>gvd",
    },
    OracleCase {
        name: "visual records a macro",
        initial_text: LETTERS,
        keys: "vqallqvbllqv@bd",
    },
    OracleCase {
        name: "visual replays a macro with a count",
        initial_text: LETTERS,
        keys: "qallqv3@ad",
    },
    OracleCase {
        name: "visual repeats the last macro",
        initial_text: LETTERS,
        keys: "qallqv@a@@d",
    },
    OracleCase {
        name: "visual Q replays the last recorded macro",
        initial_text: LETTERS,
        keys: "qallqvQd",
    },
    OracleCase {
        name: "visual recording keeps an f target q",
        initial_text: LETTERS,
        keys: "vqafqq@ad",
    },
    OracleCase {
        name: "linewise visual runs a macro on each line",
        initial_text: LETTERS,
        keys: "qaxqVj@a",
    },
    OracleCase {
        name: "linewise visual macro is one undo step",
        initial_text: LETTERS,
        keys: "qaxqVj@au",
    },
    OracleCase {
        name: "linewise visual Q runs on each line",
        initial_text: LETTERS,
        keys: "qaxqVjQ",
    },
    OracleCase {
        name: "linewise visual repeats the last macro on each line",
        initial_text: LETTERS,
        keys: "qaxqVj@a@@",
    },
    OracleCase {
        name: "linewise visual macro ends insert mode on each line",
        initial_text: LETTERS,
        keys: "qaAx<Esc>qVjj@a",
    },
    OracleCase {
        name: "block visual replays a macro once",
        initial_text: LETTERS,
        keys: "qallq<C-v>j@ad",
    },
];
