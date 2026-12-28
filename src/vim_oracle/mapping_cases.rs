//! Mappings written as keys (`:h :nnoremap`, `:h :xnoremap`), whose keys are
//! read as typed ones in whatever mode they bring about.

use super::{OracleCase, lua_escape};
use crate::config::{KeymapEntry, KeymapSettings, LeaderMapping};

#[derive(Debug, Clone, Copy)]
pub(super) enum MappingKind {
    Normal,
    Visual,
    /// A normal-mode mapping behind the leader key, Space.
    Leader,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct OracleMapping {
    pub(super) kind: MappingKind,
    pub(super) from: &'static str,
    pub(super) to: &'static str,
}

impl OracleMapping {
    pub(super) fn add_to(&self, keymap: &mut KeymapSettings) {
        let entry = KeymapEntry {
            from: self.from.to_string(),
            to: self.to.to_string(),
        };
        match self.kind {
            MappingKind::Normal => keymap.normal.push(entry),
            MappingKind::Visual => keymap.visual.push(entry),
            MappingKind::Leader => keymap.leader_mappings.push(LeaderMapping {
                key: entry.from,
                action: entry.to,
                desc: None,
            }),
        }
    }

    pub(super) fn neovim_lua(&self) -> String {
        let (mode, leader) = match self.kind {
            MappingKind::Normal => ("n", ""),
            MappingKind::Visual => ("x", ""),
            MappingKind::Leader => ("n", "<Space>"),
        };
        format!(
            "vim.api.nvim_set_keymap(\"{mode}\", \"{leader}{}\", \"{}\", {{ noremap = true }})\n",
            lua_escape(self.from),
            lua_escape(self.to)
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct MappedCase {
    pub(super) case: OracleCase,
    pub(super) mappings: &'static [OracleMapping],
}

const fn normal(from: &'static str, to: &'static str) -> OracleMapping {
    OracleMapping {
        kind: MappingKind::Normal,
        from,
        to,
    }
}

const fn visual(from: &'static str, to: &'static str) -> OracleMapping {
    OracleMapping {
        kind: MappingKind::Visual,
        from,
        to,
    }
}

const fn leader(from: &'static str, to: &'static str) -> OracleMapping {
    OracleMapping {
        kind: MappingKind::Leader,
        from,
        to,
    }
}

const fn mapped(
    name: &'static str,
    mappings: &'static [OracleMapping],
    initial_text: &'static str,
    keys: &'static str,
) -> MappedCase {
    MappedCase {
        case: OracleCase {
            name,
            initial_text,
            keys,
        },
        mappings,
    }
}

const TEXT: &str = "one two alpha\nthree four\nfive six seven\n";

pub(super) const MAPPING_CASES: &[MappedCase] = &[
    mapped(
        "a mapping inserts text and leaves insert mode",
        &[normal("H", "iX<Esc>")],
        TEXT,
        "wH",
    ),
    mapped(
        "typing goes on after a mapping that ends in insert mode",
        &[normal("H", "ihello")],
        TEXT,
        "wH world<Esc>",
    ),
    mapped(
        "cw typed by a mapping takes the new word",
        &[normal("H", "cwnew<Esc>w")],
        TEXT,
        "Hx",
    ),
    mapped(
        "R typed by a mapping replaces",
        &[normal("H", "RYY<Esc>")],
        TEXT,
        "Hx",
    ),
    mapped(
        "o and Enter typed by a mapping open lines",
        &[normal("H", "oabc<CR>def<Esc>")],
        TEXT,
        "H",
    ),
    mapped(
        "v typed by a mapping selects for the key after it",
        &[normal("H", "ved")],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping yanks a selection and puts it",
        &[normal("H", "vey$p")],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping changes a word it finds",
        &[normal("H", "ciwx<Esc>")],
        TEXT,
        "wH",
    ),
    mapped(
        "a mapping uses f and r with their characters",
        &[normal("H", "fwrXtarY")],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping sets a mark and goes back to it",
        &[normal("H", "majix<Esc>`aiy<Esc>")],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping yanks into a register and puts from it",
        &[normal("H", "\"ayiw$\"ap")],
        TEXT,
        "H",
    ),
    mapped("a mapping makes a fold", &[normal("H", "zfjGx")], TEXT, "H"),
    mapped(
        "a mapping reselects with gv",
        &[normal("H", "vll<Esc>ggjgvd")],
        TEXT,
        "Hx",
    ),
    mapped(
        "a mapping inserts before a block",
        &[normal("H", "<C-v>jIx<Esc>")],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping goes through many modes",
        &[normal(
            "H",
            "iab<Esc>vhy$pRcd<Esc>:s/a/A/<CR>/four<CR>ciwz<Esc>",
        )],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping ending in visual mode selects for what is typed",
        &[normal("H", "v")],
        TEXT,
        "Hed",
    ),
    mapped(
        "a mapping ending after an operator waits for its motion",
        &[normal("H", "d")],
        TEXT,
        "Hw",
    ),
    mapped(
        "a mapping ending after a quote waits for the register",
        &[normal("H", "\"a")],
        TEXT,
        "Hyiw$p",
    ),
    mapped(
        "a mapping ending in a count applies it to what is typed",
        &[normal("H", "2")],
        TEXT,
        "Hx",
    ),
    mapped(
        "a mapping ending in f waits for the character",
        &[normal("H", "f")],
        TEXT,
        "Htx",
    ),
    mapped(
        "a mapping ending in the command line takes the rest of it",
        &[normal("H", ":")],
        TEXT,
        "Hs/one/Z/<CR>",
    ),
    mapped(
        "a mapping ending in a search takes the rest of the pattern",
        &[normal("H", "/t")],
        TEXT,
        "Hwo<CR>x",
    ),
    mapped(
        "a mapping ending in replace mode replaces what is typed",
        &[normal("H", "R")],
        TEXT,
        "HZZ<Esc>",
    ),
    mapped(
        "a mapping ending in select mode replaces with what is typed",
        &[normal("H", "ghl")],
        TEXT,
        "HZ<Esc>",
    ),
    mapped(
        "a count before a mapping repeats its insert",
        &[normal("H", "iX<Esc>")],
        TEXT,
        "3H",
    ),
    mapped(
        "a count before a mapping opens that many lines",
        &[normal("H", "oab<Esc>")],
        TEXT,
        "3H",
    ),
    mapped(
        "a count before a mapping goes to its first command",
        &[normal("H", "jx")],
        TEXT,
        "3H",
    ),
    mapped(
        "a register before a mapping goes to its first command",
        &[normal("H", "dw")],
        TEXT,
        "\"aHj\"ap$p",
    ),
    mapped(
        "a count before a colon mapping is a range",
        &[normal("H", ":s/e/E/<CR>")],
        TEXT,
        "2H",
    ),
    mapped(
        "dot repeats the insert a mapping made",
        &[normal("H", "iX<Esc>")],
        TEXT,
        "Hj.",
    ),
    mapped(
        "dot repeats the last change of a mapping",
        &[normal("H", "xiQ<Esc>")],
        TEXT,
        "Hj.",
    ),
    mapped(
        "dot repeats the change behind a later motion",
        &[normal("H", "x^")],
        TEXT,
        "Hj.",
    ),
    mapped(
        "dot after a mapping that changes nothing repeats the change before",
        &[normal("H", "w")],
        TEXT,
        "xHj.",
    ),
    mapped(
        "dot after a colon mapping repeats the change before",
        &[normal("H", ":s/o/0/<CR>")],
        TEXT,
        "xH.",
    ),
    mapped(
        "dot repeats a mapped insert with what was typed after it",
        &[normal("H", "ihello")],
        TEXT,
        "H world<Esc>j.",
    ),
    mapped(
        "dot does not map the keys it types again",
        &[normal("H", "x"), normal("x", "dd")],
        TEXT,
        "Hj.",
    ),
    mapped(
        "dot inside a mapping repeats the change before",
        &[normal("H", ".w.")],
        TEXT,
        "xwH",
    ),
    mapped(
        "dot repeats a visual change a mapping made",
        &[normal("H", "vld")],
        TEXT,
        "Hj.",
    ),
    mapped(
        "dot repeats a change over a selection by a visual mapping",
        &[visual("s", "cQ<Esc>")],
        TEXT,
        "vlsj.",
    ),
    mapped(
        "dot repeats a search a mapping typed after an operator",
        &[normal("H", "d/two<CR>")],
        TEXT,
        "Hj0.",
    ),
    mapped(
        "a mapping with two changes is one undo step",
        &[normal("H", "jxx")],
        TEXT,
        "Hu",
    ),
    mapped(
        "a mapping that inserts and changes is one undo step",
        &[normal("H", "xwciwQ<Esc>")],
        TEXT,
        "Hu",
    ),
    mapped(
        "typing after a mapping is part of its undo step",
        &[normal("H", "xi")],
        TEXT,
        "Hfoo<Esc>u",
    ),
    mapped(
        "u inside a mapping undoes what the mapping did before it",
        &[normal("H", "xxux")],
        TEXT,
        "H",
    ),
    mapped(
        "u after a mapping that used u undoes what came after",
        &[normal("H", "xjxux")],
        TEXT,
        "Hu",
    ),
    mapped(
        "u after a mapping goes to its first change",
        &[normal("H", "jwx")],
        TEXT,
        "Hu",
    ),
    mapped(
        "redo of a mapping does all of it",
        &[normal("H", "jwx")],
        TEXT,
        "Hugg<C-r>",
    ),
    mapped(
        "two mappings are two undo steps",
        &[normal("H", "xx")],
        TEXT,
        "HHu",
    ),
    mapped(
        "a macro holding mappings is one undo step",
        &[normal("H", "x")],
        TEXT,
        "qqHHq@qu",
    ),
    mapped(
        "a mapping ending in visual mode ends its undo step",
        &[normal("H", "xv")],
        TEXT,
        "Hdu",
    ),
    mapped(
        "a failing f drops the rest of a mapping",
        &[normal("H", "fzx")],
        TEXT,
        "H",
    ),
    mapped(
        "a failing command after an insert leaves normal mode",
        &[normal("H", "iA<Esc>fzx")],
        TEXT,
        "H",
    ),
    mapped(
        "a failing search drops the rest of a mapping",
        &[normal("H", "/nomatch<CR>x")],
        TEXT,
        "Hx",
    ),
    mapped(
        "a failing command line drops the rest of a mapping",
        &[normal("H", "x:nosuch<CR>x")],
        TEXT,
        "H",
    ),
    mapped(
        "a failing motion in visual mode leaves the selection",
        &[normal("H", "vlfzd")],
        TEXT,
        "Hd",
    ),
    mapped(
        "esc with nothing to cancel does not end a mapping",
        &[normal("H", "x<Esc><Esc>x")],
        TEXT,
        "H",
    ),
    mapped(
        "esc after an operator does not end a mapping",
        &[normal("H", "d<Esc>x")],
        TEXT,
        "H",
    ),
    mapped(
        "esc typed in a command line by a mapping runs it",
        &[normal("H", ":s/o/0/<Esc>x")],
        TEXT,
        "H",
    ),
    mapped(
        "esc typed in visual mode by a mapping leaves it",
        &[normal("H", "v<Esc>x")],
        TEXT,
        "H",
    ),
    mapped(
        "ctrl-c typed in insert mode by a mapping leaves it",
        &[normal("H", "iab<C-c>x")],
        TEXT,
        "H",
    ),
    mapped(
        "recording holds the typed key of a mapping only",
        &[normal("H", "iZ<Esc>")],
        TEXT,
        "qaHxq0\"ap",
    ),
    mapped(
        "playing a recorded mapping runs it again",
        &[normal("H", "iZ<Esc>")],
        TEXT,
        "qaHxqj0@a",
    ),
    mapped(
        "a q that starts a mapping ends a recording without the typed key",
        &[normal("H", "q")],
        TEXT,
        "qaxHxj\"ap",
    ),
    mapped(
        "a later q in a mapping keeps the typed key in the recording",
        &[normal("H", "jq")],
        TEXT,
        "qaxHj\"ap",
    ),
    mapped(
        "a mapping can start a recording",
        &[normal("H", "qal")],
        TEXT,
        "Hxq0\"ap",
    ),
    mapped(
        "a mapping can record a macro of its own",
        &[normal("H", "qaxq")],
        TEXT,
        "H\"ap",
    ),
    mapped(
        "a mapping can play a macro and type on",
        &[normal("H", "@aiQ<Esc>")],
        TEXT,
        "qaxq0Hj",
    ),
    mapped(
        "U with nothing to take back drops the rest of a mapping",
        &[normal("H", "Ux")],
        TEXT,
        "wH",
    ),
    mapped(
        "g- at the oldest state goes on with a mapping",
        &[normal("H", "g-x")],
        TEXT,
        "wH",
    ),
    mapped(
        "g+ at the newest state goes on with a mapping",
        &[normal("H", "g+x")],
        TEXT,
        "wH",
    ),
    mapped(
        "g- in Visual mode drops the rest of a mapping",
        &[normal("H", "vg-d")],
        TEXT,
        "wH",
    ),
    mapped(
        "a failing macro drops the rest of a mapping",
        &[normal("H", "@ax")],
        TEXT,
        "qafzq0H",
    ),
    mapped(
        "ctrl-o runs the first command of a mapping and types the rest",
        &[normal("H", "0x")],
        TEXT,
        "A<C-o>Hfoo<Esc>",
    ),
    mapped(
        "ctrl-o and a mapping of two commands types the second",
        &[normal("H", "wj")],
        TEXT,
        "i<C-o>HZ<Esc>",
    ),
    mapped(
        "a command left by ctrl-o is its own undo step",
        &[normal("H", "x")],
        TEXT,
        "A<C-o>Hfoo<Esc>u",
    ),
    mapped(
        "ctrl-o typed by a mapping runs one command",
        &[normal("H", "i<C-o>0x<Esc>")],
        TEXT,
        "H",
    ),
    mapped(
        "a visual mapping changes the selection",
        &[visual("s", "cQQ<Esc>")],
        TEXT,
        "vesu",
    ),
    mapped(
        "a visual mapping types the new text",
        &[visual("s", "cQQ<Esc>")],
        TEXT,
        "ves",
    ),
    mapped(
        "a visual mapping goes on after yanking",
        &[visual("s", "y$p")],
        TEXT,
        "ves",
    ),
    mapped(
        "a visual mapping goes on after leaving the selection",
        &[visual("s", "<Esc>x")],
        TEXT,
        "wves",
    ),
    mapped(
        "a visual colon mapping takes the selected lines",
        &[visual("s", ":s/e/E/<CR>")],
        TEXT,
        "Vjsx",
    ),
    mapped(
        "a visual colon mapping leaves visual mode and goes on",
        &[visual("s", ":s/o/0/g<CR>x")],
        TEXT,
        "Vs",
    ),
    mapped(
        "ctrl-u drops the range of a visual colon mapping",
        &[visual("s", ":<C-u>s/e/E/<CR>")],
        TEXT,
        "vesx",
    ),
    mapped(
        "a visual mapping can start a new selection",
        &[visual("s", "<Esc>v")],
        TEXT,
        "vsjd",
    ),
    mapped(
        "a visual mapping types a search",
        &[visual("s", "/")],
        TEXT,
        "vsb<CR>d",
    ),
    mapped(
        "a visual mapping appends to a block",
        &[visual("s", "A!<Esc>")],
        TEXT,
        "<C-v>jls",
    ),
    mapped(
        "a count before a visual mapping goes to its first command",
        &[visual("s", "l")],
        TEXT,
        "v2sd",
    ),
    mapped(
        "a count before a visual mapping repeats its insert",
        &[visual("s", "c")],
        TEXT,
        "3vsQ<Esc>",
    ),
    mapped(
        "a register before a visual mapping goes to its first command",
        &[visual("s", "ld")],
        TEXT,
        "v\"asd$\"ap",
    ),
    mapped(
        "ctrl-o in select mode runs the first command of a mapping",
        &[visual("H", "lld")],
        TEXT,
        "gh<C-o>HZ<Esc>",
    ),
    mapped(
        "a leader mapping types text",
        &[leader("zq", "Oleader<Esc>")],
        TEXT,
        "<Space>zq",
    ),
    mapped(
        "typing goes on after a leader mapping",
        &[leader("zq", "ihello")],
        TEXT,
        "<Space>zq world<Esc>",
    ),
    mapped(
        "dot repeats the insert of a leader mapping",
        &[leader("zq", "iL<Esc>")],
        TEXT,
        "<Space>zqj.",
    ),
    mapped(
        "a leader mapping inside a mapping types on in its mode",
        &[normal("Q", "x<Space>zq"), leader("zq", "ji")],
        TEXT,
        "QZ<Esc>u",
    ),
    mapped(
        "recording holds the typed keys of a leader mapping",
        &[leader("z", "iZ<Esc>")],
        TEXT,
        "qa<Space>zxq0\"ap",
    ),
    mapped(
        "a lt notation types a less-than sign",
        &[normal("H", "i<lt>a<gt><Esc>")],
        TEXT,
        "H",
    ),
    mapped(
        "text in angle brackets that names no key is typed",
        &[normal("H", "i<div></b></div><Esc>")],
        TEXT,
        "H",
    ),
    mapped(
        "bar and bslash notations type their characters",
        &[normal("H", "ia<Bar>b<Bslash>c<Esc>")],
        TEXT,
        "H",
    ),
    mapped(
        "two less-than signs shift a line left",
        &[normal("H", "<<")],
        "        one\n",
        "H",
    ),
    mapped(
        "a nop mapping does nothing",
        &[normal("H", "<Nop>")],
        TEXT,
        "Hx",
    ),
    mapped(
        "the keys of insert mode work in a mapping",
        &[normal("H", "Aab<BS><C-w>cd<C-r>a<C-o>0Z<Esc>")],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping types a literal and an expression",
        &[normal("H", "i<C-v>065<C-r>=1+2<CR><Esc>")],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping types the expression register",
        &[normal("H", "\"=1+2<CR>p")],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping answers a substitute question",
        &[normal("H", ":s/o/0/gc<CR>ynx")],
        TEXT,
        "H",
    ),
    mapped(
        "a mapping answers a backwards range question",
        &[normal("H", ":2,1d<CR>yx")],
        TEXT,
        "H",
    ),
    mapped(
        "the keys of normal in a mapping end at the enter",
        &[normal("H", ":normal A!<CR>x")],
        TEXT,
        "H",
    ),
    mapped(
        "insert mode indents after enter typed by a mapping",
        &[normal("H", "A<CR>x<Esc>")],
        "    one\n",
        "H",
    ),
    mapped(
        "a mapped command line stays out of at colon",
        &[normal("H", ":s/e/E/<CR>ix<Esc>")],
        "one a a\nthree e e\nfive a e\n",
        ":s/a/A/<CR>jHj@:",
    ),
    mapped(
        "Ctrl-W typed by a mapping keeps the mapping one undo step",
        &[normal("H", "A xy<C-w>z<Esc>")],
        "one two\nsecond\n",
        "Hu",
    ),
    mapped(
        "Ctrl-G u in a mapping splits its undo step",
        &[normal("H", "A x<C-g>uy<Esc>")],
        "one two\nsecond\n",
        "Hu",
    ),
    mapped(
        "Ctrl-W typed after a mapping starts a new undo step",
        &[normal("H", "A xy")],
        "one two\nsecond\n",
        "Hz<C-w>q<Esc>u",
    ),
];
