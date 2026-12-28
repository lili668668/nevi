use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crate::terminal::handle_key;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

mod autoindent_cases;
mod automatic_mark_cases;
mod block_insert_cases;
mod block_register_cases;
mod case_operator_cases;
mod char_argument_cases;
mod character_key_cases;
mod cluster_cases;
mod comment_cases;
mod comment_object_cases;
mod cursor_key_cases;
mod dot_count_cases;
mod dot_undo_cases;
mod editing_cases;
mod ex_range_cases;
mod file_format_cases;
mod filter_cases;
mod fold_command_cases;
mod fold_edge_cases;
mod fold_edit_cases;
mod fold_ex_cases;
mod fold_motion_cases;
mod fold_operator_cases;
mod forced_motion_cases;
mod increment_cases;
mod indent_cases;
mod insert_entry_cases;
mod insert_key_cases;
mod join_cases;
mod jump_cases;
mod kept_column_cases;
mod line_command_cases;
mod linewise_cases;
mod mapping_cases;
mod mark_adjust_cases;
mod mark_cases;
mod motion_boundary_cases;
mod motion_kind_cases;
mod neovim_process;
mod number_cases;
mod one_command_cases;
mod open_line_cases;
mod playback_cases;
mod put_indent_cases;
mod range_swap_cases;
mod read_only_register_cases;
mod reflow_cases;
mod register_play_cases;
mod replace_cases;
mod replace_key_cases;
mod replace_mode_cases;
mod screen_column_cases;
mod screen_line_operator_cases;
mod search_cases;
mod search_command_cases;
mod search_pattern_cases;
mod select_mode_cases;
mod side_scroll_cases;
mod substitute_cases;
mod text_object_cases;
mod undo_cursor_cases;
mod undo_line_cases;
mod undo_time_cases;
mod viewport_cases;
mod visual_cases;
mod visual_count_cases;
mod visual_final_line_cases;
mod visual_insert_cases;
mod visual_key_cases;
mod visual_prefix_cases;
mod visual_put_cases;
mod visual_register_cases;
mod visual_repeat_cases;

use autoindent_cases::AUTOINDENT_CASES;
use automatic_mark_cases::AUTOMATIC_MARK_CASES;
use block_insert_cases::BLOCK_INSERT_CASES;
use block_register_cases::BLOCK_REGISTER_CASES;
use case_operator_cases::CASE_OPERATOR_CASES;
use char_argument_cases::CHAR_ARGUMENT_CASES;
use character_key_cases::CHARACTER_KEY_CASES;
use cluster_cases::CLUSTER_CASES;
use comment_cases::COMMENT_CASES;
use comment_object_cases::COMMENT_OBJECT_CASES;
use cursor_key_cases::CURSOR_KEY_CASES;
use dot_count_cases::DOT_COUNT_CASES;
use dot_undo_cases::DOT_UNDO_CASES;
use editing_cases::EDITING_CASES;
use ex_range_cases::EX_RANGE_CASES;
use file_format_cases::FILE_FORMAT_CASES;
use filter_cases::FILTER_CASES;
use fold_command_cases::{FOLD_CREATE_CASES, FOLD_OPEN_CASES, FOLD_VISUAL_CASES};
use fold_edge_cases::{FOLD_COLUMN_CASES, FOLD_EDGE_CASES};
use fold_edit_cases::{
    FOLD_EDIT_CLOSED_CASES, FOLD_EDIT_NESTED_CASES, FOLD_EDIT_OPEN_CASES, FOLD_SPLIT_CASES,
};
use fold_ex_cases::{FOLD_COMMAND_CASES, FOLD_DO_CASES, FOLD_RANGE_CASES};
use fold_motion_cases::{
    FOLD_MOTION_CASES, FOLD_PARAGRAPH_CASES, FOLD_SCROLL_CASES, FOLD_STEP_CASES,
};
use fold_operator_cases::{
    FOLD_INSERT_CASES, FOLD_OPERATOR_CASES, FOLD_PUT_CASES, FOLD_SELECTION_CASES,
};
use forced_motion_cases::FORCED_MOTION_CASES;
use increment_cases::INCREMENT_CASES;
use indent_cases::INDENT_CASES;
use insert_entry_cases::INSERT_ENTRY_CASES;
use insert_key_cases::INSERT_KEY_CASES;
use join_cases::JOIN_CASES;
use jump_cases::JUMP_CASES;
use kept_column_cases::KEPT_COLUMN_CASES;
use line_command_cases::LINE_COMMAND_CASES;
use linewise_cases::LINEWISE_CASES;
use mapping_cases::{MAPPING_CASES, MappingKind, OracleMapping};
use mark_adjust_cases::MARK_ADJUST_CASES;
use mark_cases::MARK_CASES;
use motion_boundary_cases::MOTION_BOUNDARY_CASES;
use motion_kind_cases::MOTION_KIND_CASES;
pub(crate) use neovim_process::run_neovim;
use number_cases::NUMBER_CASES;
use one_command_cases::ONE_COMMAND_CASES;
use open_line_cases::OPEN_LINE_CASES;
use playback_cases::PLAYBACK_CASES;
use put_indent_cases::PUT_INDENT_CASES;
use range_swap_cases::RANGE_SWAP_CASES;
use read_only_register_cases::READ_ONLY_REGISTER_CASES;
use reflow_cases::REFLOW_CASES;
use register_play_cases::REGISTER_PLAY_CASES;
use replace_cases::REPLACE_CASES;
use replace_key_cases::REPLACE_KEY_CASES;
use replace_mode_cases::REPLACE_MODE_CASES;
use screen_column_cases::SCREEN_COLUMN_CASES;
use screen_line_operator_cases::SCREEN_LINE_OPERATOR_CASES;
use search_cases::SEARCH_CASES;
use search_command_cases::SEARCH_COMMAND_CASES;
use search_pattern_cases::SEARCH_PATTERN_CASES;
use select_mode_cases::SELECT_MODE_CASES;
use side_scroll_cases::SIDE_SCROLL_CASES;
use substitute_cases::SUBSTITUTE_CASES;
use text_object_cases::TEXT_OBJECT_CASES;
use undo_cursor_cases::UNDO_CURSOR_CASES;
use undo_line_cases::UNDO_LINE_CASES;
use undo_time_cases::UNDO_TIME_CASES;
use viewport_cases::VIEWPORT_CASES;
use visual_cases::VISUAL_CASES;
use visual_count_cases::VISUAL_COUNT_CASES;
use visual_final_line_cases::VISUAL_FINAL_LINE_CASES;
use visual_insert_cases::VISUAL_INSERT_CASES;
use visual_key_cases::VISUAL_KEY_CASES;
use visual_prefix_cases::VISUAL_PREFIX_CASES;
use visual_put_cases::VISUAL_PUT_CASES;
use visual_register_cases::VISUAL_REGISTER_CASES;
use visual_repeat_cases::VISUAL_REPEAT_CASES;

#[derive(Debug, Clone, Copy)]
struct OracleCase {
    name: &'static str,
    initial_text: &'static str,
    keys: &'static str,
}

#[derive(Debug, Clone, Copy)]
struct OracleCategory {
    name: &'static str,
    cases: &'static [OracleCase],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EditorSnapshot {
    /// The fold level of every line and the closed folds, empty without folds.
    folds: String,
    lines: Vec<String>,
    cursor_line: usize,
    cursor_col: usize,
    viewport_top: usize,
    mode: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OracleComparison {
    passed: bool,
    report: String,
}

const ORACLE_TERM_WIDTH: u16 = 80;
const ORACLE_TERM_HEIGHT: u16 = 24;
const ORACLE_SHORT_TERM_HEIGHT: u16 = 12;
const ORACLE_SMALL_TERM_HEIGHTS: &[u16] = &[4, 5, 6];
const ORACLE_SCROLL_OFF: usize = 8;

const SCREEN_POSITION_TEXT: &str = concat!(
    "line 001\n",
    "line 002\n",
    "line 003\n",
    "line 004\n",
    "line 005\n",
    "line 006\n",
    "line 007\n",
    "line 008\n",
    "line 009\n",
    "line 010\n",
    "line 011\n",
    "line 012\n",
    "line 013\n",
    "line 014\n",
    "line 015\n",
    "line 016\n",
    "line 017\n",
    "line 018\n",
    "line 019\n",
    "line 020\n",
    "line 021\n",
    "line 022\n",
    "line 023\n",
    "line 024\n",
    "line 025\n",
    "line 026\n",
    "line 027\n",
    "line 028\n",
    "line 029\n",
    "line 030\n",
    "line 031\n",
    "line 032\n",
    "line 033\n",
    "line 034\n",
    "line 035\n",
    "line 036\n",
    "line 037\n",
    "line 038\n",
    "line 039\n",
    "line 040\n",
    "line 041\n",
    "line 042\n",
    "line 043\n",
    "line 044\n",
    "line 045\n",
    "line 046\n",
    "line 047\n",
    "line 048\n",
    "line 049\n",
    "line 050\n",
    "line 051\n",
    "line 052\n",
    "line 053\n",
    "line 054\n",
    "line 055\n",
    "line 056\n",
    "line 057\n",
    "line 058\n",
    "line 059\n",
    "line 060\n",
    "line 061\n",
    "line 062\n",
    "line 063\n",
    "line 064\n",
    "line 065\n",
    "line 066\n",
    "line 067\n",
    "line 068\n",
    "line 069\n",
    "line 070\n",
    "line 071\n",
    "line 072\n",
    "line 073\n",
    "line 074\n",
    "line 075\n",
    "line 076\n",
    "line 077\n",
    "line 078\n",
    "line 079\n",
    "line 080\n",
    "line 081\n",
    "line 082\n",
    "line 083\n",
    "line 084\n",
    "line 085\n",
    "line 086\n",
    "line 087\n",
    "line 088\n",
    "line 089\n",
    "line 090\n",
    "line 091\n",
    "line 092\n",
    "line 093\n",
    "line 094\n",
    "line 095\n",
    "line 096\n",
    "line 097\n",
    "line 098\n",
    "line 099\n",
    "line 100\n",
);

const MOTION_CASES: &[OracleCase] = &[
    OracleCase {
        name: "underscore moves to the first nonblank",
        initial_text: "    abc\nsecond\n",
        keys: "$_",
    },
    OracleCase {
        name: "counted underscore moves down count minus one lines",
        initial_text: "alpha\n  beta\n\t  gamma\n",
        keys: "3_",
    },
    OracleCase {
        name: "counted underscore clamps at the last line",
        initial_text: "alpha\n  beta\n\t  gamma\n",
        keys: "9_",
    },
    OracleCase {
        name: "counted underscore on the last line stays put",
        initial_text: "alpha\n   omega\n",
        keys: "G$2_",
    },
    OracleCase {
        name: "underscore stops on the last blank of a whitespace-only line",
        initial_text: "alpha\n \t \nomega\n",
        keys: "2_",
    },
    OracleCase {
        name: "move right",
        initial_text: "abc\n",
        keys: "l",
    },
    OracleCase {
        name: "move left",
        initial_text: "abc\n",
        keys: "llh",
    },
    OracleCase {
        name: "move down",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "j",
    },
    OracleCase {
        name: "move up",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "jjk",
    },
    OracleCase {
        name: "word forward",
        initial_text: "alpha beta gamma\n",
        keys: "w",
    },
    // Vim stops on the buffer's last character when there is no next word;
    // this used to snap to column 0 of the last line.
    OracleCase {
        name: "word forward at last word of buffer",
        initial_text: "alpha beta\n",
        keys: "ww",
    },
    OracleCase {
        name: "big word forward at last word of buffer",
        initial_text: "alpha beta\n",
        keys: "WW",
    },
    OracleCase {
        name: "big word forward",
        initial_text: "alpha.beta gamma\n",
        keys: "W",
    },
    OracleCase {
        name: "word backward",
        initial_text: "alpha beta gamma\n",
        keys: "wwb",
    },
    OracleCase {
        name: "big word backward",
        initial_text: "alpha.beta gamma.delta omega\n",
        keys: "WWB",
    },
    OracleCase {
        name: "word end",
        initial_text: "alpha beta\n",
        keys: "e",
    },
    OracleCase {
        name: "big word end",
        initial_text: "alpha.beta gamma\n",
        keys: "E",
    },
    OracleCase {
        name: "previous word end",
        initial_text: "alpha beta gamma\n",
        keys: "wwge",
    },
    OracleCase {
        name: "previous big word end",
        initial_text: "alpha.beta gamma.delta omega\n",
        keys: "WWgE",
    },
    OracleCase {
        name: "line start",
        initial_text: "alpha beta\n",
        keys: "$0",
    },
    OracleCase {
        name: "line end",
        initial_text: "alpha beta\n",
        keys: "$",
    },
    OracleCase {
        name: "first nonblank",
        initial_text: "  alpha\n",
        keys: "$^",
    },
    OracleCase {
        name: "find char forward",
        initial_text: "abcade\n",
        keys: "fa",
    },
    OracleCase {
        name: "find char backward",
        initial_text: "abcade\n",
        keys: "$Fa",
    },
    OracleCase {
        name: "till char forward",
        initial_text: "abcade\n",
        keys: "ta",
    },
    OracleCase {
        name: "till char backward",
        initial_text: "abcade\n",
        keys: "$Ta",
    },
    OracleCase {
        name: "repeat find char",
        initial_text: "abcabcabc\n",
        keys: "fa;",
    },
    OracleCase {
        name: "reverse repeat find char",
        initial_text: "abcabcabc\n",
        keys: "fa;,",
    },
    OracleCase {
        name: "semicolon after t moves past the adjacent target",
        initial_text: "one a two a three a end\n",
        keys: "ta;",
    },
    OracleCase {
        name: "counted semicolon after t counts the adjacent target",
        initial_text: "one a two a three a end\n",
        keys: "ta2;",
    },
    OracleCase {
        name: "semicolon after T moves past the adjacent target",
        initial_text: "one a two a three a end\n",
        keys: "$Ta;",
    },
    OracleCase {
        name: "counted semicolon after T counts the adjacent target",
        initial_text: "one a two a three a end\n",
        keys: "$Ta2;",
    },
    OracleCase {
        name: "comma after t moves past the adjacent target",
        initial_text: "xayazaw\n",
        keys: "3lta,",
    },
    OracleCase {
        name: "comma after T moves past the adjacent target",
        initial_text: "xayazaw\n",
        keys: "2faTa,",
    },
    OracleCase {
        name: "delete repeat after t",
        initial_text: "one a two a three a end\n",
        keys: "tad;",
    },
    OracleCase {
        name: "delete repeat after T",
        initial_text: "one a two a three a end\n",
        keys: "$Tad;",
    },
    OracleCase {
        name: "change repeat after t",
        initial_text: "one a two a three a end\n",
        keys: "tac;X<Esc>",
    },
    OracleCase {
        name: "yank repeat after t",
        initial_text: "one a two a three a end\n",
        keys: "tay;$p",
    },
    OracleCase {
        name: "delete counted repeat after t",
        initial_text: "one a two a three a end\n",
        keys: "tad2;",
    },
    OracleCase {
        name: "counted delete repeat after t",
        initial_text: "one a two a three a end\n",
        keys: "ta2d;",
    },
    OracleCase {
        name: "delete reverse repeat after t",
        initial_text: "xayazaw\n",
        keys: "3ltad,",
    },
    OracleCase {
        name: "delete reverse repeat after T",
        initial_text: "xayazaw\n",
        keys: "2faTad,",
    },
    OracleCase {
        name: "uppercase repeat after t",
        initial_text: "one a two a three a end\n",
        keys: "tagU;",
    },
    OracleCase {
        name: "delete repeat after t with only the adjacent target fails",
        initial_text: "abc\n",
        keys: "tbd;x",
    },
    OracleCase {
        name: "dot repeats a delete repeat after t",
        initial_text: "one a two a three a end\n",
        keys: "tad;.",
    },
    OracleCase {
        name: "delete till a later target",
        initial_text: "abcde\n",
        keys: "dtd",
    },
    OracleCase {
        name: "delete till backward a later target",
        initial_text: "abcde\n",
        keys: "$dTb",
    },
    OracleCase {
        name: "delete till the next character",
        initial_text: "abc\n",
        keys: "dtb$p",
    },
    OracleCase {
        name: "change till the next character",
        initial_text: "abc\n",
        keys: "ctbX<Esc>",
    },
    OracleCase {
        name: "yank till the next character",
        initial_text: "abc\n",
        keys: "ytbP",
    },
    OracleCase {
        name: "uppercase till the next character",
        initial_text: "abc\n",
        keys: "gUtb",
    },
    OracleCase {
        name: "lowercase till the next character",
        initial_text: "ABC\n",
        keys: "gutB",
    },
    OracleCase {
        name: "uppercase find a later target",
        initial_text: "abc\n",
        keys: "gUfb",
    },
    OracleCase {
        name: "uppercase find backward",
        initial_text: "abc\n",
        keys: "$gUFb",
    },
    OracleCase {
        name: "toggle case till the next character",
        initial_text: "abc\n",
        keys: "g~tb",
    },
    OracleCase {
        name: "till the next character stays put",
        initial_text: "abc\n",
        keys: "tbx",
    },
    OracleCase {
        name: "counted delete till counts the adjacent target",
        initial_text: "abbc\n",
        keys: "d2tb",
    },
    OracleCase {
        name: "dot repeats a delete till the next character",
        initial_text: "aaaa\n",
        keys: "dta..",
    },
    OracleCase {
        name: "macro repeats a delete till the next character",
        initial_text: "aaaa\n",
        keys: "qqdtaq@q",
    },
    OracleCase {
        name: "insert ctrl-o deletes till the next character",
        initial_text: "abc\n",
        keys: "i<C-o>dtb<Esc>",
    },
    OracleCase {
        name: "delete till backward right after the target keeps the text",
        initial_text: "abc\n",
        keys: "yl$dTbp",
    },
    OracleCase {
        name: "change till backward right after the target only inserts",
        initial_text: "abc\n",
        keys: "llcTbX<Esc>",
    },
    OracleCase {
        name: "yank till backward right after the target yanks nothing",
        initial_text: "abc\n",
        keys: "yl$yTbp",
    },
    OracleCase {
        name: "uppercase till backward right after the target keeps the text",
        initial_text: "abc\n",
        keys: "llgUTb",
    },
    OracleCase {
        name: "delete till a missing target does nothing",
        initial_text: "abc\n",
        keys: "dtzx",
    },
    OracleCase {
        name: "change till a missing target stays in normal mode",
        initial_text: "abc\n",
        keys: "ctzx",
    },
    OracleCase {
        name: "yank till a missing target keeps the register",
        initial_text: "abc\n",
        keys: "ylytz$p",
    },
    OracleCase {
        name: "delete till backward a missing target does nothing",
        initial_text: "abc\n",
        keys: "lldTzx",
    },
    OracleCase {
        name: "counted delete till with too few targets does nothing",
        initial_text: "abc\n",
        keys: "2dtbx",
    },
    OracleCase {
        name: "matching bracket",
        initial_text: "(alpha)\n",
        keys: "%",
    },
    OracleCase {
        name: "counted percent goes to that share of the file",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "50%x",
    },
    OracleCase {
        name: "counted percent rounds the line number up",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "34%x",
    },
    OracleCase {
        name: "counted percent of one is a count not a bracket match",
        initial_text: "f(a b) c\nsecond\nthird\n",
        keys: "jj1%x",
    },
    OracleCase {
        name: "counted percent keeps the column",
        initial_text: "abcdefgh\nab\nabcdefgh\nabcdefgh\nabcdefgh\nabcdefgh\n",
        keys: "lllllll50%x",
    },
    OracleCase {
        name: "counted percent keeps the wanted column across a short line",
        initial_text: "abcdefgh\nab\nabcdefgh\nabcdefgh\nabcdefgh\nabcdefgh\n",
        keys: "lllllll33%jx",
    },
    OracleCase {
        name: "counted percent after dollar stays at the line end",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "$50%jjx",
    },
    OracleCase {
        name: "counted percent above one hundred does nothing",
        initial_text: "(ab) c\nd\n",
        keys: "200%x",
    },
    OracleCase {
        name: "counted percent is a jump",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "jl50%kk<C-o>x",
    },
    OracleCase {
        name: "counted percent above one hundred records no jump",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "50%jj200%''x",
    },
    OracleCase {
        name: "macro replays a counted percent",
        initial_text: "abcdef ghi\nsecond line here\nx\ty\tz\nlonger fourth line\nfifth\n",
        keys: "qa50%xq@a",
    },
    OracleCase {
        name: "screen top",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50GzzH",
    },
    OracleCase {
        name: "screen middle",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50GzzM",
    },
    OracleCase {
        name: "screen bottom",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50GzzL",
    },
    OracleCase {
        name: "counted screen top",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz30H",
    },
    OracleCase {
        name: "counted screen bottom",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz30L",
    },
    OracleCase {
        name: "center cursor line",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz",
    },
    OracleCase {
        name: "cursor line to top",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzt",
    },
    OracleCase {
        name: "cursor line to bottom",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzb",
    },
    // :s moves the cursor to the last changed line and the view follows.
    // These targets sit close to the window, so the view scrolls minimally;
    // the viewport category covers far ones.
    OracleCase {
        name: "file substitute scrolls to the changed line",
        initial_text: SCREEN_POSITION_TEXT,
        keys: ":%s/line 031/x/<CR>",
    },
    OracleCase {
        name: "g ampersand scrolls to the last changed line",
        initial_text: SCREEN_POSITION_TEXT,
        keys: ":s/line 031/x/<CR>g&",
    },
    // z<CR> / z. / z- scroll like zt / zz / zb and also go to the first
    // non-blank, where zt keeps the column; all six take a count that
    // first jumps to that line.
    OracleCase {
        name: "z enter puts line at top and goes to first non-blank",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50G$z<CR>",
    },
    OracleCase {
        name: "z dot centers line and goes to first non-blank",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50G$z.",
    },
    OracleCase {
        name: "z minus puts line at bottom and goes to first non-blank",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50G$z-",
    },
    OracleCase {
        name: "zt keeps the column",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50G$zt",
    },
    OracleCase {
        name: "z enter on an indented line",
        initial_text: "  a\n    b\n",
        keys: "j$z<CR>",
    },
    OracleCase {
        name: "counted z enter goes to that line first",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "30z<CR>",
    },
    OracleCase {
        name: "counted zt goes to that line first",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "30zt",
    },
    OracleCase {
        name: "counted zz goes to that line first",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "30zz",
    },
    OracleCase {
        name: "counted zb goes to that line first",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "30zb",
    },
    OracleCase {
        name: "counted z scroll past the end stops at the last line",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "500z<CR>",
    },
    OracleCase {
        name: "counted z enter also goes to the first non-blank",
        initial_text: "  a\n    b\n      c\n",
        keys: "$2z<CR>",
    },
    OracleCase {
        name: "z minus on the first line cannot scroll up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "$z-",
    },
    // zl scrolls the view sideways ('wrap' is off here) and drags the
    // cursor along to stay visible. The offset itself is not in the
    // snapshot, so these pin the cursor side effect. zh, zH, zL, zs and ze
    // only show through the offset or depend on the text width, which
    // differs from Neovim's because of the gutter; native tests pin those.
    OracleCase {
        name: "zl drags the cursor to the new left edge",
        initial_text: "abcdefghij\n",
        keys: "3zl",
    },
    OracleCase {
        name: "zl on a short line stops at its last character",
        initial_text: "abc\n",
        keys: "9zl",
    },
    OracleCase {
        name: "counted zl past the line end clamps the cursor",
        initial_text: "abcdefghij\n",
        keys: "20zl",
    },
    OracleCase {
        name: "zh leaves a still visible cursor alone",
        initial_text: "abcdefghij\n",
        keys: "5zl2zh",
    },
    OracleCase {
        name: "page down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-f>",
    },
    OracleCase {
        name: "page up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-b>",
    },
    OracleCase {
        name: "half page down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-d>",
    },
    OracleCase {
        name: "half page up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-u>",
    },
    OracleCase {
        name: "page down near file end",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "95Gzz<C-f>",
    },
    OracleCase {
        name: "page up near file start",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "5Gzz<C-b>",
    },
    OracleCase {
        name: "half page down near file end",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "95Gzz<C-d>",
    },
    OracleCase {
        name: "half page up near file start",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "5Gzz<C-u>",
    },
    OracleCase {
        name: "counted page down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz2<C-f>",
    },
    OracleCase {
        name: "counted page up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz2<C-b>",
    },
    OracleCase {
        name: "counted half page down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz3<C-d>",
    },
    OracleCase {
        name: "counted half page up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz3<C-u>",
    },
    OracleCase {
        name: "explicit one half page down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz1<C-d>",
    },
    OracleCase {
        name: "remembered half page distance",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz2<C-d><C-d>",
    },
    OracleCase {
        name: "shared half page distance",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz2<C-d><C-u>",
    },
    OracleCase {
        name: "page down from file end",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "G<C-f>",
    },
    OracleCase {
        name: "partial page up at file start",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "11Gzt<C-b>",
    },
    OracleCase {
        name: "page back from file end",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "G<C-f><C-b>",
    },
    OracleCase {
        name: "page down with file end visible",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "G13k<C-f>",
    },
    OracleCase {
        name: "page down resets desired column",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50G7lzz<C-f>",
    },
    OracleCase {
        name: "line scroll down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-e>",
    },
    OracleCase {
        name: "line scroll up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-y>",
    },
    OracleCase {
        name: "counted line scroll down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz5<C-e>",
    },
    OracleCase {
        name: "counted line scroll up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz5<C-y>",
    },
    OracleCase {
        name: "line scroll drags cursor from top edge",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz20<C-e>",
    },
    OracleCase {
        name: "line scroll drags cursor from bottom edge",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz20<C-y>",
    },
    OracleCase {
        name: "line scroll down clamps at file end",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "95Gzz200<C-e>",
    },
    OracleCase {
        name: "line scroll up clamps at file start",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "5Gzz20<C-y>",
    },
    OracleCase {
        name: "enter next line first nonblank",
        initial_text: "zero\n    one\n  two\nthree\n",
        keys: "<CR>",
    },
    OracleCase {
        name: "counted enter next line first nonblank",
        initial_text: "zero\n    one\n  two\nthree\n",
        keys: "2<CR>",
    },
    OracleCase {
        name: "file top",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "gg",
    },
    OracleCase {
        name: "file bottom",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "G",
    },
    // Only LF ends a line, as in Vim with fileformat=unix. A stray CR or a
    // form feed used to split its line in two (#297).
    OracleCase {
        name: "carriage return inside a line is not a line break",
        initial_text: "A\rB\n",
        keys: "$",
    },
    OracleCase {
        name: "form feed line counts as one line",
        initial_text: "a\n\x0c\nb\n",
        keys: "G",
    },
    OracleCase {
        name: "counted file bottom",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "999G",
    },
    OracleCase {
        name: "counted down",
        initial_text: "alpha\nbeta\ngamma\ndelta\n",
        keys: "3j",
    },
    OracleCase {
        name: "counted word forward",
        initial_text: "alpha beta gamma\n",
        keys: "2w",
    },
    OracleCase {
        name: "last non blank",
        initial_text: "  alpha beta   \n",
        keys: "g_",
    },
    OracleCase {
        name: "counted last non blank",
        initial_text: "alpha  \nbeta   \ngamma  \n",
        keys: "2g_",
    },
    OracleCase {
        name: "last non blank on blank line",
        initial_text: "alpha\n     \ngamma\n",
        keys: "jg_",
    },
    OracleCase {
        name: "delete to last non blank",
        initial_text: "alpha beta   \n",
        keys: "dg_",
    },
    OracleCase {
        name: "to column",
        initial_text: "abcdef\n",
        keys: "4|",
    },
    OracleCase {
        name: "to column default",
        initial_text: "abcdef\n",
        keys: "$|",
    },
    OracleCase {
        name: "to column past line end",
        initial_text: "abc\n",
        keys: "9|",
    },
    OracleCase {
        name: "delete to column",
        initial_text: "abcdef\n",
        keys: "$d3|",
    },
    OracleCase {
        name: "section forward",
        initial_text: "fn main()\n{\n    body\n}\nfn other()\n{\n    tail\n}\n",
        keys: "]]",
    },
    OracleCase {
        name: "counted section forward",
        initial_text: "fn main()\n{\n    body\n}\nfn other()\n{\n    tail\n}\n",
        keys: "2]]",
    },
    OracleCase {
        name: "section forward without sections",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "]]",
    },
    OracleCase {
        name: "section backward",
        initial_text: "fn main()\n{\n    body\n}\nfn other()\n{\n    tail\n}\n",
        keys: "G[[",
    },
    OracleCase {
        name: "counted section backward",
        initial_text: "fn main()\n{\n    body\n}\nfn other()\n{\n    tail\n}\n",
        keys: "G2[[",
    },
    OracleCase {
        name: "section backward without sections",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "G[[",
    },
    OracleCase {
        name: "middle of line",
        initial_text: "abcdefgh\n",
        keys: "gM",
    },
    OracleCase {
        name: "middle of line odd length",
        initial_text: "abcdefg\n",
        keys: "gM",
    },
    OracleCase {
        name: "middle of line percent",
        initial_text: "abcdefghij\n",
        keys: "20gM",
    },
    OracleCase {
        name: "delete to middle of line",
        initial_text: "abcdefgh\n",
        keys: "dgM",
    },
    OracleCase {
        name: "section end forward",
        initial_text: "fn main()\n{\n    body\n}\nfn other()\n{\n    tail\n}\n",
        keys: "][",
    },
    OracleCase {
        name: "counted section end forward",
        initial_text: "fn main()\n{\n    body\n}\nfn other()\n{\n    tail\n}\n",
        keys: "2][",
    },
    OracleCase {
        name: "section end forward without sections",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "][",
    },
    OracleCase {
        name: "section end backward",
        initial_text: "fn main()\n{\n    body\n}\nfn other()\n{\n    tail\n}\n",
        keys: "G[]",
    },
    OracleCase {
        name: "counted section end backward",
        initial_text: "fn main()\n{\n    body\n}\nfn other()\n{\n    tail\n}\n",
        keys: "G2[]",
    },
    OracleCase {
        name: "section end backward without sections",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "G[]",
    },
    // Sticky column (curswant): moving through short/blank lines must come
    // back out at the original column. Text/keys from issue #227.
    OracleCase {
        name: "sticky column up",
        initial_text: "12\n\n1234\n\n123\n",
        keys: "jjllkk",
    },
    OracleCase {
        name: "sticky column down",
        initial_text: "12\n\n1234\n\n123\n",
        keys: "jjllkkjj",
    },
    OracleCase {
        name: "sticky column round trip",
        initial_text: "12\n\n1234\n\n123\n",
        keys: "jjllkkjjjj",
    },
    OracleCase {
        name: "counted sticky column",
        initial_text: "12\n\n1234\n\n123\n",
        keys: "jjll2k2j2j",
    },
    OracleCase {
        name: "sticky column reset by horizontal move",
        initial_text: "12\n\n1234\n\n123\n",
        keys: "jjllkkhjj",
    },
    OracleCase {
        name: "sticky column reset by edit",
        initial_text: "12\n\n1234\n\n123\n",
        keys: "jjllkkxjj",
    },
    OracleCase {
        name: "dollar sticks to line end",
        initial_text: "abcdef\nab\nabcdef\n",
        keys: "$jj",
    },
    OracleCase {
        name: "dollar sticky on short middle line",
        initial_text: "abcdef\nab\nabcdef\n",
        keys: "$j",
    },
    // Unmatched-bracket motions: [{ ]} [( ]) jump out of the enclosing
    // block; nested pairs between cursor and target must cancel out and the
    // motion must fail in place when nothing encloses the cursor.
    OracleCase {
        name: "unmatched open brace",
        initial_text: "fn main() {\n    if x {\n        inner\n    }\n    tail\n}\n",
        keys: "2j[{",
    },
    OracleCase {
        name: "counted unmatched open brace",
        initial_text: "fn main() {\n    if x {\n        inner\n    }\n    tail\n}\n",
        keys: "2j2[{",
    },
    OracleCase {
        name: "unmatched close brace",
        initial_text: "fn main() {\n    if x {\n        inner\n    }\n    tail\n}\n",
        keys: "2j]}",
    },
    OracleCase {
        name: "counted unmatched close brace",
        initial_text: "fn main() {\n    if x {\n        inner\n    }\n    tail\n}\n",
        keys: "2j2]}",
    },
    OracleCase {
        name: "unmatched open brace not found",
        initial_text: "fn main() {\n    if x {\n        inner\n    }\n    tail\n}\n",
        keys: "[{",
    },
    OracleCase {
        name: "unmatched open brace from open brace",
        initial_text: "fn main() {\n    if x {\n        inner\n    }\n    tail\n}\n",
        keys: "j$[{",
    },
    OracleCase {
        name: "unmatched open paren skips nested pair",
        initial_text: "let x = f(a, (b + c), d);\n",
        keys: "fd[(",
    },
    OracleCase {
        name: "unmatched close paren skips nested pair",
        initial_text: "let x = f(a, (b + c), d);\n",
        keys: "fa])",
    },
    OracleCase {
        name: "unmatched close paren from nested pair",
        initial_text: "let x = f(a, (b + c), d);\n",
        keys: "fb])",
    },
    OracleCase {
        name: "delete to unmatched close brace",
        initial_text: "fn main() {\n    if x {\n        inner\n    }\n    tail\n}\n",
        keys: "2jd]}",
    },
    OracleCase {
        name: "delete to unmatched open brace",
        initial_text: "fn main() {\n    if x {\n        inner\n    }\n    tail\n}\n",
        keys: "2jd[{",
    },
    // An exclusive motion ending in column 1 stops at the last char of the
    // previous line (:h exclusive) instead of eating the line break.
    OracleCase {
        name: "delete to next paragraph keeps line break",
        initial_text: "aaa bbb\nccc\n\nddd\n",
        keys: "lld}",
    },
    // gm: half a screenwidth right of the screen-line start. Only clamped
    // (short-line) cases run against nvim — the exact midpoint depends on
    // the text-area width, which differs between Nevi (line-number chrome)
    // and headless nvim; the midpoint has a native regression test instead.
    OracleCase {
        name: "gm on short line",
        initial_text: "abc\n",
        keys: "gm",
    },
    OracleCase {
        name: "gm on short line moves back from end",
        initial_text: "abcd\n",
        keys: "$gm",
    },
    // go: 1-based byte offset, newlines count, bytes not chars.
    OracleCase {
        name: "go to byte",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "12go",
    },
    OracleCase {
        name: "go to first byte",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "Ggo",
    },
    OracleCase {
        name: "go to byte counts bytes not chars",
        initial_text: "h\u{e9}llo\nworld\n",
        keys: "8go",
    },
    OracleCase {
        name: "go to byte beyond end clamps",
        initial_text: "alpha\nbeta\n",
        keys: "99go",
    },
    // Paragraph, sentence, and previous-line motions.
    OracleCase {
        name: "paragraph forward",
        initial_text: "one\ntwo\n\nthree\nfour\n\nfive\n",
        keys: "}",
    },
    OracleCase {
        name: "counted paragraph forward",
        initial_text: "one\ntwo\n\nthree\nfour\n\nfive\n",
        keys: "2}",
    },
    OracleCase {
        name: "paragraph backward",
        initial_text: "one\ntwo\n\nthree\nfour\n\nfive\n",
        keys: "G{",
    },
    OracleCase {
        name: "counted paragraph backward",
        initial_text: "one\ntwo\n\nthree\nfour\n\nfive\n",
        keys: "G2{",
    },
    OracleCase {
        name: "sentence forward",
        initial_text: "One two. Three four. Five six.\n",
        keys: ")",
    },
    OracleCase {
        name: "counted sentence forward",
        initial_text: "One two. Three four. Five six.\n",
        keys: "2)",
    },
    OracleCase {
        name: "sentence backward",
        initial_text: "One two. Three four. Five six.\n",
        keys: "$(",
    },
    OracleCase {
        name: "counted sentence backward",
        initial_text: "One two. Three four. Five six.\n",
        keys: "$2(",
    },
    OracleCase {
        name: "first non blank of previous line",
        initial_text: "  one\n    two\n  three\n",
        keys: "G-",
    },
    OracleCase {
        name: "counted first non blank of previous line",
        initial_text: "  one\n    two\n  three\n",
        keys: "G2-",
    },
    OracleCase {
        name: "goto line with count",
        initial_text: "a\n  b\nc\nd\ne\n",
        keys: "2G",
    },
    OracleCase {
        name: "goto line beyond end clamps",
        initial_text: "a\nb\nc\n",
        keys: "9G",
    },
    // Local marks: ' jumps to the line's first non-blank, backtick to the
    // exact column.
    OracleCase {
        name: "jump to mark line",
        initial_text: "alpha\n  beta\ngamma\n",
        keys: "jllmagg'a",
    },
    OracleCase {
        name: "jump to mark exact position",
        initial_text: "alpha\n  beta\ngamma\n",
        keys: "jllmagg`a",
    },
    // Jump and change lists.
    OracleCase {
        name: "jump back to line before last jump",
        initial_text: "one\ntwo\nthree\nfour\n",
        keys: "jG''",
    },
    OracleCase {
        name: "jump list older position",
        initial_text: "one\ntwo\nthree\nfour\n",
        keys: "G<C-o>",
    },
    OracleCase {
        name: "jump list older position with count",
        initial_text: "1\n2\n3\n4\n5\n6\n",
        keys: "3G5G2<C-o>",
    },
    OracleCase {
        name: "jump list older position with large count",
        initial_text: "1\n2\n3\n4\n5\n6\n",
        keys: "2G4G6G3<C-o>",
    },
    OracleCase {
        name: "jump list newer position with count",
        initial_text: "1\n2\n3\n4\n5\n6\n",
        keys: "2G4G6G<C-o><C-o><C-o>2<C-i>",
    },
    OracleCase {
        name: "jump list forward count too large does nothing",
        initial_text: "1\n2\n3\n4\n5\n6\n",
        keys: "2G4G6G<C-o>2<C-i>",
    },
    OracleCase {
        name: "jump list count too large does nothing",
        initial_text: "1\n2\n3\n4\n5\n6\n",
        keys: "3G5G9<C-o>",
    },
    OracleCase {
        name: "jump list newer position",
        initial_text: "one\ntwo\nthree\nfour\n",
        keys: "G<C-o><C-i>",
    },
    OracleCase {
        name: "older change position",
        initial_text: "one\ntwo\nthree\n",
        keys: "xjxggg;",
    },
    OracleCase {
        name: "newer change position",
        initial_text: "one\ntwo\nthree\n",
        keys: "xjxggg;g;g,",
    },
    OracleCase {
        name: "line of last change",
        initial_text: "alpha\n  beta\ngamma\n",
        keys: "jxgg'.",
    },
    OracleCase {
        name: "line of last insert",
        initial_text: "alpha\n  beta\ngamma\n",
        keys: "jA!<Esc>gg'^",
    },
    // Display-line motions with wrap off fall back to their file-line
    // equivalents (gj≈j, g0≈0, g$≈$, g^≈^), which is also Vim's behavior.
    // Wrapped-segment landings can't be oracle-compared (Nevi's text area
    // is narrower than headless nvim's window, so wrap points differ); the
    // wrap-enabled short-line cases below pin the wrap-mode code path.
    OracleCase {
        name: "display line down without wrap",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "llgj",
    },
    OracleCase {
        name: "display line up without wrap",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "Gllgk",
    },
    OracleCase {
        name: "counted display line down without wrap",
        initial_text: "alpha\nbeta\ngamma\ndelta\n",
        keys: "3gj",
    },
    OracleCase {
        name: "display line down keeps the column across a short line",
        initial_text: "alpha beta\nab\nalpha beta\n",
        keys: "6lgjgj",
    },
    OracleCase {
        name: "counted display line end without wrap goes down lines",
        initial_text: "alpha beta\nsecond line\nthird\n",
        keys: "2g$",
    },
    OracleCase {
        name: "ge from inside a word goes to the previous word",
        initial_text: "alpha beta gamma\n",
        keys: "wwllge",
    },
    OracleCase {
        name: "counted ge crosses punctuation words",
        initial_text: "foo.bar(baz) qux\n",
        keys: "$5ge",
    },
    OracleCase {
        name: "counted gE crosses WORDS",
        initial_text: "foo.bar(baz) qux\n",
        keys: "$2gE",
    },
    OracleCase {
        name: "counted L counts up from the last line of a short file",
        initial_text: "alpha\nbeta\ngamma\ndelta\n",
        keys: "2L",
    },
    OracleCase {
        name: "display line start without wrap",
        initial_text: "alpha beta\n",
        keys: "$g0",
    },
    OracleCase {
        name: "display line end without wrap",
        initial_text: "alpha beta\n",
        keys: "g$",
    },
    OracleCase {
        name: "display line first non blank without wrap",
        initial_text: "   alpha\n",
        keys: "$g^",
    },
];

const SHORT_VIEWPORT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "short viewport cursor line to top",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzt",
    },
    OracleCase {
        name: "short viewport cursor line to bottom",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzb",
    },
    OracleCase {
        name: "short viewport page down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-f>",
    },
    OracleCase {
        name: "short viewport page up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-b>",
    },
    OracleCase {
        name: "short viewport half page down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-d>",
    },
    OracleCase {
        name: "short viewport half page up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-u>",
    },
    OracleCase {
        name: "short viewport page up at file start",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "6Gzb<C-b>",
    },
    // scrolloff 8 is more than half of these 10 rows, so Neovim keeps the
    // cursor line in the middle of the window.
    OracleCase {
        name: "short viewport far jump up centers the cursor line",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "G50G",
    },
    OracleCase {
        name: "short viewport j keeps the cursor in the middle",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "jjjjjj",
    },
];

const SMALL_VIEWPORT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "two-row viewport page down",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-f>",
    },
    OracleCase {
        name: "two-row viewport page up",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50Gzz<C-b>",
    },
];

const WRAP_ENABLED_CASES: &[OracleCase] = &[
    OracleCase {
        name: "wrap enabled page down from file end",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "G<C-f>",
    },
    // Short (unwrapped) lines so both editors agree on segment boundaries;
    // pins the wrap-mode display-line code path rather than wrap points.
    OracleCase {
        name: "wrap enabled display line down",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "llgj",
    },
    OracleCase {
        name: "wrap enabled display line end",
        initial_text: "alpha beta\n",
        keys: "g$",
    },
    OracleCase {
        name: "wrap enabled visual display line down",
        initial_text: "alpha\nbeta\ngamma\n",
        keys: "llvgjd",
    },
    OracleCase {
        name: "wrap enabled visual display line end",
        initial_text: "alpha beta\ngamma\n",
        keys: "vg$d",
    },
    OracleCase {
        name: "wrap enabled far jump down centers the cursor line",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "50G",
    },
    OracleCase {
        name: "wrap enabled far jump up centers the cursor line",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "G60G",
    },
    OracleCase {
        name: "wrap enabled k after G leaves the view alone",
        initial_text: SCREEN_POSITION_TEXT,
        keys: "Gkkk",
    },
];

const UNDO_REDO_CASES: &[OracleCase] = &[
    OracleCase {
        name: "undo insert",
        initial_text: "alpha\n",
        keys: "A!<Esc>u",
    },
    OracleCase {
        name: "redo insert",
        initial_text: "alpha\n",
        keys: "A!<Esc>u<C-r>",
    },
];

const ORACLE_CATEGORIES: &[OracleCategory] = &[
    OracleCategory {
        name: "dot-and-undo",
        cases: DOT_UNDO_CASES,
    },
    OracleCategory {
        name: "replace-mode-keys",
        cases: REPLACE_MODE_CASES,
    },
    OracleCategory {
        name: "insert-keys",
        cases: INSERT_KEY_CASES,
    },
    OracleCategory {
        name: "one-command",
        cases: ONE_COMMAND_CASES,
    },
    OracleCategory {
        name: "ex-ranges",
        cases: EX_RANGE_CASES,
    },
    OracleCategory {
        name: "filters",
        cases: FILTER_CASES,
    },
    OracleCategory {
        name: "line-commands",
        cases: LINE_COMMAND_CASES,
    },
    OracleCategory {
        name: "join",
        cases: JOIN_CASES,
    },
    OracleCategory {
        name: "motion-kind",
        cases: MOTION_KIND_CASES,
    },
    OracleCategory {
        name: "range-swap",
        cases: RANGE_SWAP_CASES,
    },
    OracleCategory {
        name: "put-indent",
        cases: PUT_INDENT_CASES,
    },
    OracleCategory {
        name: "comments",
        cases: COMMENT_CASES,
    },
    OracleCategory {
        name: "character-keys",
        cases: CHARACTER_KEY_CASES,
    },
    OracleCategory {
        name: "cursor-keys",
        cases: CURSOR_KEY_CASES,
    },
    OracleCategory {
        name: "comment-object",
        cases: COMMENT_OBJECT_CASES,
    },
    OracleCategory {
        name: "automatic-marks",
        cases: AUTOMATIC_MARK_CASES,
    },
    OracleCategory {
        name: "kept-column",
        cases: KEPT_COLUMN_CASES,
    },
    OracleCategory {
        name: "jumps",
        cases: JUMP_CASES,
    },
    OracleCategory {
        name: "read-only-register",
        cases: READ_ONLY_REGISTER_CASES,
    },
    OracleCategory {
        name: "register-play",
        cases: REGISTER_PLAY_CASES,
    },
    OracleCategory {
        name: "screen-line-operator",
        cases: SCREEN_LINE_OPERATOR_CASES,
    },
    OracleCategory {
        name: "replace-key",
        cases: REPLACE_KEY_CASES,
    },
    OracleCategory {
        name: "undo-cursor",
        cases: UNDO_CURSOR_CASES,
    },
    OracleCategory {
        name: "motions",
        cases: MOTION_CASES,
    },
    OracleCategory {
        name: "autoindent",
        cases: AUTOINDENT_CASES,
    },
    OracleCategory {
        name: "dot-count",
        cases: DOT_COUNT_CASES,
    },
    OracleCategory {
        name: "editing",
        cases: EDITING_CASES,
    },
    OracleCategory {
        name: "increment",
        cases: INCREMENT_CASES,
    },
    OracleCategory {
        name: "screen-column",
        cases: SCREEN_COLUMN_CASES,
    },
    OracleCategory {
        name: "clusters",
        cases: CLUSTER_CASES,
    },
    OracleCategory {
        name: "side-scroll",
        cases: SIDE_SCROLL_CASES,
    },
    OracleCategory {
        name: "indent",
        cases: INDENT_CASES,
    },
    OracleCategory {
        name: "insert-entry",
        cases: INSERT_ENTRY_CASES,
    },
    OracleCategory {
        name: "linewise-operators",
        cases: LINEWISE_CASES,
    },
    OracleCategory {
        name: "marks",
        cases: MARK_CASES,
    },
    OracleCategory {
        name: "mark-adjust",
        cases: MARK_ADJUST_CASES,
    },
    OracleCategory {
        name: "motion-boundaries",
        cases: MOTION_BOUNDARY_CASES,
    },
    OracleCategory {
        name: "numbers",
        cases: NUMBER_CASES,
    },
    OracleCategory {
        name: "open-line",
        cases: OPEN_LINE_CASES,
    },
    OracleCategory {
        name: "playback",
        cases: PLAYBACK_CASES,
    },
    OracleCategory {
        name: "replace",
        cases: REPLACE_CASES,
    },
    OracleCategory {
        name: "search",
        cases: SEARCH_CASES,
    },
    OracleCategory {
        name: "search-commands",
        cases: SEARCH_COMMAND_CASES,
    },
    OracleCategory {
        name: "search-patterns",
        cases: SEARCH_PATTERN_CASES,
    },
    OracleCategory {
        name: "substitute",
        cases: SUBSTITUTE_CASES,
    },
    OracleCategory {
        name: "text-objects",
        cases: TEXT_OBJECT_CASES,
    },
    OracleCategory {
        name: "undo-redo",
        cases: UNDO_REDO_CASES,
    },
    OracleCategory {
        name: "undo-line",
        cases: UNDO_LINE_CASES,
    },
    OracleCategory {
        name: "undo-time",
        cases: UNDO_TIME_CASES,
    },
    OracleCategory {
        name: "viewport",
        cases: VIEWPORT_CASES,
    },
    OracleCategory {
        name: "visual",
        cases: VISUAL_CASES,
    },
    OracleCategory {
        name: "visual-count",
        cases: VISUAL_COUNT_CASES,
    },
    OracleCategory {
        name: "visual-keys",
        cases: VISUAL_KEY_CASES,
    },
    OracleCategory {
        name: "visual-prefix",
        cases: VISUAL_PREFIX_CASES,
    },
    OracleCategory {
        name: "visual-register",
        cases: VISUAL_REGISTER_CASES,
    },
    OracleCategory {
        name: "reflow",
        cases: REFLOW_CASES,
    },
    OracleCategory {
        name: "forced-motion",
        cases: FORCED_MOTION_CASES,
    },
    OracleCategory {
        name: "case-operators",
        cases: CASE_OPERATOR_CASES,
    },
    OracleCategory {
        name: "char-argument",
        cases: CHAR_ARGUMENT_CASES,
    },
    OracleCategory {
        name: "block-register",
        cases: BLOCK_REGISTER_CASES,
    },
    OracleCategory {
        name: "visual-put",
        cases: VISUAL_PUT_CASES,
    },
    OracleCategory {
        name: "visual-repeat",
        cases: VISUAL_REPEAT_CASES,
    },
    OracleCategory {
        name: "visual-insert",
        cases: VISUAL_INSERT_CASES,
    },
    OracleCategory {
        name: "block-insert",
        cases: BLOCK_INSERT_CASES,
    },
    OracleCategory {
        name: "visual-final-line",
        cases: VISUAL_FINAL_LINE_CASES,
    },
    OracleCategory {
        name: "select-mode",
        cases: SELECT_MODE_CASES,
    },
    OracleCategory {
        name: "fold-create",
        cases: FOLD_CREATE_CASES,
    },
    OracleCategory {
        name: "fold-open",
        cases: FOLD_OPEN_CASES,
    },
    OracleCategory {
        name: "fold-visual",
        cases: FOLD_VISUAL_CASES,
    },
    OracleCategory {
        name: "fold-motion",
        cases: FOLD_MOTION_CASES,
    },
    OracleCategory {
        name: "fold-step",
        cases: FOLD_STEP_CASES,
    },
    OracleCategory {
        name: "fold-paragraph",
        cases: FOLD_PARAGRAPH_CASES,
    },
    OracleCategory {
        name: "fold-scroll",
        cases: FOLD_SCROLL_CASES,
    },
    OracleCategory {
        name: "fold-operator",
        cases: FOLD_OPERATOR_CASES,
    },
    OracleCategory {
        name: "fold-put",
        cases: FOLD_PUT_CASES,
    },
    OracleCategory {
        name: "fold-selection",
        cases: FOLD_SELECTION_CASES,
    },
    OracleCategory {
        name: "fold-insert",
        cases: FOLD_INSERT_CASES,
    },
    OracleCategory {
        name: "fold-edge",
        cases: FOLD_EDGE_CASES,
    },
    OracleCategory {
        name: "fold-column",
        cases: FOLD_COLUMN_CASES,
    },
    OracleCategory {
        name: "fold-split",
        cases: FOLD_SPLIT_CASES,
    },
    OracleCategory {
        name: "fold-edit-closed",
        cases: FOLD_EDIT_CLOSED_CASES,
    },
    OracleCategory {
        name: "fold-edit-open",
        cases: FOLD_EDIT_OPEN_CASES,
    },
    OracleCategory {
        name: "fold-edit-nested",
        cases: FOLD_EDIT_NESTED_CASES,
    },
    OracleCategory {
        name: "fold-command",
        cases: FOLD_COMMAND_CASES,
    },
    OracleCategory {
        name: "fold-range",
        cases: FOLD_RANGE_CASES,
    },
    OracleCategory {
        name: "fold-do",
        cases: FOLD_DO_CASES,
    },
    OracleCategory {
        name: "file-format",
        cases: FILE_FORMAT_CASES,
    },
];

fn oracle_categories() -> &'static [OracleCategory] {
    ORACLE_CATEGORIES
}

/// (category name, case count) pairs, consumed by the generated parity scoreboard.
pub(crate) fn oracle_case_counts() -> impl Iterator<Item = (&'static str, usize)> {
    oracle_categories()
        .iter()
        .map(|category| (category.name, category.cases.len()))
        .chain([("mapping", MAPPING_CASES.len())])
}

pub(crate) fn has_oracle_case(name: &str) -> bool {
    oracle_categories()
        .iter()
        .flat_map(|category| category.cases)
        .chain(MAPPING_CASES.iter().map(|mapped| &mapped.case))
        .any(|case| case.name == name)
}

fn run_nevi_case(case: &OracleCase) -> Result<EditorSnapshot, String> {
    run_nevi_case_at_height(case, ORACLE_TERM_HEIGHT)
}

fn run_nevi_case_at_height(case: &OracleCase, term_height: u16) -> Result<EditorSnapshot, String> {
    run_nevi_case_with_options(case, term_height, false)
}

fn run_nevi_case_with_options(
    case: &OracleCase,
    term_height: u16,
    wrap: bool,
) -> Result<EditorSnapshot, String> {
    run_nevi_case_in(Editor::default(), case, term_height, wrap)
}

fn run_nevi_case_in(
    mut editor: Editor,
    case: &OracleCase,
    term_height: u16,
    wrap: bool,
) -> Result<EditorSnapshot, String> {
    editor.set_size(ORACLE_TERM_WIDTH, term_height);
    editor.settings.editor.scroll_off = ORACLE_SCROLL_OFF;
    editor.settings.editor.wrap = wrap;
    editor.settings.editor.wrap_width = crate::config::WrapWidth::Window;
    editor.replace_buffer_content(case.initial_text);

    for key in parse_key_sequence(case.keys)? {
        handle_key(&mut editor, key);
        if editor.should_quit {
            return Err(format!(
                "case `{}` unexpectedly requested editor exit",
                case.name
            ));
        }
    }

    // The renderer draws the active window from the pane mirror (content
    // rows from its viewport, relative numbers and the cursor-line
    // highlight from its cursor), so a key that leaves the mirror behind
    // renders wrong even when the snapshot below looks right. Counted `zt`
    // shipped with exactly that bug, and this check found 19 older ones.
    let pane = &editor.panes()[editor.active_pane_idx()];
    if pane.cursor != editor.cursor
        || pane.viewport_offset != editor.viewport_offset
        || pane.h_offset != editor.h_offset
    {
        return Err(format!(
            "case `{}`: pane mirror out of sync after keys: editor cursor={:?} viewport={} h_offset={}, pane cursor={:?} viewport={} h_offset={}",
            case.name,
            editor.cursor,
            editor.viewport_offset,
            editor.h_offset,
            pane.cursor,
            pane.viewport_offset,
            pane.h_offset
        ));
    }

    // The snapshot compares lines, which cannot show a missing final
    // newline. Neovim writes one for any buffer with text ('fixendofline'),
    // and Nevi saves the buffer text as is (#294).
    let content = editor.buffer().content();
    if !content.is_empty() && !content.ends_with('\n') {
        return Err(format!(
            "case `{}`: buffer has no final newline after keys: {content:?}",
            case.name
        ));
    }

    Ok(snapshot_nevi(&editor))
}

fn run_nevi_mapped_case(
    case: &OracleCase,
    mappings: &[OracleMapping],
) -> Result<EditorSnapshot, String> {
    let mut settings = crate::config::Settings::default();
    for mapping in mappings {
        mapping.add_to(&mut settings.keymap);
    }
    run_nevi_case_in(Editor::new(settings), case, ORACLE_TERM_HEIGHT, false)
}

fn nevi_folds(editor: &Editor) -> String {
    let Some(folds) = editor.window_folds().filter(|folds| folds.enabled()) else {
        return String::new();
    };
    let lines = 0..editor.buffer().addressable_line_count();
    let levels: Vec<usize> = lines.clone().map(|line| folds.level_of(line)).collect();
    if levels.iter().all(|&level| level == 0) {
        return String::new();
    }
    let closed: Vec<String> = lines
        .filter_map(|line| {
            let (first, last) = folds.closed().containing(line)?;
            (first == line).then(|| format!("{}-{}", first + 1, last + 1))
        })
        .collect();
    let levels: String = levels.iter().map(usize::to_string).collect();
    format!("{levels} [{}]", closed.join(" "))
}

fn snapshot_nevi(editor: &Editor) -> EditorSnapshot {
    EditorSnapshot {
        folds: nevi_folds(editor),
        lines: normalized_lines(&editor.buffer().content()),
        cursor_line: editor.cursor.line,
        cursor_col: editor.cursor.col,
        viewport_top: editor.viewport_offset,
        mode: nevi_mode_name(editor).to_string(),
    }
}

fn nevi_mode_name(editor: &Editor) -> &'static str {
    match editor.mode {
        Mode::Visual if editor.is_select_mode() => "select",
        Mode::VisualLine if editor.is_select_mode() => "select-line",
        Mode::VisualBlock if editor.is_select_mode() => "select-block",
        Mode::Normal => "normal",
        Mode::Insert => "insert",
        Mode::Replace => "replace",
        Mode::Command => "command",
        Mode::Search => "search",
        Mode::Visual => "visual",
        Mode::VisualLine => "visual-line",
        Mode::VisualBlock => "visual-block",
        Mode::Finder => "finder",
        Mode::Explorer => "explorer",
        Mode::RenamePrompt => "rename",
    }
}

fn normalized_lines(text: &str) -> Vec<String> {
    let normalized = text.strip_suffix('\n').unwrap_or(text);
    if normalized.is_empty() {
        return vec![String::new()];
    }
    normalized.split('\n').map(str::to_string).collect()
}

fn compare_snapshots(
    case: &OracleCase,
    nevi: EditorSnapshot,
    nvim: EditorSnapshot,
) -> OracleComparison {
    let mut mismatches = Vec::new();
    if nevi.folds != nvim.folds {
        mismatches.push(format!("folds: nevi={} nvim={}", nevi.folds, nvim.folds));
    }
    if nevi.lines != nvim.lines {
        mismatches.push(format!(
            "lines: nevi={:?} nvim={:?}",
            nevi.lines, nvim.lines
        ));
    }
    if nevi.cursor_line != nvim.cursor_line {
        mismatches.push(format!(
            "cursor_line: nevi={} nvim={}",
            nevi.cursor_line, nvim.cursor_line
        ));
    }
    if nevi.cursor_col != nvim.cursor_col {
        mismatches.push(format!(
            "cursor_col: nevi={} nvim={}",
            nevi.cursor_col, nvim.cursor_col
        ));
    }
    if nevi.viewport_top != nvim.viewport_top {
        mismatches.push(format!(
            "viewport_top: nevi={} nvim={}",
            nevi.viewport_top, nvim.viewport_top
        ));
    }
    if nevi.mode != nvim.mode {
        mismatches.push(format!("mode: nevi={} nvim={}", nevi.mode, nvim.mode));
    }

    if mismatches.is_empty() {
        OracleComparison {
            passed: true,
            report: format!("Vim oracle case `{}` matched", case.name),
        }
    } else {
        OracleComparison {
            passed: false,
            report: format_mismatch_report(case, &mismatches, &nevi, &nvim),
        }
    }
}

fn format_mismatch_report(
    case: &OracleCase,
    mismatches: &[String],
    nevi: &EditorSnapshot,
    nvim: &EditorSnapshot,
) -> String {
    format!(
        "Vim oracle case `{}` diverged\n\
         Case: {}\n\
         Keys: {}\n\
         Initial text:\n{}\n\
         Mismatches:\n{}\n\n\
         Nevi snapshot:\n{}\n\n\
         Neovim snapshot:\n{}",
        case.name,
        case.name,
        case.keys,
        format_initial_text(case.initial_text),
        mismatches.join("\n"),
        format_snapshot(nevi),
        format_snapshot(nvim)
    )
}

fn format_initial_text(text: &str) -> String {
    if text.is_empty() {
        "  <empty>".to_string()
    } else {
        text.lines()
            .enumerate()
            .map(|(index, line)| format!("  {:>3}: {}", index + 1, line))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn format_snapshot(snapshot: &EditorSnapshot) -> String {
    let lines = snapshot
        .lines
        .iter()
        .enumerate()
        .map(|(index, line)| format!("  {:>3}: {}", index + 1, line))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "  mode={} cursor=({}, {}) viewport_top={} folds={}\n{}",
        snapshot.mode,
        snapshot.cursor_line,
        snapshot.cursor_col,
        snapshot.viewport_top,
        snapshot.folds,
        lines
    )
}

fn compare_with_neovim(case: &OracleCase) -> Result<OracleComparison, String> {
    compare_with_neovim_at_height(case, ORACLE_TERM_HEIGHT)
}

fn compare_with_neovim_at_height(
    case: &OracleCase,
    term_height: u16,
) -> Result<OracleComparison, String> {
    let nevi = run_nevi_case_at_height(case, term_height)?;
    let nvim = run_neovim_case_at_height(case, term_height)?;
    Ok(compare_snapshots(case, nevi, nvim))
}

fn compare_with_neovim_with_options(
    case: &OracleCase,
    term_height: u16,
    wrap: bool,
) -> Result<OracleComparison, String> {
    let nevi = run_nevi_case_with_options(case, term_height, wrap)?;
    let nvim = run_neovim_case_with_options(case, term_height, wrap)?;
    Ok(compare_snapshots(case, nevi, nvim))
}

fn run_neovim_case_at_height(
    case: &OracleCase,
    term_height: u16,
) -> Result<EditorSnapshot, String> {
    run_neovim_case_with_options(case, term_height, false)
}

fn run_neovim_case_with_options(
    case: &OracleCase,
    term_height: u16,
    wrap: bool,
) -> Result<EditorSnapshot, String> {
    run_neovim_case_with_mappings(case, &[], term_height, wrap)
}

fn run_neovim_case_with_mappings(
    case: &OracleCase,
    mappings: &[OracleMapping],
    term_height: u16,
    wrap: bool,
) -> Result<EditorSnapshot, String> {
    let tmp = unique_temp_dir("nevi_vim_oracle");
    std::fs::create_dir_all(&tmp).map_err(|err| format!("create temp dir: {err}"))?;
    let file_path = tmp.join("case.txt");
    let script_path = tmp.join("snapshot.lua");
    std::fs::write(&file_path, case.initial_text).map_err(|err| format!("write case: {err}"))?;
    std::fs::write(
        &script_path,
        neovim_snapshot_lua(case.keys, mappings, term_height.saturating_sub(2), wrap),
    )
    .map_err(|err| format!("write lua script: {err}"))?;

    let output = run_neovim(
        Command::new("nvim")
            .args(["--headless", "-u", "NONE", "-i", "NONE", "-n"])
            .arg(&file_path)
            .arg(format!("+luafile {}", script_path.display()))
            .arg("+qa!"),
    );

    let _ = std::fs::remove_dir_all(&tmp);
    let output = output?;

    if !output.status.success() {
        return Err(format!(
            "nvim exited with {}:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let Some(json_line) = stdout.lines().rev().find(|line| !line.trim().is_empty()) else {
        return Err("nvim produced no snapshot output".to_string());
    };
    snapshot_from_neovim_json(json_line)
}

fn neovim_snapshot_lua(
    keys: &str,
    mappings: &[OracleMapping],
    text_rows: u16,
    wrap: bool,
) -> String {
    let mappings: String = mappings.iter().map(OracleMapping::neovim_lua).collect();
    format!(
        r#"{}
local keys = vim.api.nvim_replace_termcodes("{}", true, true, true)
vim.o.scrolloff = {}
vim.o.wrap = {}
-- Neovim's default commentstring is empty, so gc would do nothing; this is
-- the "// " Nevi falls back to for a buffer with no language.
vim.o.commentstring = "// %s"
-- Nevi's default tab_width is both the width of a tab and one indent. New
-- indent is made of spaces, and the tabs a line already has are kept. A typed
-- tab becomes spaces too, except after r.
vim.o.tabstop = 4
vim.o.shiftwidth = 4
vim.o.expandtab = {}
vim.o.preserveindent = true
vim.o.copyindent = true
vim.api.nvim_win_set_width(0, {})
vim.api.nvim_win_set_height(0, {})
-- Neovim opens a file on the first nonblank, Nevi on the first column.
vim.api.nvim_win_set_cursor(0, {{1, 0}})
vim.api.nvim_feedkeys(keys, "xt", false)
-- nvim_win_get_cursor reports a byte column and Nevi columns count Unicode
-- scalar values. charcol() counts a base and its combining characters as one,
-- so count the scalar values before the cursor with strchars().
local pos = vim.api.nvim_win_get_cursor(0)
local levels, closed = {{}}, {{}}
local folded = false
for line = 1, vim.api.nvim_buf_line_count(0) do
  local level = vim.fn.foldlevel(line)
  folded = folded or level > 0
  levels[#levels + 1] = level
  if vim.fn.foldclosed(line) == line then
    closed[#closed + 1] = line .. "-" .. vim.fn.foldclosedend(line)
  end
end
local snapshot = {{
  folds = folded and (table.concat(levels) .. " [" .. table.concat(closed, " ") .. "]") or "",
  lines = vim.api.nvim_buf_get_lines(0, 0, -1, false),
  cursor_line = pos[1] - 1,
  cursor_col = vim.fn.strchars(vim.api.nvim_get_current_line():sub(1, pos[2])),
  viewport_top = vim.fn.line("w0") - 1,
  mode = vim.api.nvim_get_mode().mode,
}}
io.stdout:write(vim.fn.json_encode(snapshot) .. "\n")
"#,
        mappings,
        lua_escape(keys),
        ORACLE_SCROLL_OFF,
        wrap,
        !keys.contains("r<Tab>"),
        ORACLE_TERM_WIDTH,
        text_rows
    )
}

fn snapshot_from_neovim_json(line: &str) -> Result<EditorSnapshot, String> {
    let value: serde_json::Value =
        serde_json::from_str(line).map_err(|err| format!("parse nvim snapshot: {err}: {line}"))?;

    let lines = value
        .get("lines")
        .and_then(|lines| lines.as_array())
        .ok_or_else(|| format!("nvim snapshot missing lines: {line}"))?
        .iter()
        .map(|line| {
            line.as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("nvim line is not a string: {line}"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let cursor_line = json_usize(&value, "cursor_line", line)?;
    let cursor_col = json_usize(&value, "cursor_col", line)?;
    let viewport_top = json_usize(&value, "viewport_top", line)?;
    let raw_mode = value
        .get("mode")
        .and_then(|mode| mode.as_str())
        .ok_or_else(|| format!("nvim snapshot missing mode: {line}"))?;

    let folds = value
        .get("folds")
        .and_then(|folds| folds.as_str())
        .ok_or_else(|| format!("nvim snapshot missing folds: {line}"))?
        .to_string();

    Ok(EditorSnapshot {
        folds,
        lines,
        cursor_line,
        cursor_col,
        viewport_top,
        mode: normalize_neovim_mode(raw_mode).to_string(),
    })
}

fn json_usize(value: &serde_json::Value, key: &str, source: &str) -> Result<usize, String> {
    value
        .get(key)
        .and_then(|number| number.as_u64())
        .and_then(|number| usize::try_from(number).ok())
        .ok_or_else(|| format!("nvim snapshot missing numeric {key}: {source}"))
}

fn normalize_neovim_mode(mode: &str) -> &'static str {
    match mode.chars().next() {
        Some('n') => "normal",
        Some('i') => "insert",
        Some('R') => "replace",
        Some('v') => "visual",
        Some('V') => "visual-line",
        Some('\u{16}') => "visual-block",
        Some('s') => "select",
        Some('S') => "select-line",
        Some('\u{13}') => "select-block",
        Some('c') => "command",
        _ => "unknown",
    }
}

fn lua_escape(value: &str) -> String {
    let mut escaped = String::new();
    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch => escaped.push(ch),
        }
    }
    escaped
}

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    std::env::temp_dir().join(format!("{}_{}_{}", prefix, std::process::id(), nanos))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyModifiers};

    #[test]
    fn oracle_rejects_unexpected_editor_exit() {
        let case = OracleCase {
            name: "unexpected exit probe",
            initial_text: "abc\n",
            keys: ":qa!<CR>",
        };
        let error = run_nevi_case(&case).expect_err("quitting must fail the oracle case");
        assert!(error.contains("unexpectedly requested editor exit"));
    }

    #[test]
    fn parses_plain_shift_control_and_named_keys() {
        let keys =
            parse_key_sequence("jG<C-d><Esc><CR><Left><Right><Up><Down>").expect("parse keys");

        assert_eq!(keys.len(), 9);
        assert_eq!(keys[0].code, KeyCode::Char('j'));
        assert_eq!(keys[0].modifiers, KeyModifiers::NONE);
        assert_eq!(keys[1].code, KeyCode::Char('G'));
        assert_eq!(keys[1].modifiers, KeyModifiers::SHIFT);
        assert_eq!(keys[2].code, KeyCode::Char('d'));
        assert_eq!(keys[2].modifiers, KeyModifiers::CONTROL);
        assert_eq!(keys[3].code, KeyCode::Esc);
        assert_eq!(keys[4].code, KeyCode::Enter);
        assert_eq!(keys[5].code, KeyCode::Left);
        assert_eq!(keys[6].code, KeyCode::Right);
        assert_eq!(keys[7].code, KeyCode::Up);
        assert_eq!(keys[8].code, KeyCode::Down);
    }

    #[test]
    fn nevi_runner_applies_keys_and_snapshots_state() {
        let case = OracleCase {
            name: "delete first char on second line",
            initial_text: "alpha\nbeta\n",
            keys: "j0x",
        };

        let snapshot = run_nevi_case(&case).expect("run nevi case");

        assert_eq!(
            snapshot,
            EditorSnapshot {
                folds: String::new(),
                lines: vec!["alpha".to_string(), "eta".to_string()],
                cursor_line: 1,
                cursor_col: 0,
                viewport_top: 0,
                mode: "normal".to_string(),
            }
        );
    }

    #[test]
    fn comparison_report_lists_mismatches() {
        let case = OracleCase {
            name: "cursor mismatch",
            initial_text: "abc\n",
            keys: "l",
        };
        let nevi = EditorSnapshot {
            folds: String::new(),
            lines: vec!["abc".to_string()],
            cursor_line: 0,
            cursor_col: 1,
            viewport_top: 0,
            mode: "normal".to_string(),
        };
        let nvim = EditorSnapshot {
            folds: String::new(),
            lines: vec!["abc".to_string()],
            cursor_line: 0,
            cursor_col: 2,
            viewport_top: 0,
            mode: "normal".to_string(),
        };

        let comparison = compare_snapshots(&case, nevi, nvim);

        assert!(!comparison.passed);
        assert!(comparison.report.contains("cursor mismatch"));
        assert!(comparison.report.contains("cursor_col"));
        assert!(comparison.report.contains("nevi=1"));
        assert!(comparison.report.contains("nvim=2"));
    }

    #[test]
    fn comparison_detects_viewport_top_mismatch() {
        let case = OracleCase {
            name: "viewport mismatch",
            initial_text: SCREEN_POSITION_TEXT,
            keys: "50Gzz",
        };
        let mut nevi_editor = Editor::default();
        nevi_editor.replace_buffer_content(SCREEN_POSITION_TEXT);
        nevi_editor.cursor.line = 49;
        nevi_editor.viewport_offset = 39;

        let mut nvim_editor = Editor::default();
        nvim_editor.replace_buffer_content(SCREEN_POSITION_TEXT);
        nvim_editor.cursor.line = 49;
        nvim_editor.viewport_offset = 40;

        let comparison = compare_snapshots(
            &case,
            snapshot_nevi(&nevi_editor),
            snapshot_nevi(&nvim_editor),
        );

        assert!(!comparison.passed);
        assert!(comparison.report.contains("viewport_top"));
        assert!(comparison.report.contains("nevi=39"));
        assert!(comparison.report.contains("nvim=40"));
    }

    #[test]
    fn neovim_snapshot_parses_viewport_top() {
        let snapshot = snapshot_from_neovim_json(
            r#"{"lines":["alpha"],"cursor_line":0,"cursor_col":0,"viewport_top":4,"mode":"n","folds":""}"#,
        )
        .expect("parse snapshot");

        assert_eq!(snapshot.viewport_top, 4);
    }

    #[test]
    /// Runs every oracle case on the Nevi side only, so the pane-mirror and
    /// final-newline checks in `run_nevi_case_with_options` are enforced in
    /// the normal suite without Neovim present.
    fn nevi_side_checks_hold_after_every_oracle_case() {
        let mut bad = Vec::new();
        let mut run = |case: &OracleCase, h: u16, wrap: bool| {
            if let Err(e) = run_nevi_case_with_options(case, h, wrap) {
                if e.contains("out of sync") || e.contains("no final newline") {
                    bad.push(e);
                }
            }
        };
        for category in oracle_categories() {
            for case in category.cases {
                run(case, ORACLE_TERM_HEIGHT, false);
            }
        }
        for case in SHORT_VIEWPORT_CASES {
            run(case, ORACLE_SHORT_TERM_HEIGHT, false);
        }
        for h in ORACLE_SMALL_TERM_HEIGHTS {
            for case in SMALL_VIEWPORT_CASES {
                run(case, *h, false);
            }
        }
        for case in WRAP_ENABLED_CASES {
            run(case, ORACLE_TERM_HEIGHT, true);
        }
        assert!(
            bad.is_empty(),
            "{} case(s) failed a Nevi-side check:\n{}",
            bad.len(),
            bad.join("\n")
        );
    }

    #[test]
    fn oracle_suite_groups_common_vim_parity_cases() {
        let categories = oracle_categories();

        assert!(
            categories
                .iter()
                .any(|category| category.name == "motions" && category.cases.len() >= 10),
            "motions category should cover common cursor movement"
        );
        assert!(
            categories
                .iter()
                .any(|category| category.name == "editing" && category.cases.len() >= 8),
            "editing category should cover common changes"
        );
        assert!(
            categories
                .iter()
                .any(|category| category.name == "undo-redo" && category.cases.len() >= 2),
            "undo-redo category should cover timeline basics"
        );
        assert!(
            categories
                .iter()
                .any(|category| category.name == "replace" && category.cases.len() >= 15),
            "replace category should cover one-shot and interactive replacement"
        );

        let all_keys = categories
            .iter()
            .flat_map(|category| category.cases.iter().map(|case| case.keys))
            .collect::<Vec<_>>();
        for required in [
            "w",
            "wwb",
            "gg",
            "G",
            "2dd",
            "ciwdone<Esc>",
            "2r<CR>",
            "2RXY<Esc>",
            "A!<Esc>u",
            "A!<Esc>u<C-r>",
        ] {
            assert!(
                all_keys.contains(&required),
                "oracle suite should include `{required}`"
            );
        }
    }

    #[test]
    fn comparison_report_includes_repro_context_and_snapshots() {
        let case = OracleCase {
            name: "line mismatch",
            initial_text: "before\n",
            keys: "A!<Esc>",
        };
        let nevi = EditorSnapshot {
            folds: String::new(),
            lines: vec!["before!".to_string()],
            cursor_line: 0,
            cursor_col: 6,
            viewport_top: 0,
            mode: "normal".to_string(),
        };
        let nvim = EditorSnapshot {
            folds: String::new(),
            lines: vec!["before".to_string()],
            cursor_line: 0,
            cursor_col: 5,
            viewport_top: 0,
            mode: "normal".to_string(),
        };

        let comparison = compare_snapshots(&case, nevi, nvim);

        assert!(!comparison.passed);
        assert!(comparison.report.contains("Case: line mismatch"));
        assert!(comparison.report.contains("Keys: A!<Esc>"));
        assert!(comparison.report.contains("Initial text:"));
        assert!(comparison.report.contains("before"));
        assert!(comparison.report.contains("Nevi snapshot:"));
        assert!(comparison.report.contains("Neovim snapshot:"));
        assert!(comparison.report.contains("Mismatches:"));
    }

    /// Whether `NEVI_VIM_ORACLE_FILTER` asks for this case. It holds
    /// comma-separated text to look for in a group or case name.
    fn selected(group: &str, case: &OracleCase) -> bool {
        std::env::var("NEVI_VIM_ORACLE_FILTER").map_or(true, |filter| {
            filter
                .split(',')
                .any(|wanted| group == wanted || case.name.contains(wanted))
        })
    }

    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum ProbeCase {
        Mapped(String, String, String, Vec<(String, String, String)>),
        Plain(String, String, String),
    }

    /// Compares the cases of the JSON file in `NEVI_VIM_ORACLE_PROBE`, a list
    /// of `[name, text, keys]`, and prints both sides where they differ. A
    /// fourth item lists mappings as `[["n", "H", "iX<Esc>"]]`, where the mode
    /// is `n`, `x` or `leader`.
    #[test]
    #[ignore = "requires NEVI_VIM_ORACLE_PROBE and nvim on PATH"]
    fn vim_oracle_probe() {
        let Some(path) = std::env::var_os("NEVI_VIM_ORACLE_PROBE") else {
            return;
        };
        let raw = std::fs::read_to_string(path).expect("read probe file");
        let cases: Vec<ProbeCase> = serde_json::from_str(&raw).expect("parse probe file");
        let leak = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
        for case in cases {
            let (name, text, keys, mappings) = match case {
                ProbeCase::Mapped(name, text, keys, mappings) => (name, text, keys, mappings),
                ProbeCase::Plain(name, text, keys) => (name, text, keys, Vec::new()),
            };
            let case = OracleCase {
                name: leak(name),
                initial_text: leak(text),
                keys: leak(keys),
            };
            let mappings: Vec<OracleMapping> = mappings
                .into_iter()
                .map(|(mode, from, to)| {
                    let kind = match mode.as_str() {
                        "n" => MappingKind::Normal,
                        "x" => MappingKind::Visual,
                        "leader" => MappingKind::Leader,
                        other => panic!("unknown mapping mode `{other}`"),
                    };
                    OracleMapping {
                        kind,
                        from: leak(from),
                        to: leak(to),
                    }
                })
                .collect();
            let nevi = std::panic::catch_unwind(|| run_nevi_mapped_case(&case, &mappings))
                .unwrap_or_else(|_| Err("panicked".to_string()));
            let nvim = run_neovim_case_with_mappings(&case, &mappings, ORACLE_TERM_HEIGHT, false);
            let same = nevi.is_ok() && nevi == nvim;
            println!(
                "{} [{}] {}",
                if same { "same" } else { "DIFF" },
                case.name,
                case.keys
            );
            if !same {
                println!("    nevi {nevi:?}\n    nvim {nvim:?}");
            }
        }
    }

    #[test]
    #[ignore = "requires NEVI_VIM_ORACLE=1 and nvim on PATH"]
    fn vim_oracle_smoke_matches_neovim_for_basic_normal_edit() {
        if std::env::var_os("NEVI_VIM_ORACLE").is_none() {
            eprintln!("skipping Vim oracle smoke test; set NEVI_VIM_ORACLE=1 to run");
            return;
        }

        let mut reports = Vec::new();
        for category in oracle_categories() {
            for case in category.cases {
                if !selected(category.name, case) {
                    continue;
                }
                let comparison = compare_with_neovim(case).expect("run oracle comparison");
                if !comparison.passed {
                    reports.push(format!("[{}] {}", category.name, comparison.report));
                }
            }
        }
        for case in SHORT_VIEWPORT_CASES {
            if !selected("short-viewport", case) {
                continue;
            }
            let comparison = compare_with_neovim_at_height(case, ORACLE_SHORT_TERM_HEIGHT)
                .expect("run short viewport oracle comparison");
            if !comparison.passed {
                reports.push(format!("[short-viewport] {}", comparison.report));
            }
        }
        for term_height in ORACLE_SMALL_TERM_HEIGHTS {
            for case in SMALL_VIEWPORT_CASES {
                if !selected("small-viewport", case) {
                    continue;
                }
                let comparison = compare_with_neovim_at_height(case, *term_height)
                    .expect("run small viewport oracle comparison");
                if !comparison.passed {
                    reports.push(format!(
                        "[small-viewport height={term_height}] {}",
                        comparison.report
                    ));
                }
            }
        }
        for mapped in MAPPING_CASES {
            if !selected("mapping", &mapped.case) {
                continue;
            }
            let nevi = run_nevi_mapped_case(&mapped.case, mapped.mappings)
                .expect("run mapped case in Nevi");
            let nvim = run_neovim_case_with_mappings(
                &mapped.case,
                mapped.mappings,
                ORACLE_TERM_HEIGHT,
                false,
            )
            .expect("run mapped case in Neovim");
            let comparison = compare_snapshots(&mapped.case, nevi, nvim);
            if !comparison.passed {
                reports.push(format!("[mapping] {}", comparison.report));
            }
        }
        for case in WRAP_ENABLED_CASES {
            if !selected("wrap-enabled", case) {
                continue;
            }
            let comparison = compare_with_neovim_with_options(case, ORACLE_TERM_HEIGHT, true)
                .expect("run wrap-enabled oracle comparison");
            if !comparison.passed {
                reports.push(format!("[wrap-enabled] {}", comparison.report));
            }
        }

        assert!(reports.is_empty(), "{}", reports.join("\n\n"));
    }
}
