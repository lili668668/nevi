use super::OracleCase;

/// A base character with its composing characters is one character to every
/// command: combining marks, emoji sequences, flags and Hangul syllables
/// (`:h mbyte-composing`), verified against real Neovim.
pub(super) const CLUSTER_CASES: &[OracleCase] = &[
    OracleCase {
        name: "r replaces a base with its accent",
        initial_text: "a..\nb\ne\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}\n",
        keys: "ljjrX",
    },
    OracleCase {
        name: "x takes every accent of one base",
        initial_text: "ae\u{301}\u{302}b\n",
        keys: "lxp",
    },
    OracleCase {
        name: "an accent at the start of a line is a character of its own",
        initial_text: "\u{301}ab\n",
        keys: "xp",
    },
    OracleCase {
        name: "l steps over an emoji joined by zero width joiners",
        initial_text: "a\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}b\n",
        keys: "llrX",
    },
    OracleCase {
        name: "x takes a joined emoji whole",
        initial_text: "a\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}b\n",
        keys: "lx$p",
    },
    OracleCase {
        name: "a lone zero width joiner stays with the character before it",
        initial_text: "a\u{200d}b\n",
        keys: "xp",
    },
    OracleCase {
        name: "r replaces an emoji with its skin tone",
        initial_text: "a\u{1f44b}\u{1f3fd}b\n",
        keys: "lrX",
    },
    OracleCase {
        name: "r replaces a character with its emoji selector",
        initial_text: "a\u{2764}\u{fe0f}b\n",
        keys: "lrX",
    },
    OracleCase {
        name: "r replaces a character with its text selector",
        initial_text: "a\u{2764}\u{fe0e}b\n",
        keys: "lrX",
    },
    OracleCase {
        name: "a flag is two regional indicators",
        initial_text: "a\u{1f1fa}\u{1f1f8}b\n",
        keys: "lrX",
    },
    OracleCase {
        name: "a third regional indicator starts another character",
        initial_text: "a\u{1f1fa}\u{1f1f8}\u{1f1fa}b\n",
        keys: "llrX",
    },
    OracleCase {
        name: "four regional indicators are two flags",
        initial_text: "\u{1f1fa}\u{1f1f8}\u{1f1fa}\u{1f1f8}b\n",
        keys: "lx",
    },
    OracleCase {
        name: "Hangul jamo of one syllable are one character",
        initial_text: "a\u{1112}\u{1161}\u{11ab}\u{1112}\u{1161}\u{11ab}b\n",
        keys: "llrX",
    },
    OracleCase {
        name: "an Indic conjunct is one character going forward",
        initial_text: "a\u{915}\u{94d}\u{937}b\n",
        keys: "lrX",
    },
    OracleCase {
        name: "a Devanagari vowel sign stays with its consonant",
        initial_text: "a\u{915}\u{93e}b\n",
        keys: "llhrX",
    },
    OracleCase {
        name: "Arabic lam and alef are one character",
        initial_text: "a\u{644}\u{627}b\n",
        keys: "lrX",
    },
    OracleCase {
        name: "a mark after a tab is a character of its own",
        initial_text: "a\t\u{301}b\n",
        keys: "2lrX",
    },
    OracleCase {
        name: "a mark after a control character is a character of its own",
        initial_text: "a\u{1}\u{301}b\n",
        keys: "2lrX",
    },
    OracleCase {
        name: "a mark after a carriage return is a character of its own",
        initial_text: "a\r\u{301}b\n",
        keys: "2lrX",
    },
    OracleCase {
        name: "h steps back over whole characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "$hhrX",
    },
    OracleCase {
        name: "h with a count counts characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "$5hrX",
    },
    OracleCase {
        name: "l with a count counts characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "5lrX",
    },
    OracleCase {
        name: "Left and Right step over whole characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "<Right><Right><Right><Left>rX",
    },
    OracleCase {
        name: "dollar lands on the start of the last character",
        initial_text: "abe\u{301}\ncd\n",
        keys: "$rX",
    },
    OracleCase {
        name: "g underscore lands on the start of the last character",
        initial_text: "abe\u{301}  \n",
        keys: "g_rX",
    },
    OracleCase {
        name: "w goes over words with accents",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "wrX",
    },
    OracleCase {
        name: "e ends on the start of the last character",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "erX",
    },
    OracleCase {
        name: "b goes back over words with accents",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "$brX",
    },
    OracleCase {
        name: "ge goes back to the start of the last character",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "$gerX",
    },
    OracleCase {
        name: "W and E go by characters",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "ErXWrY",
    },
    OracleCase {
        name: "f finds a base only without its accent",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "0fex",
    },
    OracleCase {
        name: "F finds a base only without its accent",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "$Fex",
    },
    OracleCase {
        name: "t stops on the whole character before the target",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "0texx",
    },
    OracleCase {
        name: "a repeated till goes over whole characters",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "0te;x",
    },
    OracleCase {
        name: "a delete up to a character takes whole clusters",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "0d2te",
    },
    OracleCase {
        name: "T lands on the character after the target",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "$TeiX<Esc>",
    },
    OracleCase {
        name: "percent finds a bracket beside accents",
        initial_text: "(e\u{301}ae\u{301})e\u{301}\n",
        keys: "%rX",
    },
    OracleCase {
        name: "the screen column command goes to the character covering it",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "4|rX",
    },
    OracleCase {
        name: "the screen column command counts a flag as two cells",
        initial_text: "a\u{1f1fa}\u{1f1f8}b\n",
        keys: "4|rX",
    },
    OracleCase {
        name: "j from column 3 of the ruler lands on a whole character",
        initial_text: "abcdefghijklmnopqrstuvwxyz\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "3|jrX",
    },
    OracleCase {
        name: "j from column 5 of the ruler lands on a whole character",
        initial_text: "abcdefghijklmnopqrstuvwxyz\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "5|jrX",
    },
    OracleCase {
        name: "j from column 7 of the ruler lands on a whole character",
        initial_text: "abcdefghijklmnopqrstuvwxyz\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "7|jrX",
    },
    OracleCase {
        name: "j from column 9 of the ruler lands on a whole character",
        initial_text: "abcdefghijklmnopqrstuvwxyz\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "9|jrX",
    },
    OracleCase {
        name: "j from column 11 of the ruler lands on a whole character",
        initial_text: "abcdefghijklmnopqrstuvwxyz\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "11|jrX",
    },
    OracleCase {
        name: "j from column 13 of the ruler lands on a whole character",
        initial_text: "abcdefghijklmnopqrstuvwxyz\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "13|jrX",
    },
    OracleCase {
        name: "j from column 15 of the ruler lands on a whole character",
        initial_text: "abcdefghijklmnopqrstuvwxyz\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "15|jrX",
    },
    OracleCase {
        name: "j from column 17 of the ruler lands on a whole character",
        initial_text: "abcdefghijklmnopqrstuvwxyz\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "17|jrX",
    },
    OracleCase {
        name: "k after 1 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j1lkrX",
    },
    OracleCase {
        name: "j after 1 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "1ljrX",
    },
    OracleCase {
        name: "k after 2 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j2lkrX",
    },
    OracleCase {
        name: "j after 2 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "2ljrX",
    },
    OracleCase {
        name: "k after 3 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j3lkrX",
    },
    OracleCase {
        name: "j after 3 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "3ljrX",
    },
    OracleCase {
        name: "k after 4 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j4lkrX",
    },
    OracleCase {
        name: "j after 4 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "4ljrX",
    },
    OracleCase {
        name: "k after 5 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j5lkrX",
    },
    OracleCase {
        name: "j after 5 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "5ljrX",
    },
    OracleCase {
        name: "k after 6 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j6lkrX",
    },
    OracleCase {
        name: "j after 6 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "6ljrX",
    },
    OracleCase {
        name: "k after 7 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j7lkrX",
    },
    OracleCase {
        name: "j after 7 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "7ljrX",
    },
    OracleCase {
        name: "k after 8 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j8lkrX",
    },
    OracleCase {
        name: "j after 8 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "8ljrX",
    },
    OracleCase {
        name: "k after 9 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j9lkrX",
    },
    OracleCase {
        name: "j after 9 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "9ljrX",
    },
    OracleCase {
        name: "k after 10 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "j10lkrX",
    },
    OracleCase {
        name: "j after 10 steps keeps the screen column of the cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nabcdefghijklmnopqrstuvwxyz\n",
        keys: "10ljrX",
    },
    OracleCase {
        name: "go counts bytes into a cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}z\n",
        keys: "4gorX",
    },
    OracleCase {
        name: "a search lands on the start of the cluster",
        initial_text: "ab e\u{301}e\u{301}z\n",
        keys: "/z<CR>hrX",
    },
    OracleCase {
        name: "a mark is set on a whole character",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "llmaj`arX",
    },
    OracleCase {
        name: "x with a count counts characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "l3xp",
    },
    OracleCase {
        name: "X takes whole characters before the cursor",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "$2XP",
    },
    OracleCase {
        name: "s replaces whole characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "lclY<Esc>",
    },
    OracleCase {
        name: "r with a count replaces that many characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "l4rX",
    },
    OracleCase {
        name: "r with too great a count does nothing",
        initial_text: "ae\u{301}e\u{301}\n",
        keys: "4rX",
    },
    OracleCase {
        name: "tilde with a count toggles that many characters",
        initial_text: "ae\u{301}b\n",
        keys: "3~",
    },
    OracleCase {
        name: "gU keeps the accents",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "gUU",
    },
    OracleCase {
        name: "g question mark keeps the accents",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "g??",
    },
    OracleCase {
        name: "Ctrl+a after a cluster adds to the number",
        initial_text: "e\u{301} 9x\n",
        keys: "<C-a>",
    },
    OracleCase {
        name: "p puts after the whole character",
        initial_text: "ae\u{301}b\nX\n",
        keys: "jylkp",
    },
    OracleCase {
        name: "P puts before the whole character",
        initial_text: "ae\u{301}b\nX\n",
        keys: "jylklP",
    },
    OracleCase {
        name: "p leaves the cursor on the start of the last put character",
        initial_text: "ae\u{301}\n",
        keys: "yyylpprX",
    },
    OracleCase {
        name: "dl yanks the whole character into the register",
        initial_text: "a\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}b\n",
        keys: "ldl$p",
    },
    OracleCase {
        name: "i inserts before the whole character",
        initial_text: "ae\u{301}b\n",
        keys: "liX<Esc>",
    },
    OracleCase {
        name: "a appends after the whole character",
        initial_text: "ae\u{301}b\n",
        keys: "laX<Esc>",
    },
    OracleCase {
        name: "leaving Insert mode goes back a whole character",
        initial_text: "ab\n",
        keys: "A\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}<Esc>rX",
    },
    OracleCase {
        name: "an exclusive delete ends before a whole character",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "d4l",
    },
    OracleCase {
        name: "an inclusive delete takes a whole character",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "de.",
    },
    OracleCase {
        name: "dw and dot go by characters",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "dw.",
    },
    OracleCase {
        name: "D starts on a whole character",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "2lD",
    },
    OracleCase {
        name: "a change with a count counts characters",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "3clQ<Esc>w.",
    },
    OracleCase {
        name: "diw takes a word with accents",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "llldiw",
    },
    OracleCase {
        name: "di quote keeps the accent after the closing quote",
        initial_text: "a \"e\u{301}b\"e\u{301}z\n",
        keys: "3ldi\"",
    },
    OracleCase {
        name: "da parenthesis takes whole characters",
        initial_text: "a(e\u{301})e\u{301}\n",
        keys: "2lda(",
    },
    OracleCase {
        name: "J puts the cursor on a whole character",
        initial_text: "ae\u{301}\ne\u{301}b\n",
        keys: "JrX",
    },
    OracleCase {
        name: "gJ puts the cursor on a whole character",
        initial_text: "ae\u{301}\ne\u{301}b\n",
        keys: "gJrX",
    },
    OracleCase {
        name: "a macro steps over whole characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "qqlxq+@q",
    },
    OracleCase {
        name: "undo restores a deleted cluster in one step",
        initial_text: "a\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}b\n",
        keys: "lxurX",
    },
    OracleCase {
        name: "R replaces one character with each typed one",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "lRXY<Esc>",
    },
    OracleCase {
        name: "Backspace in Replace mode restores whole characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "lRXY<BS><BS><Esc>",
    },
    OracleCase {
        name: "a typed mark in Replace mode takes a character too",
        initial_text: "abcd\n",
        keys: "RXe\u{301}<Esc>",
    },
    OracleCase {
        name: "Visual covers the whole of its last character",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "vlly$p",
    },
    OracleCase {
        name: "Visual delete takes the whole of its last character",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "vld",
    },
    OracleCase {
        name: "Visual backwards covers the whole of its first character",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "$vhhd",
    },
    OracleCase {
        name: "Visual r replaces each cluster once",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "v4lrX",
    },
    OracleCase {
        name: "Visual U keeps the accents",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "v$U",
    },
    OracleCase {
        name: "Visual put replaces whole characters",
        initial_text: "ae\u{301}b\nXY\n",
        keys: "jyiwklvp",
    },
    OracleCase {
        name: "gv selects the same whole characters",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "vll<Esc>$gvd",
    },
    OracleCase {
        name: "o swaps the ends of a selection of clusters",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "vllohd",
    },
    OracleCase {
        name: "a block delete goes by the cells of clusters",
        initial_text: "a\u{1f1fa}\u{1f1f8}cd\nabcdef\nae\u{301}e\u{301}cd\n",
        keys: "l<C-v>jjld",
    },
    OracleCase {
        name: "a block replace fills the cells of a wide cluster",
        initial_text: "a\u{1f1fa}\u{1f1f8}cd\nabcdef\nae\u{301}e\u{301}cd\n",
        keys: "l<C-v>jjlrX",
    },
    OracleCase {
        name: "a block insert goes before whole characters",
        initial_text: "a\u{1f1fa}\u{1f1f8}cd\nabcdef\nae\u{301}e\u{301}cd\n",
        keys: "ll<C-v>jjIX<Esc>",
    },
    OracleCase {
        name: "a block append goes after whole characters",
        initial_text: "a\u{1f1fa}\u{1f1f8}cd\nabcdef\nae\u{301}e\u{301}cd\n",
        keys: "l<C-v>jjAX<Esc>",
    },
    OracleCase {
        name: "a block yank and put keep clusters whole",
        initial_text: "a\u{1f1fa}\u{1f1f8}cd\nabcdef\nae\u{301}e\u{301}cd\n",
        keys: "l<C-v>jjly$p",
    },
    OracleCase {
        name: "a block put goes after a whole cluster",
        initial_text: "a\u{1f1fa}\u{1f1f8}cd\nabcdef\nae\u{301}e\u{301}cd\n",
        keys: "<C-v>jjy$p",
    },
    OracleCase {
        name: "a block change takes whole characters",
        initial_text: "a\u{1f1fa}\u{1f1f8}cd\nabcdef\nae\u{301}e\u{301}cd\n",
        keys: "ll<C-v>jjcX<Esc>",
    },
    OracleCase {
        name: "Backspace deletes a whole cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "A<BS><BS><BS><Esc>",
    },
    OracleCase {
        name: "Delete takes a whole cluster",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "0i<Del><Del><Del><Esc>",
    },
    OracleCase {
        name: "Ctrl+w takes a word with accents",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "A<C-w><Esc>",
    },
    OracleCase {
        name: "Ctrl+u takes the line of clusters",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: "A<C-u><Esc>",
    },
    OracleCase {
        name: "Left in Insert mode steps over whole characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "A<Left><Left><Left>X<Esc>",
    },
    OracleCase {
        name: "Right in Insert mode steps over whole characters",
        initial_text: "ae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "0i<Right><Right><Right>X<Esc>",
    },
    OracleCase {
        name: "Ctrl+e copies from the line below by screen column",
        initial_text: "x\nae\u{301}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{1f44b}\u{1f3fd}\u{2764}\u{fe0f}\u{1f1fa}\u{1f1f8}\u{1112}\u{1161}\u{11ab}\u{644}\u{627}z\n",
        keys: "O<C-e><C-e><C-e><C-e><C-e><C-e><Esc>",
    },
    OracleCase {
        name: "a mark typed after a base joins it",
        initial_text: "ab\n",
        keys: "A\u{301}<Esc>rX",
    },
    OracleCase {
        name: "Backspace takes a typed mark with its base",
        initial_text: "ab\n",
        keys: "A\u{301}<BS><Esc>",
    },
    OracleCase {
        name: "dot repeats a change typed with accents",
        initial_text: "ab cd\n",
        keys: "cwe\u{301}<Esc>w.",
    },
    OracleCase {
        name: "a dot in a pattern matches a whole cluster",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: ":s/./x/g<CR>",
    },
    OracleCase {
        name: "a letter in a pattern does not match it with an accent",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: ":s/e/x/g<CR>",
    },
    OracleCase {
        name: "a collection matches a whole cluster",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: ":s/[e]/x/g<CR>",
    },
    OracleCase {
        name: "backslash Z ignores the accents",
        initial_text: "ae\u{301}be\u{301}c e\u{301}e\u{301}x\n",
        keys: ":s/e\\Z/x/g<CR>",
    },
    OracleCase {
        name: "a composing character in a pattern matches its cluster",
        initial_text: "ae\u{301}be\u{302}\n",
        keys: ":s/\u{301}/x/<CR>",
    },
    OracleCase {
        name: "marks are parts of words for the word boundaries",
        initial_text: "e\u{301} e\n",
        keys: ":s/\\<lt>e\\>/x/g<CR>",
    },
    OracleCase {
        name: "star takes a word with its accents",
        initial_text: "e\u{301}t e\u{301}t et\n",
        keys: "*rX",
    },
    OracleCase {
        name: "a search does not match before an accent",
        initial_text: "e\u{301}e x\n",
        keys: "$/e<CR>rX",
    },
    OracleCase {
        name: "gn selects a match of whole characters",
        initial_text: "ab \u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467} cd \u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\n",
        keys: "/\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}<CR>ggdgn",
    },
    OracleCase {
        name: "Backspace in a command line takes a whole character",
        initial_text: "a\n",
        keys: ":s/a/e\u{301}<BS>x/<CR>",
    },
    OracleCase {
        name: "Ctrl+w in a command line takes a word with accents",
        initial_text: "a\n",
        keys: ":s/a/q e\u{301}e\u{301}<C-w>x/<CR>",
    },
    OracleCase {
        name: "Backspace in a search takes a whole character",
        initial_text: "ex ax\n",
        keys: "/ae\u{301}<BS>x<CR>rX",
    },
];
