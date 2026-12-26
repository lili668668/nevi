//! Operators on screen line motions.

use super::OracleCase;

const TEXT: &str = "abcdef\n\nmnopqr\n  stuvwx\n";

const fn case(name: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text: TEXT,
        keys,
    }
}

/// Verified against real Neovim.
pub(super) const SCREEN_LINE_OPERATOR_CASES: &[OracleCase] = &[
    case("dgj takes whole lines with wrap off", "lldgj"),
    case("dgk takes whole lines", "jllcgkZ<Esc>"),
    case("a counted dgj", "lld2gj"),
    case("ygj yanks whole lines", "llygjP"),
    case("gUgj changes whole lines", "llgUgj"),
    case("dgj on an empty line", "jdgj"),
    case("a counted dg$ goes down like d$", "lld2g$"),
    case("dgm on a short line stops before the last character", "dgm"),
    case("gUgm on a short line", "llgUgm"),
];
