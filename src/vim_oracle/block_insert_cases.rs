use super::OracleCase;

/// What block `I`, `A` and `c` copy to the other lines when the typing was
/// not a plain run of text.
pub(super) const BLOCK_INSERT_CASES: &[OracleCase] = &[
    OracleCase {
        name: "block I copies what a left arrow and more typing changed",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<Left>c<Esc>",
    },
    OracleCase {
        name: "block I copies what a right arrow and more typing changed",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<Right>c<Esc>",
    },
    OracleCase {
        name: "block I follows a left arrow pressed before typing",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjI<Left>ab<Esc>",
    },
    OracleCase {
        name: "block I follows a right arrow pressed before typing",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjI<Right>ab<Esc>",
    },
    OracleCase {
        name: "block I copies only what survived a backspace",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<BS><Esc>",
    },
    OracleCase {
        name: "block I copies nothing once the typed text is erased",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<BS><BS><Esc>",
    },
    OracleCase {
        name: "block I handles a backspace before typing",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjI<BS>ab<Esc>",
    },
    OracleCase {
        name: "block I copies nothing after a new line",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<CR>c<Esc>",
    },
    OracleCase {
        name: "block I after two left arrows",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<Left><Left>c<Esc>",
    },
    OracleCase {
        name: "block I handles a down arrow",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<Down>c<Esc>",
    },
    OracleCase {
        name: "block I copies what was typed before Ctrl-O",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<C-o>0c<Esc>",
    },
    OracleCase {
        name: "block I copies a pasted register",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjI<C-r>0c<Esc>",
    },
    OracleCase {
        name: "block I undoes the arrowed change in two steps",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<Left>c<Esc>uu",
    },
    OracleCase {
        name: "block A copies what a left arrow and more typing changed",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlAab<Left>c<Esc>",
    },
    OracleCase {
        name: "block A copies what a right arrow and more typing changed",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlAab<Right>c<Esc>",
    },
    OracleCase {
        name: "block A follows a left arrow pressed before typing",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlA<Left>ab<Esc>",
    },
    OracleCase {
        name: "block A follows a right arrow pressed before typing",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlA<Right>ab<Esc>",
    },
    OracleCase {
        name: "block A copies only what survived a backspace",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlAab<BS><Esc>",
    },
    OracleCase {
        name: "block A copies nothing once the typed text is erased",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlAab<BS><BS><Esc>",
    },
    OracleCase {
        name: "block A handles a backspace before typing",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlA<BS>ab<Esc>",
    },
    OracleCase {
        name: "block A copies nothing after a new line",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlAab<CR>c<Esc>",
    },
    OracleCase {
        name: "block A after two left arrows",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlAab<Left><Left>c<Esc>",
    },
    OracleCase {
        name: "block A handles a down arrow",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlAab<Down>c<Esc>",
    },
    OracleCase {
        name: "block A copies what was typed before Ctrl-O",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlAab<C-o>0c<Esc>",
    },
    OracleCase {
        name: "block A copies a pasted register",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlA<C-r>0c<Esc>",
    },
    OracleCase {
        name: "block A undoes the arrowed change in two steps",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlAab<Left>c<Esc>uu",
    },
    OracleCase {
        name: "block c copies what a left arrow and more typing changed",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlcab<Left>c<Esc>",
    },
    OracleCase {
        name: "block c copies what a right arrow and more typing changed",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlcab<Right>c<Esc>",
    },
    OracleCase {
        name: "block c follows a left arrow pressed before typing",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlc<Left>ab<Esc>",
    },
    OracleCase {
        name: "block c follows a right arrow pressed before typing",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlc<Right>ab<Esc>",
    },
    OracleCase {
        name: "block c copies only what survived a backspace",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlcab<BS><Esc>",
    },
    OracleCase {
        name: "block c copies nothing once the typed text is erased",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlcab<BS><BS><Esc>",
    },
    OracleCase {
        name: "block c handles a backspace before typing",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlc<BS>ab<Esc>",
    },
    OracleCase {
        name: "block c copies nothing after a new line",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlcab<CR>c<Esc>",
    },
    OracleCase {
        name: "block c after two left arrows",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlcab<Left><Left>c<Esc>",
    },
    OracleCase {
        name: "block c handles a down arrow",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlcab<Down>c<Esc>",
    },
    OracleCase {
        name: "block c copies what was typed before Ctrl-O",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlcab<C-o>0c<Esc>",
    },
    OracleCase {
        name: "block c copies a pasted register",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlc<C-r>0c<Esc>",
    },
    OracleCase {
        name: "block c undoes the arrowed change in two steps",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlcab<Left>c<Esc>uu",
    },
    OracleCase {
        name: "block A converts to an insert after moving left of the block",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjlA<Left><Left><Left>ab<Esc>",
    },
    OracleCase {
        name: "block I after moving right before typing moves the block",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjI<Right><Right>ab<Left>c<Esc>",
    },
    OracleCase {
        name: "block $A after a left arrow types inside each line",
        initial_text: "abcdefgh\nAB\n123456789012\n",
        keys: "lllll<C-v>jj$A<Left>ab<Esc>",
    },
    OracleCase {
        name: "block $A after a backspace",
        initial_text: "abcdefgh\nAB\n123456789012\n",
        keys: "lllll<C-v>jj$A<BS>ab<Esc>",
    },
    OracleCase {
        name: "block $A after a left arrow and more typing",
        initial_text: "abcdefgh\nAB\n123456789012\n",
        keys: "lllll<C-v>jj$Aab<Left>c<Esc>",
    },
    OracleCase {
        name: "block I skips a short line after an arrow",
        initial_text: "abcdefgh\nAB\n123456789012\n",
        keys: "lllll<C-v>jjIab<Left>c<Esc>",
    },
    OracleCase {
        name: "block I follows the indent Ctrl-T adds",
        initial_text: "    abcdefgh\n    ABCDEFGH\n    12345678\n",
        keys: "llllll<C-v>jjIab<C-t><Esc>",
    },
    OracleCase {
        name: "block I follows the start column Ctrl-T shifts",
        initial_text: "    abcdefgh\n    ABCDEFGH\n    12345678\n",
        keys: "ll<C-v>jjIab<C-t><Esc>",
    },
    OracleCase {
        name: "block A follows the indent Ctrl-T adds",
        initial_text: "    abcdefgh\n    ABCDEFGH\n    12345678\n",
        keys: "llllll<C-v>jjAab<C-t><Esc>",
    },
    OracleCase {
        name: "block I repeats with dot after a backspace",
        initial_text: "abcdefgh\nABCDEFGH\n12345678\n",
        keys: "lll<C-v>jjIab<BS><Esc>0.",
    },
];
