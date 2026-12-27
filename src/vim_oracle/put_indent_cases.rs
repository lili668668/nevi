use super::OracleCase;

const YANKED_ACROSS_A_TAB_LINE: &str = "x\n\t\n        abc def\n  ghi\n";
const TABS_BELOW_SPACES: &str = "      here\n\ta\n\t\tb\n";

/// `]p`, `[p` and their kind over lines whose indent holds tabs.
pub(super) const PUT_INDENT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "]p of text over a line break keeps the tab of the put line",
        initial_text: YANKED_ACROSS_A_TAB_LINE,
        keys: "ggvjyjjw]p",
    },
    OracleCase {
        name: "[p of text over a line break keeps the tab of the put line",
        initial_text: YANKED_ACROSS_A_TAB_LINE,
        keys: "ggvjyjjw[p",
    },
    OracleCase {
        name: "]p grows lines indented with tabs",
        initial_text: "        here\n\ta\n\t\tb\n",
        keys: "jVjyk]p",
    },
    OracleCase {
        name: "]p shrinks lines indented with tabs",
        initial_text: "  here\n\ta\n\t\tb\n",
        keys: "jVjyk]p",
    },
    OracleCase {
        name: "]p shrinks an indent to nothing and keeps the tab of a deeper one",
        initial_text: "here\n\ta\n\t\tb\n    c\n",
        keys: "jV2jygg]p",
    },
    OracleCase {
        name: "[P keeps tabs",
        initial_text: TABS_BELOW_SPACES,
        keys: "jVjyk[P",
    },
    OracleCase {
        name: "]P with a count keeps tabs and dot repeats it",
        initial_text: TABS_BELOW_SPACES,
        keys: "jVjyk2]P.",
    },
    OracleCase {
        name: "]p keeps the tabs of a line of blanks",
        initial_text: "      here\n\ta\n\t\n\tb\n",
        keys: "jV2jygg]p",
    },
    OracleCase {
        name: "]p keeps a tab behind spaces",
        initial_text: "          here\n  \ta\n",
        keys: "jyyk]p",
    },
    OracleCase {
        name: "]p onto the same width leaves the tab",
        initial_text: "    here\n\ta\n",
        keys: "jyyk]p",
    },
    OracleCase {
        name: "undo and redo of ]p with tabs",
        initial_text: "      here\n\ta\n",
        keys: "jyyk]pu<C-r>",
    },
    OracleCase {
        name: "Visual ]p over a line keeps the tab",
        initial_text: "        here\n\ta\nthere\n",
        keys: "jyyjV]p",
    },
    OracleCase {
        name: "Visual ]p of text over a line break keeps the tab",
        initial_text: YANKED_ACROSS_A_TAB_LINE,
        keys: "ggvjyjjwvl]p",
    },
    OracleCase {
        name: "]p of several characterwise lines keeps their tabs",
        initial_text: "a\n\tb\n\t\tc\n          dest here\n",
        keys: "vjj$yGw]p",
    },
];
