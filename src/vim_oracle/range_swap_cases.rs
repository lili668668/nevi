use super::OracleCase;

/// `Backwards range given, OK to swap (y/n)?`, and where Vim fails with E493
/// instead.
pub(super) const RANGE_SWAP_CASES: &[OracleCase] = &[
    OracleCase {
        name: "y swaps a backwards range and runs the command",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1d<CR>y",
    },
    OracleCase {
        name: "n gives up a backwards range",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1d<CR>njix<Esc>",
    },
    OracleCase {
        name: "the swap question ignores other keys until y",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1d<CR>xY <CR>qyx",
    },
    OracleCase {
        name: "escape gives up a backwards range",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1d<CR><Esc>x",
    },
    OracleCase {
        name: "ctrl c gives up a backwards range",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1d<CR><C-c>x",
    },
    OracleCase {
        name: "a swapped delete undoes in one step",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1d<CR>yu",
    },
    OracleCase {
        name: "a swapped yank is put back",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1y<CR>yGp",
    },
    OracleCase {
        name: "a swapped substitute changes the lines",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1s/./Z/<CR>y",
    },
    OracleCase {
        name: "a swapped join",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1j<CR>y",
    },
    OracleCase {
        name: "a swapped move",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1m$<CR>y",
    },
    OracleCase {
        name: "a swapped copy",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1t$<CR>y",
    },
    OracleCase {
        name: "a swapped normal command runs on each line",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1normal Ax<CR>y",
    },
    OracleCase {
        name: "a swapped global command",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1v/a/d<CR>y",
    },
    OracleCase {
        name: "a swapped sort",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1sort!<CR>y",
    },
    OracleCase {
        name: "a swapped fold",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1fold<CR>y",
    },
    OracleCase {
        name: "a swapped count takes lines from the end of the range",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1d 2<CR>y",
    },
    OracleCase {
        name: "a range from the last line back to the first",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":$,1d<CR>y",
    },
    OracleCase {
        name: "a backwards range between marks",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "ma2jmb:'b,'ad<CR>y",
    },
    OracleCase {
        name: "a backwards range after a semicolon",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3;1d<CR>y",
    },
    OracleCase {
        name: "a refused swap keeps the cursor a semicolon moved",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3;1d<CR>njx",
    },
    OracleCase {
        name: "the command after a bar runs after the swap",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1d|2d<CR>y",
    },
    OracleCase {
        name: "a refused swap drops the commands after a bar",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1d|5d<CR>nx",
    },
    OracleCase {
        name: "a command after a bar asks about its own range",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":2d|3,1d<CR>y",
    },
    OracleCase {
        name: "a bare backwards range goes to its second line",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "G:4,2<CR>x",
    },
    OracleCase {
        name: "a bare backwards range before a bar runs nothing",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":5,4|2d<CR>",
    },
    OracleCase {
        name: "a macro answers the swap question itself",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "qq:3,1d<CR>yqu@q",
    },
    OracleCase {
        name: "a macro records the answer",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "qa:3,1d<CR>yq\"ap",
    },
    OracleCase {
        name: "normal answers the swap question with its own keys",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":normal :3,1d<C-v><CR>y<CR>x",
    },
    OracleCase {
        name: "normal gives an unanswered swap question an escape",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":normal :3,1d<C-v><CR><CR>x",
    },
    OracleCase {
        name: "the last command line asks again",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: "jjj:3,1d<CR>n@:y",
    },
    OracleCase {
        name: "a global command fails a backwards range without asking",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":g/a1/3,1d<CR>x",
    },
    OracleCase {
        name: "normal inside a global command does not ask either",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":g/a1/normal :3,1d<C-v><CR>y<CR>x",
    },
    OracleCase {
        name: "an unknown command with a backwards range does not ask",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1badcmd<CR>x",
    },
    OracleCase {
        name: "a command without a range does not ask about one",
        initial_text: "a1\nb2\nc3\nd4\ne5\nf6\n",
        keys: ":3,1set<CR>x",
    },
];
