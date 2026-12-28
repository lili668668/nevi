use super::OracleCase;

const TEXT: &str = "one two three\nfour five six\nseven eight\nnine ten eleven\nlast one\n";
const BRACKETS: &str = "x\nf() y\n";
const BLANK: &str = "x\n\nabc\n";
const INDENTED: &str = "fn a() {\n    alpha beta\n}\n";

const fn case(name: &'static str, keys: &'static str) -> OracleCase {
    on(name, TEXT, keys)
}

const fn on(name: &'static str, initial_text: &'static str, keys: &'static str) -> OracleCase {
    OracleCase {
        name,
        initial_text,
        keys,
    }
}

/// `U` takes back the latest changes to one line (`:h U`), and which commands
/// leave which line for it.
pub(super) const UNDO_LINE_CASES: &[OracleCase] = &[
    case("U takes back all changes to a line", "xxdwA!<Esc>U"),
    case("U again brings the changes back", "xxUU"),
    case("u takes back U", "xxUu"),
    case("CTRL-R makes U again", "xxUu<C-r>"),
    case("dot does not repeat U", "xxUj."),
    case("U takes no count", "xx3U"),
    case("U goes to the line from elsewhere", "jwxGU"),
    case(
        "U puts the cursor in the column of the first change",
        "wwxwxGU",
    ),
    case("U sets curswant", "jwwxGUk"),
    case("changing another line leaves only that one", "xjxkU"),
    case("U works after u", "xxuU"),
    case("U works after g-", "xxg-U"),
    case("g- goes back over U", "xxUg-"),
    case("deleting a line leaves U nothing", "xjddkU"),
    case("opening a line leaves U nothing", "xox<Esc>kU"),
    case("breaking a line leaves U nothing", "xwr<CR>kU"),
    case("joining lines keeps what U had", "jxkJU"),
    case("an operator over several lines keeps what U had", "xj>jU"),
    case("U after dw on the same line", "jdwdwGU"),
    case("U after cc on one line", "jxccnew<Esc>ggU"),
    case("U after a change of one line by S", "jwxVcnew<Esc>ggU"),
    case("U after a linewise put", "xjyyjpggU"),
    case(
        "U after :s takes the first line it changed",
        "xj:%s/e/E/<CR>ggU",
    ),
    case("U after :s that breaks a line", "xj:s/ /\\r/<CR>ggU"),
    case("U after :move", "x:3m0<CR>U"),
    case("U after :delete", "xj:4d<CR>ggU"),
    case("U after :sort", "x:%sort<CR>U"),
    case("U after typing a line break", "jwxA<CR>new<Esc>U"),
    case(
        "U after typing on two lines with the arrows",
        "iab<Down>cd<Esc>ggU",
    ),
    case("CTRL-U saves the line again", "ji<CR><C-u>z<Esc>GU"),
    case("CTRL-W saves the line again", "jA<CR>ab cd<C-w>z<Esc>U"),
    case(
        "dot types CTRL-U without saving again",
        "A<CR>ab<C-u>cd<Esc>G.ggU",
    ),
    case("U after r on several characters", "j3rzGU"),
    case("U after CTRL-A without a number", "jx<C-a>GU"),
    case("U after x on an empty line", "jxGo<Esc>xggU"),
    on("an empty change saves the line", BRACKETS, "xj0ci(<Esc>ggU"),
    on("an empty delete saves the line", BRACKETS, "xj0di(ggU"),
    on(
        "deleting nothing on an empty line saves none",
        BLANK,
        "xjdiwggU",
    ),
    on("changing an empty line saves it", BLANK, "xjciw<Esc>ggU"),
    case(
        "a put over a block saves its top line",
        "yljll<C-v>jjlpgg$U",
    ),
    case("U after a block delete of one line", "jx<C-v>lldGU"),
    case(
        "U after a block change of several lines",
        "xjll<C-v>jcZZ<Esc>ggU",
    ),
    case("U after a block insert", "xjll<C-v>jIZZ<Esc>ggU"),
    on("= keeps what U had", INDENTED, "xj<lt><lt>==ggU"),
    case("U keeps the change marks", "wxjyyU`[iZ<Esc>"),
    case("U sets the last change mark", "wxjjU`.iZ<Esc>"),
    case("U keeps the previous context mark", "jwxGU''iZ<Esc>"),
    case("U in a closed fold leaves it closed", "jxggzfjGU"),
    case("U in Visual mode is still the case operator", "xvllU"),
    case("gUU is still the case operator", "xgUU"),
    case("dU is not a command", "xdUx"),
    case("U from a macro", "xqqUq@q"),
];
