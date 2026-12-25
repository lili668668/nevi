use super::OracleCase;

/// The newline ending the file is never part of a characterwise selection.
pub(super) const VISUAL_FINAL_LINE_CASES: &[OracleCase] = &[
    OracleCase {
        name: "a selection ending on the empty last line is deleted",
        initial_text: "ab\n\n\n",
        keys: "jvjd",
    },
    OracleCase {
        name: "a selection ending on the empty last line is changed",
        initial_text: "ab\n\n\n",
        keys: "jvjcQ<Esc>",
    },
    OracleCase {
        name: "a selection ending on the empty last line is yanked and put",
        initial_text: "ab\n\n\n",
        keys: "jvjy0G0p",
    },
    OracleCase {
        name: "a selection ending on the empty last line is replaced by r",
        initial_text: "ab\n\n\n",
        keys: "jvjrz",
    },
    OracleCase {
        name: "a selection ending on the empty last line is joined by J",
        initial_text: "ab\n\n\n",
        keys: "jvjJ",
    },
    OracleCase {
        name: "a selection ending on the empty last line is joined by gJ",
        initial_text: "ab\n\n\n",
        keys: "jvjgJ",
    },
    OracleCase {
        name: "a selection ending on the empty last line is toggled by ~",
        initial_text: "ab\n\n\n",
        keys: "jvj~",
    },
    OracleCase {
        name: "a selection ending on the empty last line is indented by >",
        initial_text: "ab\n\n\n",
        keys: "jvj>",
    },
    OracleCase {
        name: "a backwards selection from the empty last line is deleted",
        initial_text: "ab\n\n\n",
        keys: "jjvkd",
    },
    OracleCase {
        name: "a backwards selection from the empty last line is changed",
        initial_text: "ab\n\n\n",
        keys: "jjvkcQ<Esc>",
    },
    OracleCase {
        name: "a backwards selection from the empty last line is yanked and put",
        initial_text: "ab\n\n\n",
        keys: "jjvky0G0p",
    },
    OracleCase {
        name: "a backwards selection from the empty last line is replaced by r",
        initial_text: "ab\n\n\n",
        keys: "jjvkrz",
    },
    OracleCase {
        name: "a backwards selection from the empty last line is joined by J",
        initial_text: "ab\n\n\n",
        keys: "jjvkJ",
    },
    OracleCase {
        name: "a backwards selection from the empty last line is joined by gJ",
        initial_text: "ab\n\n\n",
        keys: "jjvkgJ",
    },
    OracleCase {
        name: "a backwards selection from the empty last line is toggled by ~",
        initial_text: "ab\n\n\n",
        keys: "jjvk~",
    },
    OracleCase {
        name: "a backwards selection from the empty last line is indented by >",
        initial_text: "ab\n\n\n",
        keys: "jjvk>",
    },
    OracleCase {
        name: "a $ selection reaching the empty last line is deleted",
        initial_text: "ab\n\n\n",
        keys: "$vjjd",
    },
    OracleCase {
        name: "a $ selection reaching the empty last line is changed",
        initial_text: "ab\n\n\n",
        keys: "$vjjcQ<Esc>",
    },
    OracleCase {
        name: "a $ selection reaching the empty last line is yanked and put",
        initial_text: "ab\n\n\n",
        keys: "$vjjy0G0p",
    },
    OracleCase {
        name: "a $ selection reaching the empty last line is replaced by r",
        initial_text: "ab\n\n\n",
        keys: "$vjjrz",
    },
    OracleCase {
        name: "a $ selection reaching the empty last line is joined by J",
        initial_text: "ab\n\n\n",
        keys: "$vjjJ",
    },
    OracleCase {
        name: "a $ selection reaching the empty last line is joined by gJ",
        initial_text: "ab\n\n\n",
        keys: "$vjjgJ",
    },
    OracleCase {
        name: "a $ selection reaching the empty last line is toggled by ~",
        initial_text: "ab\n\n\n",
        keys: "$vjj~",
    },
    OracleCase {
        name: "a $ selection reaching the empty last line is indented by >",
        initial_text: "ab\n\n\n",
        keys: "$vjj>",
    },
    OracleCase {
        name: "a G selection reaching the empty last line is deleted",
        initial_text: "abc\n\n",
        keys: "llvGd",
    },
    OracleCase {
        name: "a G selection reaching the empty last line is changed",
        initial_text: "abc\n\n",
        keys: "llvGcQ<Esc>",
    },
    OracleCase {
        name: "a G selection reaching the empty last line is yanked and put",
        initial_text: "abc\n\n",
        keys: "llvGy0G0p",
    },
    OracleCase {
        name: "a G selection reaching the empty last line is replaced by r",
        initial_text: "abc\n\n",
        keys: "llvGrz",
    },
    OracleCase {
        name: "a G selection reaching the empty last line is joined by J",
        initial_text: "abc\n\n",
        keys: "llvGJ",
    },
    OracleCase {
        name: "a G selection reaching the empty last line is joined by gJ",
        initial_text: "abc\n\n",
        keys: "llvGgJ",
    },
    OracleCase {
        name: "a G selection reaching the empty last line is toggled by ~",
        initial_text: "abc\n\n",
        keys: "llvG~",
    },
    OracleCase {
        name: "a G selection reaching the empty last line is indented by >",
        initial_text: "abc\n\n",
        keys: "llvG>",
    },
    OracleCase {
        name: "a selection from column zero to the empty last line is deleted",
        initial_text: "abc\n\n",
        keys: "vjd",
    },
    OracleCase {
        name: "a selection from column zero to the empty last line is changed",
        initial_text: "abc\n\n",
        keys: "vjcQ<Esc>",
    },
    OracleCase {
        name: "a selection from column zero to the empty last line is yanked and put",
        initial_text: "abc\n\n",
        keys: "vjy0G0p",
    },
    OracleCase {
        name: "a selection from column zero to the empty last line is replaced by r",
        initial_text: "abc\n\n",
        keys: "vjrz",
    },
    OracleCase {
        name: "a selection from column zero to the empty last line is joined by J",
        initial_text: "abc\n\n",
        keys: "vjJ",
    },
    OracleCase {
        name: "a selection from column zero to the empty last line is joined by gJ",
        initial_text: "abc\n\n",
        keys: "vjgJ",
    },
    OracleCase {
        name: "a selection from column zero to the empty last line is toggled by ~",
        initial_text: "abc\n\n",
        keys: "vj~",
    },
    OracleCase {
        name: "a selection from column zero to the empty last line is indented by >",
        initial_text: "abc\n\n",
        keys: "vj>",
    },
    OracleCase {
        name: "an indented selection ending on the empty last line is deleted",
        initial_text: "  ab\n\n\n",
        keys: "lllvjjd",
    },
    OracleCase {
        name: "an indented selection ending on the empty last line is changed",
        initial_text: "  ab\n\n\n",
        keys: "lllvjjcQ<Esc>",
    },
    OracleCase {
        name: "an indented selection ending on the empty last line is yanked and put",
        initial_text: "  ab\n\n\n",
        keys: "lllvjjy0G0p",
    },
    OracleCase {
        name: "an indented selection ending on the empty last line is replaced by r",
        initial_text: "  ab\n\n\n",
        keys: "lllvjjrz",
    },
    OracleCase {
        name: "an indented selection ending on the empty last line is joined by J",
        initial_text: "  ab\n\n\n",
        keys: "lllvjjJ",
    },
    OracleCase {
        name: "an indented selection ending on the empty last line is joined by gJ",
        initial_text: "  ab\n\n\n",
        keys: "lllvjjgJ",
    },
    OracleCase {
        name: "an indented selection ending on the empty last line is toggled by ~",
        initial_text: "  ab\n\n\n",
        keys: "lllvjj~",
    },
    OracleCase {
        name: "an indented selection ending on the empty last line is indented by >",
        initial_text: "  ab\n\n\n",
        keys: "lllvjj>",
    },
    OracleCase {
        name: "put over a selection reaching the empty last line",
        initial_text: "ab\n\n\n",
        keys: "yiwjvjp",
    },
    OracleCase {
        name: "P over a selection reaching the empty last line",
        initial_text: "abc\n\n",
        keys: "yiwllvGP",
    },
    OracleCase {
        name: "lines put over a selection reaching the empty last line",
        initial_text: "ab\n\n\n",
        keys: "yyjvjp",
    },
    OracleCase {
        name: "yank mark stops before the final newline",
        initial_text: "ab\n\n\n",
        keys: "jvjy`]x",
    },
    OracleCase {
        name: "a deletion reaching the empty last line repeats",
        initial_text: "ab\n\ncd\n\n",
        keys: "jjvjdgg.",
    },
    OracleCase {
        name: "undo restores a deletion reaching the empty last line",
        initial_text: "ab\n\n\n",
        keys: "$vjjdu",
    },
    OracleCase {
        name: "a V selection still takes the empty last line",
        initial_text: "ab\n\n\n",
        keys: "jVjd",
    },
];
