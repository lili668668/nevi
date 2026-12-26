use super::OracleCase;

const TEXT: &str = "alpha one\nbeta two\n  gamma three\ndelta four\n  eps five\nzeta six\n  eta seven\ntheta eight\n  iota nine\nkappa ten\nlambda eleven\n";

macro_rules! case {
    ($name:literal, $text:expr, $keys:expr) => {
        OracleCase {
            name: $name,
            initial_text: $text,
            keys: $keys,
        }
    };
}

/// Line breaks and filters in nested folds, verified against real Neovim.
pub(super) const FOLD_SPLIT_CASES: &[OracleCase] = &[
    case!(
        "a line break typed in the line that starts a nested fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR4Glli<CR><Esc>"
    ),
    case!(
        "a line break typed in the line that starts the outer fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR3Glli<CR><Esc>"
    ),
    case!(
        "a line break typed before a nested fold line",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR4Gi<CR><Esc>"
    ),
    case!(
        "r with a line break at the start of a nested fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR4Gllr<CR>"
    ),
    case!(
        "r with a line break at the end of a nested fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR5Gllr<CR>"
    ),
    case!(
        "a line break in a fold that starts with its parent",
        TEXT,
        ":3,7fold<CR>:3,8fold<CR>zR3Gi<CR><Esc>"
    ),
    case!(
        "a filter hands the folds over",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:2,6!sort<CR>"
    ),
    case!(
        "a filter across the outer fold start",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:2,4!sort<CR>"
    ),
    case!(
        "a filter that adds lines",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:2,6!cat; echo x<CR>"
    ),
    case!(
        "a filter that removes lines",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:2,6!head -2<CR>"
    ),
    case!(
        "a filter of the nested fold alone",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:4,5!sort<CR>"
    ),
    case!(
        "undo of a filter",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:2,6!sort<CR>u"
    ),
    case!(
        "redo of a filter",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:2,6!sort<CR>u<C-r>"
    ),
    case!(
        "undo of a filter that adds lines",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:2,6!cat; echo x<CR>u"
    ),
    case!(
        "redo of a filter that removes lines",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:2,6!head -2<CR>u<C-r>"
    ),
    case!(
        "undo of a filter that removes lines",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:2,6!head -2<CR>u"
    ),
    case!(
        "undo of a filter of closed folds",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>:2,6!sort<CR>u"
    ),
    case!(
        "a substitute breaking a nested fold line",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zR:4s/ta /\\r/<CR>"
    ),
];

/// Closed folds follow the text (`:h fold-manual`), verified against real Neovim.
pub(super) const FOLD_EDIT_CLOSED_CASES: &[OracleCase] = &[
    case!(
        "closed folds, deleting a line above",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggdd"
    ),
    case!(
        "closed folds, a line opened at the top",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggOnew<Esc>"
    ),
    case!(
        "closed folds, a line opened before the first fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg2Gonew<Esc>"
    ),
    case!(
        "closed folds, O on the first line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg3GOnew<Esc>"
    ),
    case!(
        "closed folds, o on the first line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg3Gonew<Esc>"
    ),
    case!(
        "closed folds, o on the last line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg5Gonew<Esc>"
    ),
    case!(
        "closed folds, O on the last line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg5GOnew<Esc>"
    ),
    case!(
        "closed folds, a line opened after a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg6Gonew<Esc>"
    ),
    case!(
        "closed folds, dd on the first line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg3Gdd"
    ),
    case!(
        "closed folds, dd on the last line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg5Gdd"
    ),
    case!(
        "closed folds, a deletion crossing the start",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg2G2dd"
    ),
    case!(
        "closed folds, a deletion crossing the end",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg5G2dd"
    ),
    case!(
        "closed folds, a deletion around a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg2G5dd"
    ),
    case!(
        "closed folds, a join above a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg2GJ"
    ),
    case!(
        "closed folds, a join at the end of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg5GJ"
    ),
    case!(
        "closed folds, Enter before a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg2Glli<CR><Esc>"
    ),
    case!(
        "closed folds, Enter on the first line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg3Glli<CR><Esc>"
    ),
    case!(
        "closed folds, Enter on the last line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg5Glli<CR><Esc>"
    ),
    case!(
        "closed folds, Backspace joining the line after a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg6Gi<BS><Esc>"
    ),
    case!(
        "closed folds, Backspace joining the first line up",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg3Gi<BS><Esc>"
    ),
    case!(
        "closed folds, a line broken with r",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg4Gllr<CR>"
    ),
    case!(
        "closed folds, a line put into a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggyy4Gp"
    ),
    case!(
        "closed folds, a line put above a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggyy3GP"
    ),
    case!(
        "closed folds, a line put below a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggyy5Gp"
    ),
    case!(
        "closed folds, lines moved into a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:2m4<CR>"
    ),
    case!(
        "closed folds, a line moved out of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:4m0<CR>"
    ),
    case!(
        "closed folds, a fold moved to the end",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:3,5m$<CR>"
    ),
    case!(
        "closed folds, a fold moved to the top",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:3,5m0<CR>"
    ),
    case!(
        "closed folds, part of a fold moved down",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:4,5m10<CR>"
    ),
    case!(
        "closed folds, lines moved from below to above",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:6,7m2<CR>"
    ),
    case!(
        "closed folds, one fold moved into another",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:8,9m4<CR>"
    ),
    case!(
        "closed folds, a fold copied",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:3,5t$<CR>"
    ),
    case!(
        "closed folds, a line copied into a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:1t4<CR>"
    ),
    case!(
        "closed folds, a sort of everything",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:%sort<CR>"
    ),
    case!(
        "closed folds, a filter across a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:2,6!sort<CR>"
    ),
    case!(
        "closed folds, a substitute that adds lines",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:4s/ /\\\\r/<CR>"
    ),
    case!(
        "closed folds, a substitute that joins lines",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:2,4s/\\\\n/ /<CR>"
    ),
    case!(
        "closed folds, a global delete",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:g/eta/d<CR>"
    ),
    case!(
        "closed folds, a global move reversing the file",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:g/^/m0<CR>"
    ),
    case!(
        "closed folds, lines read in above a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:2r!echo hi<CR>"
    ),
    case!(
        "closed folds, lines read in inside a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:4r!echo hi<CR>"
    ),
    case!(
        "closed folds, comment toggled on the first line",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg3Ggcc"
    ),
    case!(
        "closed folds, comment toggled on the last line",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg5Ggcc"
    ),
    case!(
        "closed folds, a selection put over a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggyy3GVp"
    ),
    case!(
        "closed folds, undo after a delete",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg3G3ddu"
    ),
    case!(
        "closed folds, undo after a line opened",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggOx<Esc>u"
    ),
    case!(
        "closed folds, redo after a delete",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg2Gddu<C-r>"
    ),
    case!(
        "closed folds, undo after a move",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:3,5m0<CR>u"
    ),
    case!(
        "closed folds, undo after a join",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg2GJu"
    ),
    case!(
        "closed folds, a repeated delete",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggdd."
    ),
    case!(
        "closed folds, a macro deleting lines",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggqqddq2@q"
    ),
    case!(
        "closed folds, indent across the folds",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gggg>G"
    ),
    case!(
        "closed folds, a change of a word on a fold line",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg3GcwX<Esc>"
    ),
    case!(
        "closed folds, a split window sees the edit",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg<C-w>sggdd<C-w>w"
    ),
    case!(
        "closed folds, windows fold on their own",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg<C-w>szR<C-w>w"
    ),
    case!(
        "closed folds, a selection across the end of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg2GVjd"
    ),
    case!(
        "closed folds, a charwise selection over a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg2Gllv2jd"
    ),
    case!(
        "closed folds, a number incremented beside folds",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggI1 <Esc>0<C-a>"
    ),
    case!(
        "closed folds, the whole buffer replaced",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggVGcx<Esc>"
    ),
    case!(
        "closed folds, everything deleted",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>gg:%d<CR>"
    ),
    case!(
        "closed folds, lines put after everything is deleted",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>ggggdGp"
    ),
];

/// Open folds follow the text, verified against real Neovim.
pub(super) const FOLD_EDIT_OPEN_CASES: &[OracleCase] = &[
    case!(
        "open folds, deleting a line above",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggdd"
    ),
    case!(
        "open folds, a line opened at the top",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggOnew<Esc>"
    ),
    case!(
        "open folds, a line opened before the first fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg2Gonew<Esc>"
    ),
    case!(
        "open folds, O on the first line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg3GOnew<Esc>"
    ),
    case!(
        "open folds, o on the first line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg3Gonew<Esc>"
    ),
    case!(
        "open folds, o on the last line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg5Gonew<Esc>"
    ),
    case!(
        "open folds, O on the last line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg5GOnew<Esc>"
    ),
    case!(
        "open folds, a line opened after a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg6Gonew<Esc>"
    ),
    case!(
        "open folds, dd on the first line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg3Gdd"
    ),
    case!(
        "open folds, dd on the last line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg5Gdd"
    ),
    case!(
        "open folds, a deletion crossing the start",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg2G2dd"
    ),
    case!(
        "open folds, a deletion crossing the end",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg5G2dd"
    ),
    case!(
        "open folds, a deletion around a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg2G5dd"
    ),
    case!(
        "open folds, a join above a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg2GJ"
    ),
    case!(
        "open folds, a join at the end of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg5GJ"
    ),
    case!(
        "open folds, Enter before a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg2Glli<CR><Esc>"
    ),
    case!(
        "open folds, Enter on the first line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg3Glli<CR><Esc>"
    ),
    case!(
        "open folds, Enter on the last line of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg5Glli<CR><Esc>"
    ),
    case!(
        "open folds, Backspace joining the line after a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg6Gi<BS><Esc>"
    ),
    case!(
        "open folds, Backspace joining the first line up",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg3Gi<BS><Esc>"
    ),
    case!(
        "open folds, a line broken with r",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg4Gllr<CR>"
    ),
    case!(
        "open folds, a line put into a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggyy4Gp"
    ),
    case!(
        "open folds, a line put above a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggyy3GP"
    ),
    case!(
        "open folds, a line put below a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggyy5Gp"
    ),
    case!(
        "open folds, lines moved into a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:2m4<CR>"
    ),
    case!(
        "open folds, a line moved out of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:4m0<CR>"
    ),
    case!(
        "open folds, a fold moved to the end",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:3,5m$<CR>"
    ),
    case!(
        "open folds, a fold moved to the top",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:3,5m0<CR>"
    ),
    case!(
        "open folds, part of a fold moved down",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:4,5m10<CR>"
    ),
    case!(
        "open folds, lines moved from below to above",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:6,7m2<CR>"
    ),
    case!(
        "open folds, one fold moved into another",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:8,9m4<CR>"
    ),
    case!(
        "open folds, a fold copied",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:3,5t$<CR>"
    ),
    case!(
        "open folds, a line copied into a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:1t4<CR>"
    ),
    case!(
        "open folds, a sort of everything",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:%sort<CR>"
    ),
    case!(
        "open folds, a filter across a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:2,6!sort<CR>"
    ),
    case!(
        "open folds, a substitute that adds lines",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:4s/ /\\\\r/<CR>"
    ),
    case!(
        "open folds, a substitute that joins lines",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:2,4s/\\\\n/ /<CR>"
    ),
    case!(
        "open folds, a global delete",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:g/eta/d<CR>"
    ),
    case!(
        "open folds, a global move reversing the file",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:g/^/m0<CR>"
    ),
    case!(
        "open folds, lines read in above a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:2r!echo hi<CR>"
    ),
    case!(
        "open folds, lines read in inside a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:4r!echo hi<CR>"
    ),
    case!(
        "open folds, comment toggled on the first line",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg3Ggcc"
    ),
    case!(
        "open folds, comment toggled on the last line",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg5Ggcc"
    ),
    case!(
        "open folds, a selection put over a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggyy3GVp"
    ),
    case!(
        "open folds, undo after a delete",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg3G3ddu"
    ),
    case!(
        "open folds, undo after a line opened",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggOx<Esc>u"
    ),
    case!(
        "open folds, redo after a delete",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg2Gddu<C-r>"
    ),
    case!(
        "open folds, undo after a move",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:3,5m0<CR>u"
    ),
    case!(
        "open folds, undo after a join",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg2GJu"
    ),
    case!(
        "open folds, a repeated delete",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggdd."
    ),
    case!(
        "open folds, a macro deleting lines",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggqqddq2@q"
    ),
    case!(
        "open folds, indent across the folds",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgggg>G"
    ),
    case!(
        "open folds, a change of a word on a fold line",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg3GcwX<Esc>"
    ),
    case!(
        "open folds, a split window sees the edit",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg<C-w>sggdd<C-w>w"
    ),
    case!(
        "open folds, windows fold on their own",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg<C-w>szR<C-w>w"
    ),
    case!(
        "open folds, a selection across the end of a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg2GVjd"
    ),
    case!(
        "open folds, a charwise selection over a fold",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg2Gllv2jd"
    ),
    case!(
        "open folds, a number incremented beside folds",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggI1 <Esc>0<C-a>"
    ),
    case!(
        "open folds, the whole buffer replaced",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggVGcx<Esc>"
    ),
    case!(
        "open folds, everything deleted",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRgg:%d<CR>"
    ),
    case!(
        "open folds, lines put after everything is deleted",
        TEXT,
        ":3,5fold<CR>:8,9fold<CR>zRggggdGp"
    ),
];

/// Nested folds follow the text, verified against real Neovim.
pub(super) const FOLD_EDIT_NESTED_CASES: &[OracleCase] = &[
    case!(
        "nested folds, deleting a line above",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggdd"
    ),
    case!(
        "nested folds, a line opened at the top",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggOnew<Esc>"
    ),
    case!(
        "nested folds, a line opened before the first fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg2Gonew<Esc>"
    ),
    case!(
        "nested folds, O on the first line of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg3GOnew<Esc>"
    ),
    case!(
        "nested folds, o on the first line of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg3Gonew<Esc>"
    ),
    case!(
        "nested folds, o on the last line of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg5Gonew<Esc>"
    ),
    case!(
        "nested folds, O on the last line of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg5GOnew<Esc>"
    ),
    case!(
        "nested folds, a line opened after a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg6Gonew<Esc>"
    ),
    case!(
        "nested folds, dd on the first line of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg3Gdd"
    ),
    case!(
        "nested folds, dd on the last line of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg5Gdd"
    ),
    case!(
        "nested folds, a deletion crossing the start",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg2G2dd"
    ),
    case!(
        "nested folds, a deletion crossing the end",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg5G2dd"
    ),
    case!(
        "nested folds, a deletion around a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg2G5dd"
    ),
    case!(
        "nested folds, a join above a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg2GJ"
    ),
    case!(
        "nested folds, a join at the end of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg5GJ"
    ),
    case!(
        "nested folds, Enter before a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg2Glli<CR><Esc>"
    ),
    case!(
        "nested folds, Enter on the first line of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg3Glli<CR><Esc>"
    ),
    case!(
        "nested folds, Enter on the last line of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg5Glli<CR><Esc>"
    ),
    case!(
        "nested folds, Backspace joining the line after a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg6Gi<BS><Esc>"
    ),
    case!(
        "nested folds, Backspace joining the first line up",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg3Gi<BS><Esc>"
    ),
    case!(
        "nested folds, a line broken with r",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg4Gllr<CR>"
    ),
    case!(
        "nested folds, a line put into a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggyy4Gp"
    ),
    case!(
        "nested folds, a line put above a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggyy3GP"
    ),
    case!(
        "nested folds, a line put below a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggyy5Gp"
    ),
    case!(
        "nested folds, lines moved into a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:2m4<CR>"
    ),
    case!(
        "nested folds, a line moved out of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:4m0<CR>"
    ),
    case!(
        "nested folds, a fold moved to the end",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:3,5m$<CR>"
    ),
    case!(
        "nested folds, a fold moved to the top",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:3,5m0<CR>"
    ),
    case!(
        "nested folds, part of a fold moved down",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:4,5m10<CR>"
    ),
    case!(
        "nested folds, lines moved from below to above",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:6,7m2<CR>"
    ),
    case!(
        "nested folds, one fold moved into another",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:8,9m4<CR>"
    ),
    case!(
        "nested folds, a fold copied",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:3,5t$<CR>"
    ),
    case!(
        "nested folds, a line copied into a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:1t4<CR>"
    ),
    case!(
        "nested folds, a sort of everything",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:%sort<CR>"
    ),
    case!(
        "nested folds, a filter across a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:2,6!sort<CR>"
    ),
    case!(
        "nested folds, a substitute that adds lines",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:4s/ /\\\\r/<CR>"
    ),
    case!(
        "nested folds, a substitute that joins lines",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:2,4s/\\\\n/ /<CR>"
    ),
    case!(
        "nested folds, a global delete",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:g/eta/d<CR>"
    ),
    case!(
        "nested folds, a global move reversing the file",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:g/^/m0<CR>"
    ),
    case!(
        "nested folds, lines read in above a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:2r!echo hi<CR>"
    ),
    case!(
        "nested folds, lines read in inside a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:4r!echo hi<CR>"
    ),
    case!(
        "nested folds, comment toggled on the first line",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg3Ggcc"
    ),
    case!(
        "nested folds, comment toggled on the last line",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg5Ggcc"
    ),
    case!(
        "nested folds, a selection put over a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggyy3GVp"
    ),
    case!(
        "nested folds, undo after a delete",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg3G3ddu"
    ),
    case!(
        "nested folds, undo after a line opened",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggOx<Esc>u"
    ),
    case!(
        "nested folds, redo after a delete",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg2Gddu<C-r>"
    ),
    case!(
        "nested folds, undo after a move",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:3,5m0<CR>u"
    ),
    case!(
        "nested folds, undo after a join",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg2GJu"
    ),
    case!(
        "nested folds, a repeated delete",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggdd."
    ),
    case!(
        "nested folds, a macro deleting lines",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggqqddq2@q"
    ),
    case!(
        "nested folds, indent across the folds",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgggg>G"
    ),
    case!(
        "nested folds, a change of a word on a fold line",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg3GcwX<Esc>"
    ),
    case!(
        "nested folds, a split window sees the edit",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg<C-w>sggdd<C-w>w"
    ),
    case!(
        "nested folds, windows fold on their own",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg<C-w>szR<C-w>w"
    ),
    case!(
        "nested folds, a selection across the end of a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg2GVjd"
    ),
    case!(
        "nested folds, a charwise selection over a fold",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg2Gllv2jd"
    ),
    case!(
        "nested folds, a number incremented beside folds",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggI1 <Esc>0<C-a>"
    ),
    case!(
        "nested folds, the whole buffer replaced",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggVGcx<Esc>"
    ),
    case!(
        "nested folds, everything deleted",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRgg:%d<CR>"
    ),
    case!(
        "nested folds, lines put after everything is deleted",
        TEXT,
        ":4,5fold<CR>:3,7fold<CR>:9,10fold<CR>zRggggdGp"
    ),
];
