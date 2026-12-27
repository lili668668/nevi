use super::OracleCase;

/// The kind `go`, `zj` and `zk` take from the motion or operator before them.
pub(super) const MOTION_KIND_CASES: &[OracleCase] = &[
    OracleCase {
        name: "go after a linewise motion deletes whole lines",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jdgo",
    },
    OracleCase {
        name: "go after a characterwise motion deletes characters",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jldgo",
    },
    OracleCase {
        name: "go keeps the linewise kind of a motion that could not move",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jjkdgo",
    },
    OracleCase {
        name: "go takes the linewise kind of G and a counted gg",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "Ggg2jdgo",
    },
    OracleCase {
        name: "go after H M L and a percentage is linewise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "40%dgo",
    },
    OracleCase {
        name: "go after a motion to the first non-blank of the next line is linewise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "+dgo",
    },
    OracleCase {
        name: "go after gj without wrap is linewise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "gjdgo",
    },
    OracleCase {
        name: "go after a percentage jump to a matching bracket is characterwise",
        initial_text: "a (b)\n(c) d\n",
        keys: "j%dgo",
    },
    OracleCase {
        name: "go after a search with a line offset is linewise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "/delta/+0<CR>dgo",
    },
    OracleCase {
        name: "go after a search that failed is characterwise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "j/nothing<CR>dgo",
    },
    OracleCase {
        name: "go after a search prompt left with escape keeps the kind",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "j/eta<Esc>dgo",
    },
    OracleCase {
        name: "go after a star search is characterwise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "j*dgo",
    },
    OracleCase {
        name: "go after a mark line jump is linewise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jwmaj'adgo",
    },
    OracleCase {
        name: "go after an exact mark jump is characterwise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jwmaj`adgo",
    },
    OracleCase {
        name: "go after a jump to an unset mark line keeps the kind",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "j'qdgo",
    },
    OracleCase {
        name: "typing in insert mode keeps the kind go takes",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jix<Esc>dgo",
    },
    OracleCase {
        name: "undo keeps the kind go takes",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jix<Esc>udgo",
    },
    OracleCase {
        name: "put tilde join and replace keep the kind go takes",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jrqdgo",
    },
    OracleCase {
        name: "a colon command keeps the kind go takes",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "j:3<CR>dgo",
    },
    OracleCase {
        name: "a normal command does not pass its motions on to go",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jl:normal j<CR>dgo",
    },
    OracleCase {
        name: "a recorded and played motion passes its kind to go",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "qqlqj@qdgo",
    },
    OracleCase {
        name: "go after a yank of lines is linewise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jyydgo",
    },
    OracleCase {
        name: "go after a delete of a paragraph is linewise",
        initial_text: "a\nb\n\nc\nd\n",
        keys: "jyapdgo",
    },
    OracleCase {
        name: "go after a word yank is characterwise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jyiwdgo",
    },
    OracleCase {
        name: "go after x is characterwise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jxdgo",
    },
    OracleCase {
        name: "go after S is linewise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jjllSq<Esc>dgo",
    },
    OracleCase {
        name: "a delete that takes whole lines by being blank around is linewise for go",
        initial_text: "a  \n  b\n  c d\ne f\n",
        keys: "ld2ejdgo",
    },
    OracleCase {
        name: "go after a mark jump followed by a bracket command is characterwise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "j]sdgo",
    },
    OracleCase {
        name: "go after a linewise visual operator is linewise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jjllVpdgo",
    },
    OracleCase {
        name: "go after a characterwise visual operator is characterwise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jjllvj~dgo",
    },
    OracleCase {
        name: "go after the linewise delete of a characterwise selection is linewise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jllvjXdgo",
    },
    OracleCase {
        name: "go after a colon typed on a selection is characterwise",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jllvj:<Esc>dgo",
    },
    OracleCase {
        name: "go after a motion inside visual mode takes its kind",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "llvj<Esc>dgo",
    },
    OracleCase {
        name: "go after a block delete takes the same columns",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jll<C-v>lddgo",
    },
    OracleCase {
        name: "go after a block delete out to the line ends runs to the ends",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jll<C-v>$ydgo",
    },
    OracleCase {
        name: "yank with go after a block takes the columns and leaves the cursor at the start",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jll<C-v>lyy6gop",
    },
    OracleCase {
        name: "shift with go after a block starts at the same column",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jll<C-v>ly>go",
    },
    OracleCase {
        name: "case change with go after a block changes the block",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jll<C-v>lygU7go",
    },
    OracleCase {
        name: "an operator that takes lines keeps the block go takes",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jll<C-v>lygc30godgo",
    },
    OracleCase {
        name: "a motion after a block operator ends the block go takes",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jll<C-v>ldjjdgo",
    },
    OracleCase {
        name: "a count gives go the byte and keeps the kind",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "j3dgo",
    },
    OracleCase {
        name: "dot repeats go with the kind of the moment",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jjjdgojl.",
    },
    OracleCase {
        name: "dot repeats a characterwise go as linewise after a linewise motion",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jlldgojj.",
    },
    OracleCase {
        name: "forced charwise go after a linewise motion is exclusive",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jjlldvgo",
    },
    OracleCase {
        name: "forced charwise go after a block is exclusive",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jll<C-v>lydvgo",
    },
    OracleCase {
        name: "forced linewise go wins over the characterwise kind",
        initial_text: "alpha beta\n  gamma delta\nepsilon zeta\neta theta\niota kappa\n",
        keys: "jlldVgo",
    },
    OracleCase {
        name: "zj after a characterwise motion is characterwise",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjggllldzj",
    },
    OracleCase {
        name: "zj after a linewise motion is linewise",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjgglljjdzk",
    },
    OracleCase {
        name: "zj takes the inclusive kind of e and deletes the closed fold",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjggedzj",
    },
    OracleCase {
        name: "zj after a delete to column zero is inclusive",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjggllldzj.",
    },
    OracleCase {
        name: "zj after go is exclusive",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjggegodzj",
    },
    OracleCase {
        name: "zj after a visual yank is inclusive",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjggvlydzj",
    },
    OracleCase {
        name: "zj after x at the end of a line is inclusive",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjgg$xdzj",
    },
    OracleCase {
        name: "zj after h is exclusive",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjggehdzj",
    },
    OracleCase {
        name: "forced charwise zj after an inclusive motion is exclusive",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjggedvzj",
    },
    OracleCase {
        name: "forced charwise zj after a linewise motion is exclusive",
        initial_text: "one one\ntwo two\n  three three\nfour four\nfive five\nsix six\n",
        keys: "jzfjggjdvzj",
    },
];
