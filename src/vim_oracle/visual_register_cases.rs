use super::OracleCase;

const TEXT: &str = "abcdef ghi\nsecond line\nthird here\nfourth\nfifth\n";

/// `"{reg}` in Visual mode, verified against real Neovim. Each case reads the
/// register back, so the snapshot shows what went into it.
pub(super) const VISUAL_REGISTER_CASES: &[OracleCase] = &[
    OracleCase {
        name: "visual yank into a register",
        initial_text: TEXT,
        keys: "vl\"ay$\"ap",
    },
    OracleCase {
        name: "visual delete into a register",
        initial_text: TEXT,
        keys: "vl\"adj\"ap",
    },
    OracleCase {
        name: "visual x into a register",
        initial_text: TEXT,
        keys: "v\"ax$\"ap",
    },
    OracleCase {
        name: "visual Del into a register",
        initial_text: TEXT,
        keys: "vl\"a<Del>$\"ap",
    },
    OracleCase {
        name: "visual X into a register",
        initial_text: TEXT,
        keys: "v\"aXG\"ap",
    },
    OracleCase {
        name: "visual D into a register",
        initial_text: TEXT,
        keys: "vl\"aDG\"ap",
    },
    OracleCase {
        name: "visual Y into a register",
        initial_text: TEXT,
        keys: "vl\"aYG\"ap",
    },
    OracleCase {
        name: "linewise visual yank into a register",
        initial_text: TEXT,
        keys: "V\"aYG\"ap",
    },
    OracleCase {
        name: "linewise visual delete into a register",
        initial_text: TEXT,
        keys: "V\"adj\"ap",
    },
    OracleCase {
        name: "visual c into a register",
        initial_text: TEXT,
        keys: "v\"acZ<Esc>$\"ap",
    },
    OracleCase {
        name: "visual s into a register",
        initial_text: TEXT,
        keys: "v\"asZ<Esc>$\"ap",
    },
    OracleCase {
        name: "visual C into a register",
        initial_text: TEXT,
        keys: "vl\"aCZ<Esc>G\"ap",
    },
    OracleCase {
        name: "visual R into a register",
        initial_text: TEXT,
        keys: "vl\"aRZ<Esc>G\"ap",
    },
    OracleCase {
        name: "linewise visual change into a register",
        initial_text: TEXT,
        keys: "V\"acZ<Esc>G\"ap",
    },
    OracleCase {
        name: "visual registers leave the unnamed register usable",
        initial_text: TEXT,
        keys: "vl\"ay$p",
    },
    OracleCase {
        name: "visual yank into a register leaves register zero",
        initial_text: TEXT,
        keys: "vl\"ay$\"0p",
    },
    OracleCase {
        name: "visual two registers read back separately",
        initial_text: TEXT,
        keys: "v\"byl\"Byj\"bp",
    },
    OracleCase {
        name: "visual later register name wins",
        initial_text: TEXT,
        keys: "vl\"a\"bd$\"bp",
    },
    OracleCase {
        name: "visual black hole delete keeps the unnamed register",
        initial_text: TEXT,
        keys: "ywwv\"_d$p",
    },
    OracleCase {
        name: "linewise visual black hole delete",
        initial_text: TEXT,
        keys: "ywVj\"_dGp",
    },
    OracleCase {
        name: "visual black hole change",
        initial_text: TEXT,
        keys: "yiwwviw\"_cX<Esc>0P",
    },
    OracleCase {
        name: "visual yank appends to a register",
        initial_text: TEXT,
        keys: "\"ayiwwve\"Ay$\"ap",
    },
    OracleCase {
        name: "visual append leaves the whole register unnamed",
        initial_text: TEXT,
        keys: "\"ayiwwve\"Ay$p",
    },
    OracleCase {
        name: "linewise visual append turns a register linewise",
        initial_text: TEXT,
        keys: "vl\"ayjV\"AyG\"ap",
    },
    OracleCase {
        name: "visual append to a linewise register stays linewise",
        initial_text: TEXT,
        keys: "V\"ayjvl\"AyG\"ap",
    },
    OracleCase {
        name: "visual delete appends to a register",
        initial_text: TEXT,
        keys: "\"ayiwjV\"Ady$\"ap",
    },
    OracleCase {
        name: "yank appends to a register and the unnamed one",
        initial_text: TEXT,
        keys: "\"ayiww\"Ayiw$p",
    },
    OracleCase {
        name: "yank appends characters to a linewise register",
        initial_text: TEXT,
        keys: "\"ayyjw\"Ayiw$p",
    },
    OracleCase {
        name: "visual yank into a numbered register",
        initial_text: TEXT,
        keys: "vl\"5y$\"5p",
    },
    OracleCase {
        name: "visual delete into register one",
        initial_text: TEXT,
        keys: "vl\"1d$\"1p",
    },
    OracleCase {
        name: "linewise delete into register one fills register two",
        initial_text: TEXT,
        keys: "V\"1dG\"2p",
    },
    OracleCase {
        name: "visual multiline named delete also fills register one",
        initial_text: TEXT,
        keys: "vj\"adG\"1p",
    },
    OracleCase {
        name: "named linewise delete also fills register one",
        initial_text: TEXT,
        keys: "\"addG\"1p",
    },
    OracleCase {
        name: "visual named small delete keeps the small delete register",
        initial_text: TEXT,
        keys: "vld0vl\"ad$\"-p",
    },
    OracleCase {
        name: "visual delete into the small delete register",
        initial_text: TEXT,
        keys: "vl\"-d$\"-p",
    },
    OracleCase {
        name: "block delete on one line is a small delete",
        initial_text: TEXT,
        keys: "<C-v>ld$\"1p",
    },
    OracleCase {
        name: "visual delete into register zero",
        initial_text: TEXT,
        keys: "vl\"0d$\"0p",
    },
    OracleCase {
        name: "visual quote quote delete fills register zero",
        initial_text: TEXT,
        keys: "v\"\"ld$\"0p",
    },
    OracleCase {
        name: "visual delete into a read-only register does nothing",
        initial_text: TEXT,
        keys: "wvl\"%d",
    },
    OracleCase {
        name: "linewise delete into a read-only register does nothing",
        initial_text: TEXT,
        keys: "jwV\"%d",
    },
    OracleCase {
        name: "block delete into a read-only register does nothing",
        initial_text: TEXT,
        keys: "w<C-v>j\"%d",
    },
    OracleCase {
        name: "visual change into a read-only register only inserts",
        initial_text: TEXT,
        keys: "wvl\"%cZ<Esc>",
    },
    OracleCase {
        name: "linewise change into a read-only register only inserts",
        initial_text: TEXT,
        keys: "jwV\"%cZ<Esc>",
    },
    OracleCase {
        name: "block change into a read-only register only inserts",
        initial_text: TEXT,
        keys: "w<C-v>j\"%cZ<Esc>",
    },
    OracleCase {
        name: "visual yank into a read-only register only ends visual mode",
        initial_text: TEXT,
        keys: "vl\"%y$p",
    },
    OracleCase {
        name: "visual put from a register",
        initial_text: TEXT,
        keys: "\"ayiwwviw\"ap",
    },
    OracleCase {
        name: "visual put from a register keeps the replaced text unnamed",
        initial_text: TEXT,
        keys: "\"ayiwwviw\"ap$p",
    },
    OracleCase {
        name: "visual put of an empty register deletes",
        initial_text: TEXT,
        keys: "vl\"ap",
    },
    OracleCase {
        name: "visual put of an empty register keeps the text unnamed",
        initial_text: TEXT,
        keys: "vl\"ap$p",
    },
    OracleCase {
        name: "visual P of an empty register changes no register",
        initial_text: TEXT,
        keys: "vl\"aP$p",
    },
    OracleCase {
        name: "visual put with nothing yanked deletes",
        initial_text: TEXT,
        keys: "vlp$p",
    },
    OracleCase {
        name: "linewise put of an empty register deletes the lines",
        initial_text: TEXT,
        keys: "jwV\"zp",
    },
    OracleCase {
        name: "linewise P of an empty register keeps the unnamed register",
        initial_text: TEXT,
        keys: "ywV\"zPGp",
    },
    OracleCase {
        name: "block put of an empty register deletes",
        initial_text: TEXT,
        keys: "w<C-v>j\"zp",
    },
    OracleCase {
        name: "linewise black hole put leaves an empty line",
        initial_text: TEXT,
        keys: "jwV\"_p",
    },
    OracleCase {
        name: "visual black hole put deletes",
        initial_text: TEXT,
        keys: "ywwviw\"_P$p",
    },
    OracleCase {
        name: "visual invalid register name is ignored",
        initial_text: TEXT,
        keys: "v\"!lld",
    },
    OracleCase {
        name: "visual Escape cancels the register name",
        initial_text: TEXT,
        keys: "v\"<Esc>lld",
    },
    OracleCase {
        name: "visual count before a register applies to the motion",
        initial_text: TEXT,
        keys: "v2\"ald$p",
    },
    OracleCase {
        name: "visual counts around a register multiply",
        initial_text: TEXT,
        keys: "v2\"a3ld$p",
    },
    OracleCase {
        name: "visual count survives the register for the operator",
        initial_text: TEXT,
        keys: "v2\"ay$\"ap",
    },
    OracleCase {
        name: "visual motion drops the register",
        initial_text: TEXT,
        keys: "v\"ald$\"ap",
    },
    OracleCase {
        name: "visual find drops the register",
        initial_text: TEXT,
        keys: "v\"afcd$\"ap",
    },
    OracleCase {
        name: "visual text object drops the register",
        initial_text: TEXT,
        keys: "v\"aiwd$p",
    },
    OracleCase {
        name: "visual search drops the register",
        initial_text: TEXT,
        keys: "v\"a/c<CR>d$\"ap",
    },
    OracleCase {
        name: "visual prefix command drops the register",
        initial_text: TEXT,
        keys: "v\"azzd$\"ap",
    },
    OracleCase {
        name: "visual swapping ends drops the register",
        initial_text: TEXT,
        keys: "vl\"aod$\"ap",
    },
    OracleCase {
        name: "visual changing the selection kind drops the register",
        initial_text: TEXT,
        keys: "vl\"aVy$\"ap",
    },
    OracleCase {
        name: "visual case change drops the register",
        initial_text: TEXT,
        keys: "vl\"au0vlly$\"ap",
    },
    OracleCase {
        name: "visual replace drops the register",
        initial_text: TEXT,
        keys: "vl\"arZyy$\"ap",
    },
    OracleCase {
        name: "register before visual mode is dropped",
        initial_text: TEXT,
        keys: "\"avd$\"ap",
    },
    OracleCase {
        name: "register before gv is dropped",
        initial_text: TEXT,
        keys: "jvl<Esc>k\"agvd$\"ap",
    },
];
