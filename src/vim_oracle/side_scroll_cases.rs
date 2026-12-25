use super::OracleCase;

/// Sideways scrolling with wrap off: the first column shown is a screen column
/// (`:h 'wrap'`, `:h scroll-horizontal`), verified against real Neovim. `gm`
/// shows where the view is, with no gutter in either editor.
pub(super) const SIDE_SCROLL_CASES: &[OracleCase] = &[
    OracleCase {
        name: "zs counts screen columns over tabs",
        initial_text: "\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzsgmrX",
    },
    OracleCase {
        name: "ze counts screen columns over tabs",
        initial_text: "\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzegmrX",
    },
    OracleCase {
        name: "zh with a count counts screen columns over tabs",
        initial_text: "\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzs30zhgmrX",
    },
    OracleCase {
        name: "zl with a count counts screen columns over tabs",
        initial_text: "\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzs7zlgmrX",
    },
    OracleCase {
        name: "zL counts screen columns over tabs",
        initial_text: "\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzszLgmrX",
    },
    OracleCase {
        name: "zH counts screen columns over tabs",
        initial_text: "\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzszHgmrX",
    },
    OracleCase {
        name: "zh pulling the cursor left counts screen columns over tabs",
        initial_text: "\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lze50zhrY",
    },
    OracleCase {
        name: "zl pushing the cursor right counts screen columns over tabs",
        initial_text: "\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>3zlgmrX",
    },
    OracleCase {
        name: "zs counts screen columns over wide characters",
        initial_text: "中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzsgmrX",
    },
    OracleCase {
        name: "ze counts screen columns over wide characters",
        initial_text: "中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzegmrX",
    },
    OracleCase {
        name: "zh with a count counts screen columns over wide characters",
        initial_text: "中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzs30zhgmrX",
    },
    OracleCase {
        name: "zl with a count counts screen columns over wide characters",
        initial_text: "中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzs7zlgmrX",
    },
    OracleCase {
        name: "zL counts screen columns over wide characters",
        initial_text: "中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzszLgmrX",
    },
    OracleCase {
        name: "zH counts screen columns over wide characters",
        initial_text: "中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzszHgmrX",
    },
    OracleCase {
        name: "zh pulling the cursor left counts screen columns over wide characters",
        initial_text: "中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lze50zhrY",
    },
    OracleCase {
        name: "zl pushing the cursor right counts screen columns over wide characters",
        initial_text: "中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a中a\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>3zlgmrX",
    },
    OracleCase {
        name: "zs counts screen columns over control characters",
        initial_text: "\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzsgmrX",
    },
    OracleCase {
        name: "ze counts screen columns over control characters",
        initial_text: "\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzegmrX",
    },
    OracleCase {
        name: "zh with a count counts screen columns over control characters",
        initial_text: "\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzs30zhgmrX",
    },
    OracleCase {
        name: "zl with a count counts screen columns over control characters",
        initial_text: "\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzs7zlgmrX",
    },
    OracleCase {
        name: "zL counts screen columns over control characters",
        initial_text: "\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzszLgmrX",
    },
    OracleCase {
        name: "zH counts screen columns over control characters",
        initial_text: "\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzszHgmrX",
    },
    OracleCase {
        name: "zh pulling the cursor left counts screen columns over control characters",
        initial_text: "\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lze50zhrY",
    },
    OracleCase {
        name: "zl pushing the cursor right counts screen columns over control characters",
        initial_text: "\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\u{1}abc\u{2}\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>3zlgmrX",
    },
    OracleCase {
        name: "zs counts screen columns over tabs and wide characters",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzsgmrX",
    },
    OracleCase {
        name: "ze counts screen columns over tabs and wide characters",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzegmrX",
    },
    OracleCase {
        name: "zh with a count counts screen columns over tabs and wide characters",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzs30zhgmrX",
    },
    OracleCase {
        name: "zl with a count counts screen columns over tabs and wide characters",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzs7zlgmrX",
    },
    OracleCase {
        name: "zL counts screen columns over tabs and wide characters",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzszLgmrX",
    },
    OracleCase {
        name: "zH counts screen columns over tabs and wide characters",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lzszHgmrX",
    },
    OracleCase {
        name: "zh pulling the cursor left counts screen columns over tabs and wide characters",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>60lze50zhrY",
    },
    OracleCase {
        name: "zl pushing the cursor right counts screen columns over tabs and wide characters",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>3zlgmrX",
    },
    OracleCase {
        name: "the view follows single steps right over tabs and wide characters",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\nab\n\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>llllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllgmrX",
    },
    OracleCase {
        name: "the view follows single steps back left",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\nab\n\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>llllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhgmrX",
    },
    OracleCase {
        name: "the view follows word motions",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\nab\n\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwgmrX",
    },
    OracleCase {
        name: "moving down keeps the view's screen column",
        initial_text: "a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中a\t中\nabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghij\nab\n\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\tab\n",
        keys: ":set nonumber<CR>:set norelativenumber<CR>:set signcolumn=no<CR>lllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllljgmrX",
    },
];
