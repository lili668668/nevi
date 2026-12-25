use super::OracleCase;

/// `{count}.`, verified against real Neovim: the new count replaces every
/// count of the change, while digits that are register names, targets or typed
/// text stay.
pub(super) const DOT_COUNT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "a count before the dot replaces the count after the operator",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "d2l3.",
    },
    OracleCase {
        name: "a count before the dot replaces both counts of the change",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "2d2l3.",
    },
    OracleCase {
        name: "the new count is remembered for the next dot",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "d2l3..",
    },
    OracleCase {
        name: "one as a new count repeats a counted motion once",
        initial_text: "one two three four five six seven eight\n",
        keys: "d2w1.",
    },
    OracleCase {
        name: "a new count for a percent jump names another place in the file",
        initial_text: "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n",
        keys: "d40%2.",
    },
    OracleCase {
        name: "a new count keeps the register of the change",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "\"ad2l3.\"ap",
    },
    OracleCase {
        name: "a register digit is not a count",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "yl\"0p2.",
    },
    OracleCase {
        name: "a new count keeps an f target",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "d2fc3.",
    },
    OracleCase {
        name: "a digit as f target is not a count",
        initial_text: "12345 3 3 3 3 3\n",
        keys: "d2f33.",
    },
    OracleCase {
        name: "a new count keeps a t target",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "d2tx.",
    },
    OracleCase {
        name: "a digit typed after r is not a count",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "r33.",
    },
    OracleCase {
        name: "a new count replaces the count of r",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "3rX2.",
    },
    OracleCase {
        name: "a new count replaces the count of cw and keeps the typed text",
        initial_text: "one two three four five six seven eight\n",
        keys: "2cwX<Esc>3.",
    },
    OracleCase {
        name: "a new count replaces the count after c",
        initial_text: "abcdefghijklmnop\n",
        keys: "c2l34<Esc>w3.",
    },
    OracleCase {
        name: "a new count replaces the count after gU",
        initial_text: "one two three four five six seven eight\n",
        keys: "gU2w03.",
    },
    OracleCase {
        name: "a new count replaces the count after gc",
        initial_text: "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n",
        keys: "gc2j3j1.",
    },
    OracleCase {
        name: "a new count replaces the count of an around word object",
        initial_text: "one two three four five six seven eight\n",
        keys: "d2aw2.",
    },
    OracleCase {
        name: "a new count replaces the count of an inner bracket object",
        initial_text: "x (a (b (c (d) c) b) a) y\n",
        keys: "fcd2i(2.",
    },
    OracleCase {
        name: "a new count replaces the count of a doubled shift",
        initial_text: "a\nb\nc\nd\n",
        keys: "2>>2j3.",
    },
    OracleCase {
        name: "a new count replaces the count after shift",
        initial_text: "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n",
        keys: ">2j3j1.",
    },
    OracleCase {
        name: "a new count replaces the count of an insert",
        initial_text: "xy\n",
        keys: "2iab<Esc>3.",
    },
    OracleCase {
        name: "a count with a digit deleted from it is replaced",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "d3<Del>2l4.",
    },
    OracleCase {
        name: "a new count replaces counts on both sides of a linewise delete",
        initial_text: "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n",
        keys: "2d3j1.",
    },
    OracleCase {
        name: "a new count replaces the count of control a",
        initial_text: "x 10\n",
        keys: "2<C-a>3.",
    },
    OracleCase {
        name: "a new count replaces the count of a change replayed by a macro",
        initial_text: "abcdefghijklmnopqrstuvwxyz\n",
        keys: "qqd2lq@q3.",
    },
];
