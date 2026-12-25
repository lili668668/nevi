use super::OracleCase;

const TEXT_0: &str = "d\nc\nb\n\na\n  z y\nx\n";

/// `!{motion}`, `!!`, Visual `!` and their repeats.
pub(super) const FILTER_CASES: &[OracleCase] = &[
    OracleCase {
        name: "filter: what 2Gl!!sort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!!sort<CR>",
    },
    OracleCase {
        name: "filter: leaving the prompt of 2Gl!!sort<Esc>ix<Esc>",
        initial_text: TEXT_0,
        keys: "2Gl!!sort<Esc>ix<Esc>",
    },
    OracleCase {
        name: "filter: undo of 2Gl!!sort<CR>u",
        initial_text: TEXT_0,
        keys: "2Gl!!sort<CR>u",
    },
    OracleCase {
        name: "filter: what 2Gl3!!sort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl3!!sort<CR>",
    },
    OracleCase {
        name: "filter: what 2Gl!jsort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!jsort<CR>",
    },
    OracleCase {
        name: "filter: undo of 2Gl!jsort<CR>u",
        initial_text: TEXT_0,
        keys: "2Gl!jsort<CR>u",
    },
    OracleCase {
        name: "filter: what 2Gl!ktr a-z A-Z<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!ktr a-z A-Z<CR>",
    },
    OracleCase {
        name: "filter: leaving the prompt of 2Gl!ktr a-z A-Z<Esc>ix<Esc>",
        initial_text: TEXT_0,
        keys: "2Gl!ktr a-z A-Z<Esc>ix<Esc>",
    },
    OracleCase {
        name: "filter: what 2Gl!Gsort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!Gsort<CR>",
    },
    OracleCase {
        name: "filter: undo of 2Gl!Gsort<CR>u",
        initial_text: TEXT_0,
        keys: "2Gl!Gsort<CR>u",
    },
    OracleCase {
        name: "filter: what 2Gl!ggsort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!ggsort<CR>",
    },
    OracleCase {
        name: "filter: what 2Gl!ipsort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!ipsort<CR>",
    },
    OracleCase {
        name: "filter: leaving the prompt of 2Gl!ipsort<Esc>ix<Esc>",
        initial_text: TEXT_0,
        keys: "2Gl!ipsort<Esc>ix<Esc>",
    },
    OracleCase {
        name: "filter: undo of 2Gl!ipsort<CR>u",
        initial_text: TEXT_0,
        keys: "2Gl!ipsort<CR>u",
    },
    OracleCase {
        name: "filter: what 2Gl!apsort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!apsort<CR>",
    },
    OracleCase {
        name: "filter: what 2Gl!}sort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!}sort<CR>",
    },
    OracleCase {
        name: "filter: undo of 2Gl!}sort<CR>u",
        initial_text: TEXT_0,
        keys: "2Gl!}sort<CR>u",
    },
    OracleCase {
        name: "filter: what 2Gl!{sort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!{sort<CR>",
    },
    OracleCase {
        name: "filter: leaving the prompt of 2Gl!{sort<Esc>ix<Esc>",
        initial_text: TEXT_0,
        keys: "2Gl!{sort<Esc>ix<Esc>",
    },
    OracleCase {
        name: "filter: what 2Gl2!jsort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl2!jsort<CR>",
    },
    OracleCase {
        name: "filter: undo of 2Gl2!jsort<CR>u",
        initial_text: TEXT_0,
        keys: "2Gl2!jsort<CR>u",
    },
    OracleCase {
        name: "filter: what 2Gl!2jsort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!2jsort<CR>",
    },
    OracleCase {
        name: "filter: what 2Glj!!cat<CR> does",
        initial_text: TEXT_0,
        keys: "2Glj!!cat<CR>",
    },
    OracleCase {
        name: "filter: leaving the prompt of 2Glj!!cat<Esc>ix<Esc>",
        initial_text: TEXT_0,
        keys: "2Glj!!cat<Esc>ix<Esc>",
    },
    OracleCase {
        name: "filter: undo of 2Glj!!cat<CR>u",
        initial_text: TEXT_0,
        keys: "2Glj!!cat<CR>u",
    },
    OracleCase {
        name: "filter: what 2GlG!!tr a-z A-Z<CR> does",
        initial_text: TEXT_0,
        keys: "2GlG!!tr a-z A-Z<CR>",
    },
    OracleCase {
        name: "filter: what 2Gl7!!sort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl7!!sort<CR>",
    },
    OracleCase {
        name: "filter: undo of 2Gl7!!sort<CR>u",
        initial_text: TEXT_0,
        keys: "2Gl7!!sort<CR>u",
    },
    OracleCase {
        name: "filter: what 2Gl9!!sort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl9!!sort<CR>",
    },
    OracleCase {
        name: "filter: leaving the prompt of 2Gl9!!sort<Esc>ix<Esc>",
        initial_text: TEXT_0,
        keys: "2Gl9!!sort<Esc>ix<Esc>",
    },
    OracleCase {
        name: "filter: what 2Gl!/a<CR>sort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!/a<CR>sort<CR>",
    },
    OracleCase {
        name: "filter: undo of 2Gl!/a<CR>sort<CR>u",
        initial_text: TEXT_0,
        keys: "2Gl!/a<CR>sort<CR>u",
    },
    OracleCase {
        name: "filter: what 2Gl!lsort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!lsort<CR>",
    },
    OracleCase {
        name: "filter: what 2Gl!wsort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!wsort<CR>",
    },
    OracleCase {
        name: "filter: leaving the prompt of 2Gl!wsort<Esc>ix<Esc>",
        initial_text: TEXT_0,
        keys: "2Gl!wsort<Esc>ix<Esc>",
    },
    OracleCase {
        name: "filter: undo of 2Gl!wsort<CR>u",
        initial_text: TEXT_0,
        keys: "2Gl!wsort<CR>u",
    },
    OracleCase {
        name: "filter: what 2Gl!$sort<CR> does",
        initial_text: TEXT_0,
        keys: "2Gl!$sort<CR>",
    },
    OracleCase {
        name: "filter: dot, j!!tr a-z A-Z<CR>k.",
        initial_text: TEXT_0,
        keys: "j!!tr a-z A-Z<CR>k.",
    },
    OracleCase {
        name: "filter: dot motion, !jsort<CR>4G.",
        initial_text: TEXT_0,
        keys: "!jsort<CR>4G.",
    },
    OracleCase {
        name: "filter: dot count, !jsort<CR>4G3.",
        initial_text: TEXT_0,
        keys: "!jsort<CR>4G3.",
    },
    OracleCase {
        name: "filter: dot cancel, x!!<Esc>j.",
        initial_text: TEXT_0,
        keys: "x!!<Esc>j.",
    },
    OracleCase {
        name: "filter: dot empty, x!!<CR>j.",
        initial_text: TEXT_0,
        keys: "x!!<CR>j.",
    },
    OracleCase {
        name: "filter: visual, jVj!sort<CR>",
        initial_text: TEXT_0,
        keys: "jVj!sort<CR>",
    },
    OracleCase {
        name: "filter: visual char, jlvj!sort<CR>",
        initial_text: TEXT_0,
        keys: "jlvj!sort<CR>",
    },
    OracleCase {
        name: "filter: visual block, j<C-v>j!sort<CR>",
        initial_text: TEXT_0,
        keys: "j<C-v>j!sort<CR>",
    },
    OracleCase {
        name: "filter: visual dot, Vj!sort<CR>4G.",
        initial_text: TEXT_0,
        keys: "Vj!sort<CR>4G.",
    },
    OracleCase {
        name: "filter: undo of Gkk3lVj!sort<CR>u",
        initial_text: TEXT_0,
        keys: "Gkk3lVj!sort<CR>u",
    },
    OracleCase {
        name: "filter: visual gv, jVj!sort<CR>gvd",
        initial_text: TEXT_0,
        keys: "jVj!sort<CR>gvd",
    },
    OracleCase {
        name: "filter: empty command, j!!<CR>ix<Esc>",
        initial_text: TEXT_0,
        keys: "j!!<CR>ix<Esc>",
    },
    OracleCase {
        name: "filter: atcolon, j!!tr a-z A-Z<CR>j@:",
        initial_text: TEXT_0,
        keys: "j!!tr a-z A-Z<CR>j@:",
    },
    OracleCase {
        name: "filter: macro, qa!!tr a-z A-Z<CR>jq@a",
        initial_text: TEXT_0,
        keys: "qa!!tr a-z A-Z<CR>jq@a",
    },
    OracleCase {
        name: "filter: macro fails, qa:9,10!sort<CR>xq2G@a",
        initial_text: TEXT_0,
        keys: "qa:9,10!sort<CR>xq2G@a",
    },
    OracleCase {
        name: "filter: count colon bang, 2G3:!sort<CR>",
        initial_text: TEXT_0,
        keys: "2G3:!sort<CR>",
    },
    OracleCase {
        name: "filter: range mark, 2Gma4Gmb:'a,'b!sort<CR>",
        initial_text: TEXT_0,
        keys: "2Gma4Gmb:'a,'b!sort<CR>",
    },
    OracleCase {
        name: "filter: pipe, !Gsort | tr a-z A-Z<CR>",
        initial_text: TEXT_0,
        keys: "!Gsort | tr a-z A-Z<CR>",
    },
    OracleCase {
        name: "filter: bar belongs to shell, j:.!cat|tr a-z A-Z<CR>",
        initial_text: TEXT_0,
        keys: "j:.!cat|tr a-z A-Z<CR>",
    },
    OracleCase {
        name: "filter: g filter, :g/[ab]/.!tr a-z A-Z<CR>",
        initial_text: TEXT_0,
        keys: ":g/[ab]/.!tr a-z A-Z<CR>",
    },
    OracleCase {
        name: "filter: norm filter, :2,3norm !!tr a-z A-Z<C-v><CR><CR>",
        initial_text: TEXT_0,
        keys: ":2,3norm !!tr a-z A-Z<C-v><CR><CR>",
    },
    OracleCase {
        name: "repeated filter: vd cat, Vj!cat -n<CR>4G.",
        initial_text: TEXT_0,
        keys: "Vj!cat -n<CR>4G.",
    },
    OracleCase {
        name: "repeated filter: vd cat 3, Vj!cat -n<CR>6G.",
        initial_text: TEXT_0,
        keys: "Vj!cat -n<CR>6G.",
    },
    OracleCase {
        name: "repeated filter: vd char, vj!cat -n<CR>4G.",
        initial_text: TEXT_0,
        keys: "vj!cat -n<CR>4G.",
    },
    OracleCase {
        name: "repeated filter: dd fail, G!!cat -n<CR>gg.",
        initial_text: TEXT_0,
        keys: "G!!cat -n<CR>gg.",
    },
    OracleCase {
        name: "repeated filter: dot 2, !jcat -n<CR>6G.",
        initial_text: TEXT_0,
        keys: "!jcat -n<CR>6G.",
    },
    OracleCase {
        name: "repeated filter: dot count, !!cat -n<CR>4G3.",
        initial_text: TEXT_0,
        keys: "!!cat -n<CR>4G3.",
    },
    OracleCase {
        name: "repeated filter: dot esc count, x!j<Esc>4G.",
        initial_text: TEXT_0,
        keys: "x!j<Esc>4G.",
    },
    OracleCase {
        name: "repeated filter: dot G, 4G!Gcat -n<CR>2G.",
        initial_text: TEXT_0,
        keys: "4G!Gcat -n<CR>2G.",
    },
    OracleCase {
        name: "repeated filter: dot gg, 3G!ggcat -n<CR>6G.",
        initial_text: TEXT_0,
        keys: "3G!ggcat -n<CR>6G.",
    },
    OracleCase {
        name: "repeated filter: dot ip, !ipcat -n<CR>6G.",
        initial_text: TEXT_0,
        keys: "!ipcat -n<CR>6G.",
    },
];
