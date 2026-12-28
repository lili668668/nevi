# Nevi Keybindings

Complete reference for all keybindings in Nevi. If you're familiar with Vim/Neovim, most of these will feel natural.

Every keybinding here works out of the box. To change the leader key, remap
keys, add leader shortcuts, or remap explorer and command-line keys, see
[CONFIGURATION.md](CONFIGURATION.md#keymap).

---

## Table of Contents

- [Normal Mode](#normal-mode)
  - [Basic Movement](#basic-movement)
  - [Word Movement](#word-movement)
  - [Line Movement](#line-movement)
  - [File Movement](#file-movement)
  - [Screen Movement](#screen-movement)
  - [Find Character](#find-character)
  - [Labeled Jump](#labeled-jump)
  - [Scrolling](#scrolling)
  - [Jump List](#jump-list)
  - [Change List](#change-list)
- [Editing](#editing)
  - [Operators](#operators)
  - [Delete/Change/Yank](#deletechangeyank)
  - [Undo/Redo](#undoredo)
  - [Indent](#indent)
  - [Case](#case)
  - [Join Lines](#join-lines)
  - [Filters](#filters)
- [Folds](#folds)
- [Search](#search)
- [Marks](#marks)
- [Macros](#macros)
- [Insert Mode](#insert-mode)
- [Replace Mode](#replace-mode)
- [Visual Mode](#visual-mode)
- [Select Mode](#select-mode)
- [Text Objects](#text-objects)
- [Registers](#registers)
- [LSP](#lsp)
- [Surround](#surround)
- [Comment](#comment)
- [Window Management](#window-management)
- [Leader Key Mappings](#leader-key-mappings)
- [Finder/Picker (Telescope-like)](#finderpicker-telescope-like)
- [File Explorer](#file-explorer)
- [Harpoon-like Quick Files](#harpoon-like-quick-files)
- [Start Screen](#start-screen)
- [Commands](#commands)

---

## Normal Mode

Pressing `g` in Normal or Visual mode lists at once what can follow it in that mode. `Esc` cancels the `g` and keeps the selection. The list stays away after an operator, as in `dg`, and `show_g_popup = false` under [`[keymap]`](CONFIGURATION.md#keymap) turns it off.

### Cancel / Exit Guidance

| Key | Action |
|-----|--------|
| `Ctrl+c` | Cancel pending input; otherwise show quit guidance without exiting |
| `Ctrl+z` | Suspend to the shell, like `:stop`; `fg` brings Nevi back |

### Basic Movement

| Key | Action |
|-----|--------|
| `h` | Move cursor left |
| `j` | Move cursor down |
| `k` | Move cursor up |
| `l` | Move cursor right |
| `Space` / `Backspace` | Move one character right / left, on to the next or previous line. With the default leader, a `Space` on its own starts a [leader sequence](#leader-key-mappings); it is the motion after an operator, a count or a register, and everywhere once the leader is another key |
| `Ctrl+n` / `Ctrl+p` | Same as `j` / `k` |

An operator takes the line break that `Space` or `Backspace` crosses: `d Space` on the last character of a line removes that character, `d2 Space` there joins the next line on as well, and `d Backspace` in the first column joins with the line above. `Ctrl+h` and `Ctrl+j` are `Backspace` and `j` after an operator; on their own they [move between windows](#window-management).

### Word Movement

| Key | Action |
|-----|--------|
| `w` | Move to start of next word |
| `W` | Move to start of next WORD (whitespace-delimited) |
| `b` | Move to start of previous word |
| `B` | Move to start of previous WORD |
| `e` | Move to end of word |
| `E` | Move to end of WORD |
| `ge` | Move to end of previous word |
| `gE` | Move to end of previous WORD |
| `Shift+Right` / `Shift+Left` | Same as `w` / `b`, also with `Ctrl` held too |
| `Ctrl+Right` / `Ctrl+Left` | Same as `W` / `B` |

> **Word vs WORD:** A "word" is letters/numbers/underscores. A "WORD" is anything separated by whitespace. For example, in `foo-bar`, `w` stops at `-`, but `W` jumps over the whole thing.

### Line Movement

| Key | Action |
|-----|--------|
| `0` / `Home` | Move to start of line (column 0) |
| `^` | Move to first non-blank character |
| `_` | Move to first non-blank, [count] - 1 lines down. Acts on whole lines with operators |
| `$` / `End` | Move to end of line |
| `Shift+Home` / `Shift+End` | Same as `Home` / `End` |
| `g_` | Move to last non-blank character (count moves lines down) |
| `\|` | Move to screen column [count] |
| `gM` | Move to middle of the line's text (count is a percentage) |
| `+` / `Enter` | Move to first non-blank of next line |
| `-` | Move to first non-blank of previous line |
| `gj` | Move down by display line when wrap is enabled |
| `gk` | Move up by display line when wrap is enabled |
| `g0` | Move to start of display line when wrap is enabled |
| `g$` | Move to end of display line when wrap is enabled |
| `g^` | Move to first non-blank of display line when wrap is enabled |
| `gm` | Move to middle of the screen line |
| `{` | Move to previous empty line (paragraph) |
| `}` | Move to next empty line (paragraph) |
| `[[` | Move to previous section start (`{` in column 0) |
| `]]` | Move to next section start (`{` in column 0) |
| `[]` | Move to previous section end (`}` in column 0) |
| `][` | Move to next section end (`}` in column 0) |
| `[{` | Move to previous unmatched `{` (out of the enclosing block) |
| `]}` | Move to next unmatched `}` (out of the enclosing block) |
| `[(` | Move to previous unmatched `(` |
| `])` | Move to next unmatched `)` |
| `[m` | Move to previous method/function start |
| `]m` | Move to next method/function start |
| `[M` | Move to previous method/function end |
| `]M` | Move to next method/function end |
| `(` | Move to previous sentence |
| `)` | Move to next sentence |

The method motions `[m` `]m` `[M` `]M` jump between tree-sitter function
boundaries (functions and methods of the current language) instead of using
Vim's brace-scanning heuristic, so they land on real functions in Rust-style
code rather than on `if` braces. In files without tree-sitter support they do
nothing.

### File Movement

| Key | Action |
|-----|--------|
| `gg` | Move to start of file |
| `G` | Move to end of file |
| `{n}G` | Move to line n (e.g., `50G` goes to line 50) |
| `Ctrl+Home` / `{n}Ctrl+Home` | Same as `gg` / `{n}gg` |
| `Ctrl+End` / `{n}Ctrl+End` | Move to the last character of the last line, or of line n |
| `{n}go` | Go to byte n of the file |
| `%` | Jump to matching bracket `()`, `{}`, `[]`, and also `<>` in HTML, Markdown, PHP and Rust files |
| `{n}%` | Go to the line n percent into the file, keeping the column; after an operator it covers whole lines, and above 100 it does nothing |
| `Ctrl+g` | Show the file name, modified state, line count and how far down the cursor is |
| `g Ctrl+g` | Show the cursor position in columns, lines, words and bytes |

### Screen Movement

| Key | Action |
|-----|--------|
| `H` | Move to top of visible screen |
| `M` | Move to middle of visible screen |
| `L` | Move to bottom of visible screen |

### Find Character

| Key | Action |
|-----|--------|
| `f{char}` | Find character forward on current line |
| `F{char}` | Find character backward on current line |
| `t{char}` | Move till (before) character forward |
| `T{char}` | Move till (after) character backward |
| `;` | Repeat last `f`/`F`/`t`/`T` |
| `,` | Repeat last `f`/`F`/`t`/`T` in reverse |

> **Example:** `fa` moves cursor to the next `a`. `ta` moves cursor to just before the next `a`.

`f`, `F`, `t` and `T` also take `Tab`, `Enter` (which finds a carriage return
in the line, not the end of the line) and `Ctrl` keys, for that control character.

### Labeled Jump

Press `s`, type the text you want to reach, then press the letter drawn over that match. `<leader>j` and `:Jump` start the same jump.

- Matches are found from the first character on, anywhere in the text visible in the current window, before or after the cursor. The search is plain text and always case-sensitive, and can be any length, spaces included.
- A label is never a letter that could continue your search, so you can keep typing to narrow the matches. Matches nearest the cursor get the home-row letters first, uppercase letters follow when the lowercase ones run out, and a match keeps its letter while you type when it can.
- `Backspace` removes a character, and leaves the jump when there is none to remove. `Esc`, `Ctrl+[` and `Ctrl+c` cancel without moving. A single remaining match still needs its label.
- The match under the cursor is highlighted without a label. While the jump is active the other text is dimmed.
- A jump goes into the jump list, so `Ctrl+o` returns. After Insert mode's `Ctrl+o`, `s` jumps and returns to Insert at the new position.
- It is off while a macro is recorded or played back, and while `.` replays; a playback that reaches it stops there.

### Scrolling

| Key | Action |
|-----|--------|
| `Ctrl+f` / `PageDown` / `Shift+Down` | Scroll page down |
| `Ctrl+b` / `PageUp` / `Shift+Up` | Scroll page up |
| `Ctrl+d` | Scroll half page down |
| `Ctrl+u` | Scroll half page up |
| `Ctrl+e` | Scroll view down one line (cursor stays put) |
| `Ctrl+y` | Scroll view up one line (cursor stays put) |
| `zz` | Center cursor on screen |
| `zt` | Move cursor line to top of screen |
| `zb` | Move cursor line to bottom of screen |
| `z<CR>` / `z.` / `z-` | Like `zt` / `zz` / `zb`, then move to the first non-blank. All six take a count that goes to that line first: `5zt` puts line 5 at the top |
| `zh` / `zl` | Scroll the view left / right by a count of columns (wrap off) |
| `zH` / `zL` | Scroll the view left / right by half a screen (wrap off) |
| `zs` / `ze` | Scroll so the cursor sits at the left / right edge of the screen (wrap off) |

### Mouse

The mouse works like nvim's `mouse=nvi` (on by default). Turn it off with
`mouse = false` under `[editor]`, or at runtime with `:set nomouse` /
`:set mouse=` (any flags, like `:set mouse=a`, turn it back on).

| Input | Action |
|-------|--------|
| Wheel | Scroll the pane under the pointer 3 lines (cursor stays put) |
| Horizontal wheel | Scroll 6 columns (with wrap off) |
| Left click | Focus that pane and move the cursor there |
| Left click and drag | Select text in characterwise Visual mode; release keeps the selection for `y`, `d`, `c`, and other Visual operators |
| Wheel / click on explorer | Move / set the selection |
| Wheel in finder | Scroll the preview pane |
| Wheel in markdown preview | Scroll the preview |

A left click while a command is half typed works like Neovim:

- After an operator (`d`, `c`, `y`, `>`, `<`, `=`, `gc`, `gq`, `gw`, `gu`, `gU`, `g~`, `g?`), the
  operator runs from the cursor to the clicked character, which is not included;
  a click past the end of a line takes the rest of it. `"{register}` applies and
  a count does not, and `v`, `V` or `Ctrl+v` before the click forces the kind. One `u` undoes it, and `.` still repeats the change before it.
- A command waiting for a key, such as `r`, `f`, `df`, `di`, `ds`, `"`, `m`,
  `z`, `Ctrl+w`, or `i` in Visual mode, is cancelled. The cursor, mode and
  selection stay as they were.
- A count, a register, a leader sequence, or a `g`, `[` or `]` with no operator
  is dropped, and the click works as usual.

With an operator pending, a click in another window, on the explorer or on the
status line cancels it and then does what a click there normally does. Macros do
not record the click; a command it finished or cancelled is left out, and text
typed after a clicked `c` is recorded as inserted text.

While the mouse is captured, use your terminal's bypass modifier for native
text selection and scrollback: Option on iTerm2, Shift on most others.

### Jump List

Nevi tracks where you jump from, so you can navigate back and forth.

| Key | Action |
|-----|--------|
| `Ctrl+o` / `{n}Ctrl+o` | Jump to older position (count: that many entries) |
| `Ctrl+i` / `{n}Ctrl+i` | Jump to newer position (count: that many entries) |
| `''` | Jump to the line before the last jump |
| ``` `` ``` | Jump to the exact position before the last jump |
| <code>``</code> | Jump to the exact position before the last jump |

`u` and `Ctrl+r` count as jumps from where the cursor was. Before any jump, `''` leads to where the first line was when the file was loaded, which follows edits and is gone once that line is deleted. Each window has its own `''`, and it does not remember a file, so `''` never opens one. A window that comes to show another file has `''` on line 1; `:bnext`, `:bprev`, `:bfirst`, `:blast`, `[b`, `]b` and the buffer picker instead leave it at the line and column the cursor had. `''` fails when the file shown has no such line.

### Change List

Navigate through positions where you made edits.

| Key | Action |
|-----|--------|
| `g;` / `{n}g;` | Jump to older change position, n of them or as far as the oldest |
| `g,` / `{n}g,` | Jump to newer change position, n of them or as far as the newest |
| `'.` | Jump to the line of the last change |
| <code>`.</code> | Jump to the exact position of the last change |
| `'^` | Jump to the line of the last insert |
| <code>`^</code> | Jump to the exact position of the last insert |
| `'[` / `']` | Jump to the first / last line of the last changed or yanked text |
| <code>`[</code> / <code>`]</code> | Jump to the exact start / end of the last changed or yanked text |
| `'<` / `'>` | Jump to the first / last line of the last visual selection |
| <code>`<</code> / <code>`></code> | Jump to the exact start / end of the last visual selection |
| `gi` | Go to last insert position and enter insert mode |

---

## Editing

### Operators

Operators are commands that wait for a motion. For example, `d` (delete) + `w` (word) = `dw` (delete word).

| Operator | Action |
|----------|--------|
| `d` | Delete |
| `c` | Change (delete and enter insert mode) |
| `y` | Yank (copy) |
| `>` | Indent right |
| `<` | Indent left |
| `=` | Auto-indent |
| `!` | [Filter through an external command](#filters) |
| `gu` | Lowercase |
| `gU` | Uppercase |
| `g~` | Toggle case |
| `g?` | ROT13 |
| `gc` | [Toggle comment](#comment) |
| `gq` / `gw` | [Reflow text](#reflowing-text) |

The case operators, `g?` and `gc` take every motion, text object, search and mark another operator takes, such as `gUl`, `g~H`, `gU]]`, `g?/pat` or `gc'a`. Doubled they work on lines, with a count on that many: `guu` or `gugu`.

`v`, `V` or `Ctrl+v` typed between an operator and its motion, text object, search or mark says what kind of text the operator takes (`:help forced-motion`). The last one typed counts, `.` repeats it, and a [closed fold](#folds) is still taken whole by `v` and `V`.

| Keys | Action |
|------|--------|
| `{operator}v{motion}` | Characterwise: a linewise motion stops before the place it reaches (`dvj`), and a characterwise one switches between inclusive and exclusive (`dve`). `gh` does the same |
| `{operator}V{motion}` | Whole lines (`dVw`, `yV/pat`). `gH` does the same |
| `{operator}Ctrl+v{motion}` | The block with the cursor and the end of the motion for corners (`dCtrl+vj`), to the line ends after `$`. `Ctrl+q` and `g Ctrl+h` do the same |

With `=`, `!`, `gc`, `gq`, `gw` and `zf`, which work on lines, each kind still decides which lines are taken.

### Delete/Change/Yank

| Key | Action |
|-----|--------|
| `dd` | Delete entire line |
| `D` | Delete from cursor to end of line |
| `cc` | Change entire line |
| `C` | Change from cursor to end of line |
| `yy` | Yank entire line |
| `Y` | Yank from cursor to end of line |
| `x` / `{n}x` / `Del` | Delete character(s) under cursor. `Del` takes no count: typed after a count, it removes the count's last digit |
| `X` / `{n}X` | Delete character(s) before cursor |
| `s` | Labeled jump to visible text: type any text, then press the letter shown on a match ([details](#labeled-jump)). For Vim's substitute, use `cl` / `{n}cl` |
| `S` / `{n}S` | Substitute entire line(s) |
| `p` / `{n}p` | Paste after cursor |
| `P` / `{n}P` | Paste before cursor |
| `gp` / `{n}gp` | Paste after and leave cursor after pasted text |
| `]p` | Paste after, adjusting the indent to the current line |
| `[p` / `[P` / `]P` | Paste before, adjusting the indent to the current line |
| `gP` / `{n}gP` | Paste before and leave cursor after pasted text |
| `r{char}` / `{n}r{char}` | Replace exactly one/count characters; `Tab` writes tab characters, and `Enter` replaces them with one newline, keeping the indent |
| `r Ctrl+v {code}` / `r Ctrl+q {code}` | Replace with the character of a code: up to 3 decimal digits, `x41`, `o101`, `u20ac` or `U0001f600`. The key that ends a shorter code is then typed as usual. Any other key is taken literally, so `r Ctrl+v Enter` writes a carriage return and breaks no line. Also in Visual mode |
| `r Ctrl+e` / `r Ctrl+y` | Replace with the character shown below / above the cursor; with a count, each character from its own column. Where that line is too short the character stays. `r Ctrl+k` takes its two keys and fails, as digraphs are not supported |
| `R` / `{n}R` | Enter replace mode; a count repeats the entered replacement text |
| `.` / `{n}.` | Repeat the last change; a count replaces the change's original count. A change made in [Visual mode](#visual-mode) is done again on a selection of the same size at the cursor, and a count is ignored |
| `[<Space>` / `]<Space>` | Add an empty line above / below the cursor line, a count adds several |

> **Examples:**
> - `dw` - Delete from cursor to start of next word
> - `d$` - Delete from cursor to end of line
> - `diw` - Delete inner word (the word cursor is on)
> - `ci"` - Change inside quotes
> - `ya(` - Yank around parentheses

### Numbers

| Key | Action |
|-----|--------|
| `Ctrl+a` / `{n}Ctrl+a` | Add 1 (or count) to the number at or after the cursor |
| `Ctrl+x` / `{n}Ctrl+x` | Subtract 1 (or count) from the number at or after the cursor |

> **Note:** Like Neovim's default `nrformats=bin,hex`: decimal numbers with an optional `-`, `0x` hex, and `0b` binary. Leading zeros keep their width (`007` becomes `008`), hex digits keep their case, and the cursor lands on the last digit. Works with `.`, undoes in one step, and `'[` / `']` mark the changed number. A `-` counts as a sign, a result past 64 bits turns around to the other sign, and a number too large for 64 bits is set to the largest one. [Visual mode](#visual-mode) changes the numbers of a selection.

### Undo/Redo

| Key | Action |
|-----|--------|
| `u` | Undo |
| `Ctrl+r` | Redo |
| `g-` / `{n}g-` | Go to the text as it was n changes earlier |
| `g+` / `{n}g+` | Go to the text as it was n changes later |
| `U` | Undo all latest changes on one line, the one changed last; `U` again brings them back |

A change made after undoing starts a new branch and keeps the old one, as in Neovim. `u` and `Ctrl+r` follow the branch used last, while `g-` and `g+` go through every state in the order it was made. `U` is a change of its own, so `u` takes it back. Opening or deleting a line leaves `U` with nothing to take back, and so does reloading the file.

### Indent

| Key | Action |
|-----|--------|
| `>>` | Indent current line |
| `<<` | Dedent current line |
| `>{motion}` | Indent with motion (e.g., `>j` indents current and next line) |
| `<{motion}` | Dedent with motion |
| `==` | Auto-indent current line |
| `={motion}` | Auto-indent with motion |

`=` indents by syntax in Rust, C, C++, Java, JavaScript, TypeScript, JSX, CSS, SCSS, JSON, TOML, HTML, PHP, Go and Swift files, and by brackets alone where no language is known, leaving lines outside every bracket as they are. Python, YAML, Ruby, shell, Markdown, Typst, Lua and other files laid out by indentation or keywords keep their indent, as do lines inside multi-line strings.

### Case

| Key | Action |
|-----|--------|
| `~` / `{n}~` | Toggle case of character(s) under cursor |
| `gu{motion}` | Lowercase with motion |
| `guu` | Lowercase entire line |
| `gU{motion}` | Uppercase with motion |
| `gUU` | Uppercase entire line |
| `g~{motion}` | Toggle case with motion |
| `g~~` | Toggle case of entire line |
| `g?{motion}` | ROT13 with motion |
| `g??` / `g?g?` | ROT13 the entire line |

> **Note:** As in Neovim, `guu`, `gUU`, `g~~` and `g??` with a count keep the column. Without one the cursor also keeps it, unless it was past the first non-blank, where it then goes.

### Reflowing Text

| Key | Action |
|-----|--------|
| `gq{motion}` | Reflow the lines the motion covers, as `gqip`, `gqG` or `gq'a` |
| `gqq` / `gqgq` / `{n}gqq` | Reflow the current line, or n lines |
| `gw{motion}` | The same as `gq{motion}`, but the cursor stays on its text |
| `gww` / `gwgw` / `{n}gww` | The same as `gqq`, but the cursor stays on its text |

Lines are joined and broken to the width of the window less one column, at most 79, as Neovim does while `textwidth` is unset; there is no setting for it. Blank lines, a change of comment leader and a list item start a new paragraph, and comment leaders (`//`, `/* */` with its ` * `, `>` quotes and the line comments of the file type) are repeated on new lines and removed from joined ones. New lines take the indent of the line they are broken from. Wide characters count two columns, and text without white space, such as a run of Chinese characters, is not broken.

### Join Lines

| Key | Action |
|-----|--------|
| `J` / `{n}J` | Join lines with spaces |
| `gJ` / `{n}gJ` | Join lines without adding spaces |

As in Neovim, `J`, `gJ`, `:join` and Visual `J` remove the comment leader of a line joined to a comment, such as the `//` of the second line.

### Filters

A filter sends whole lines to an external command and puts what the command prints in their place. The keys below open the command line with the range and `!` filled in, so only the command is left to type.

| Keys | Action |
|------|--------|
| `!{motion}` | Filter the lines the motion covers, as `!ip`, `!G` or `!}` |
| `!!` / `{n}!!` | Filter the current line, or n lines from it |

The command runs in the shell `:!` uses and is given the lines on its standard input. What it prints on standard error is put in the buffer with the rest, an exit status other than 0 is reported, and one `u` takes the filter back. `Ctrl+C` stops a command that does not end and leaves the lines as they were. `.` runs the same command again on as many lines.

---

## Folds

Folds hide lines behind one row, as in Vim with `foldmethod=manual` (`:h folding`). You make them by hand: nothing is folded by indent, syntax or markers, and there are no fold settings. Folds belong to the window, so two splits of a file can fold it differently and a new split starts with the folds of the one it came from. They follow the text as it is edited. They are not saved, and are gone when the buffer is closed or reloaded.

| Key | Action |
|-----|--------|
| `zf{motion}` | Fold the lines of the motion |
| `zF` / `{n}zF` | Fold the cursor line / n lines from it |
| `zd` / `zD` | Delete the fold at the cursor / and the folds inside it |
| `zE` | Delete every fold in the window |
| `zo` / `zO` | Open one level of the fold at the cursor / every level; a count opens that many |
| `zc` / `zC` | Close one level / every level; a count closes that many |
| `za` / `zA` | Open a closed fold or close an open one, one level / every level |
| `zv` | Open just enough folds to show the cursor line |
| `zx` / `zX` | Open and close folds again as the fold level says; `zx` then shows the cursor line |
| `zm` / `zr` | Fold more / less: lower / raise the fold level by a count |
| `zM` / `zR` | Close / open all folds |
| `zn` / `zN` / `zi` | Turn folding off / on / over |
| `zj` / `zk` | Move to the start of the next fold / the end of the one before; after an operator too |
| `[z` / `]z` | Move to the start / end of the open fold around the cursor; after an operator too |

| Command | Action |
|---------|--------|
| `:[range]fo[ld]` | Fold the lines of the range |
| `:[range]foldo[pen][!]` | Open folds on the lines, one level, or with `!` every level |
| `:[range]foldc[lose][!]` | Close folds on the lines, one level, or with `!` every level |
| `:[range]foldd[oopen] {command}` | Run the command on each line that is not in a closed fold |
| `:[range]folddoc[losed] {command}` | Run the command on each line in a closed fold |

A closed fold shows as `+--  3 lines: the first line of text`, with one dash for each level, in the theme's `[ui.folded]` colors. It counts as one line: `j`, `k`, counts, scrolling and relative line numbers step over it, and `dd`, `yy`, `>>`, `p`, Visual mode and Ex ranges take all of it. A fold of a single line always shows open. A click on a closed fold puts the cursor on it.

As Vim's default `foldopen` says, a fold the cursor lands in opens after a sideways move, `{`, `}`, `%`, a search, a mark or jump list jump, undo and redo, and a jump to a definition, reference or diagnostic. It stays closed after `j`, `k`, `gg`, `G` or `:{number}`, after an operator, and in a mapping or a macro. Insert mode opens the fold it is in.

---

## Search

| Key | Action |
|-----|--------|
| `/` | Search forward |
| `?` | Search backward |
| `n` | Go to next match |
| `N` | Go to previous match |
| `*` | Search word under cursor forward |
| `#` | Search word under cursor backward |
| `g*` / `g#` | Same as `*` / `#` but also match inside longer words |
| `gn` | Search forward and select match |
| `gN` | Search backward and select match |
| `&` / `{n}&` | Repeat the last `:s` on the current line (or n lines), keeping its flags like Neovim's default `&` |
| `g&` | Repeat the last `:s` on every line, keeping its flags |

Patterns are Vim's regular expressions (`:help pattern`). Search is case sensitive unless `ignorecase` or `smartcase` is set, and `\c` or `\C` in the pattern overrides both.

### Counts, Offsets and Operators

| Keys | Action |
|------|--------|
| `{n}/pat` / `{n}?pat` / `{n}n` / `{n}N` / `{n}*` / `{n}#` | Go to the {n}th match |
| `/pat/e` / `/pat/e+1` / `/pat/e-1` | Land on the end of the match, or characters from it |
| `/pat/s+1` / `/pat/b-1` | Land characters from the start of the match |
| `/pat/1` / `/pat/+1` / `/pat/-1` | Land lines below or above the match |
| `/first/;/second` | Search, then search again from there |
| `//` / `/<CR>` / `??` / `?<CR>` | Repeat the last pattern, with a new offset if one is given |
| `\/` in `/`, `\?` in `?` | The separator as text |
| `d/pat` / `c?pat` / `yn` / `gUN` / `gc/pat` / `d*` | An operator up to the match; `/pat/e` includes the match and a line offset takes whole lines |
| `dgn` / `cgn` | Operate on the next match; `.` repeats it |

`n` and `N` keep the offset. `.` after an operator with a search looks for the pattern again. `*` and `#` take the word under the cursor, or the next one on the line, or else the text that is not blank.

### Search Patterns

| Supported | Atoms |
|-----------|-------|
| Magic levels | `\v` `\m` `\M` `\V` |
| Line and word edges | `^` `$` `\_^` `\_$` `\<` `\>` `\%^` `\%$` |
| Match edges | `\zs` `\ze` |
| Any character, also across lines | `.` `\_.` `\n` `\_s` |
| Repeats | `*` `\+` `\=` `\?` `\{n,m}` `\{-n,m}` |
| Groups and choices | `\(\)` `\%(\)` `\|` `\&` `\1` to `\9` |
| Look-around | `\@=` `\@!` `\@<=` `\@<!` `\@>` |
| Collections | `[a-z]` `[^x]` `[[:alpha:]]` `\_[...]` |
| Character classes | `\s` `\d` `\w` `\h` `\a` `\l` `\u` `\x` `\o` `\i` `\k` `\f` `\p`, their uppercase and `\_` forms |
| Characters | `\t` `\e` `\r` `\b` `\%d123` `\%x2a` `\%u20ac` `\%o52` |
| Optional sequence | `\%[]` |
| Last substitute text | `~` |
| Positions | `\%23l` `\%23c` `\%23v` (also with `<`, `>` and `.`), `\%V` `\%#` `\%'m` |

A pattern that cannot be run shows an error instead of matching something else:

- A position atom (the last row of the table) in a pattern that can match a line break, or on a line of more than 20,000 characters.
- `\@<=` or `\@<!` looking back over more than one line break, or with a byte count that would cut a repeated item short.
- A pattern that takes too long to match, for example one with nested repeats on a very long line.

`\Z`, `\%C` and `\%#=` are accepted and change nothing. The same patterns work in `:s`, `:g`, `:sort` and in [ranges](#ranges). `:ProjectReplace`, the live grep, the explorer search and the floating terminal search take their pattern as text.

### Search Prompt Editing

While typing a `/` or `?` search prompt.

| Key | Action |
|-----|--------|
| `Ctrl+b` | Move to beginning of search input |
| `Ctrl+e` | Move to end of search input |
| `Home` | Move to beginning of search input |
| `End` | Move to end of search input |
| `Ctrl+w` | Delete word before cursor |
| `Ctrl+u` | Delete from cursor to beginning of search input |
| `Del` | Delete the character under the cursor, or the one before it at the end of the pattern, where it acts like `Backspace` |
| `Ctrl+r {reg}` | Insert register contents |
| `Ctrl+v {key}` / `Ctrl+q {key}` | Insert the next key literally |
| `Ctrl+v {code}` | Insert a character by its code: `065`, `x41`, `o101`, `u20ac`, `U0001f600` |
| `Ctrl+g` | Step to the next match, without leaving the prompt |
| `Ctrl+t` | Step to the previous match, without leaving the prompt |
| `Up` / `PageUp` / `Shift+Up` | Navigate to previous search history entry |
| `Down` / `PageDown` / `Shift+Down` | Navigate to next search history entry |

An `Esc` played by a macro or a mapping runs the search or command line instead of cancelling it, as in Vim.

---

## Marks

Marks let you save positions and jump back to them later.

| Key | Action |
|-----|--------|
| `m{a-z}` | Set local mark (buffer-specific) |
| `m{A-Z}` | Set global mark (works across files) |
| `'{a-z}` | Jump to line of local mark |
| `` `{a-z} `` | Jump to exact position of local mark |
| `'{A-Z}` | Jump to line of global mark |
| `` `{A-Z} `` | Jump to exact position of global mark |
| `'{` / `'}` | Jump to the line where the paragraph motion `{` / `}` would go |
| `'(` / `')` | Jump to the line where the sentence motion `(` / `)` would go |
| <code>`{</code> <code>`}</code> <code>`(</code> <code>`)</code> | Jump to that exact position |
| `]'` / `['` | Jump to the line of the next / previous lowercase mark; a count goes that many, or to the last one |
| <code>]`</code> / <code>[`</code> | Jump to the exact position of the next / previous lowercase mark |

All of these work after an operator, linewise with `'` and up to the position with `` ` ``. With no lowercase mark in that direction `]'` stays on its line, so `d]'` then deletes it.

Marks follow the text when lines are added or removed. Deleting the line of a lowercase mark removes the mark, and `u` brings it back. An uppercase mark stays, on the line that took its place.

An uppercase mark can also be set in a buffer that has no file name. It leads back to that buffer, is kept in the file once the buffer is written to one, and is otherwise gone when the buffer is closed or Nevi quits.

**Commands:**
- `:marks` - Show all marks in interactive picker
- `:delmarks a` - Delete mark `a`
- `:delmarks a-d` - Delete marks `a` through `d`
- `:delmarks!` - Delete all lowercase marks in current buffer

> **Tip:** Use lowercase marks (`a-z`) for positions within a file, uppercase marks (`A-Z`) for jumping between files.

---

## Macros

Record and replay sequences of commands.

| Key | Action |
|-----|--------|
| `q{a-z}` / `q{0-9}` | Start recording macro into register |
| `q{A-Z}` | Record and append to the macro in the lowercase register |
| `q"` | Record into register `"0` |
| `q` | Stop recording (when recording) |
| `@{a-z}` / `@{0-9}` | Play macro from register |
| `@{register}` | Play the text of another register: `@"`, `@-`, `@.`, `@*` or `@+` |
| `@=` | Type an expression and play the result |
| `@@` | Replay last executed macro |
| `{n}@{a-z}` | Play macro n times |
| `@:` | Repeat the last Ex command |
| `{n}@:` | Repeat the last Ex command n times |
| `Q` | Replay the last recorded macro |
| `{n}Q` | Replay the last recorded macro n times |

> **Example:** `qa` starts recording into register `a`. Make your edits, press `q` to stop. Then `@a` replays it. `5@a` replays it 5 times.

> **When playback stops:** as in Neovim, a command that fails ends the macro, for example `h` in the first column, `f` with no match, a search that finds nothing or a text object that is not there. What ran before stays, and one `u` takes it all back. A count ends there too, so `100@a` with a macro that moves down stops on the last line, and a macro may call itself (`qa…@aq`) until a command fails. `.` and your own mappings stop the same way. `Ctrl+c` interrupts a macro that never fails.
>
> While recording, only what you type goes into the macro: `@b` and `.` are recorded as such, not the keys they play.
>
> **A macro is the text of its register**, as in Neovim: `"ap` puts what `qa` recorded, a later delete moves a macro in `"1` on to `"2`, and `@a` plays text you yanked into `a` (a yanked line ends in a line break, which moves down like `j`, or starts a new line while typing). Recording leaves the unnamed register alone. A key with no character, such as an arrow, is missing from the put text but is still played while the register is unchanged. `Ctrl+c` after `@` ends the macro it is in.

### Macro Lens

View and edit recorded macros as readable key notation instead of re-recording.

| Command | Action |
|---------|--------|
| `:Macros` | Open all recorded macros as notation in a read-only `[macros]` buffer |
| `:MacroEdit {a-z}` | Edit one register's notation in a `[macro-{register}]` scratch buffer; `:w` applies it back to the register (empty content clears it) |

> **Example:** after recording `qa`…`q`, run `:Macros` to see `@a  0f,ci"hello<Esc>j`. Typo in the macro? `:MacroEdit a`, fix the notation like any text, `:w`, and `@a` replays the corrected version. Newlines in the edit buffer are ignored, so long macros can be wrapped; a literal Enter is written as `<CR>`.

---

## Insert Mode

| Key | Action |
|-----|--------|
| `i` / `Insert` | Insert before cursor |
| `a` | Insert after cursor |
| `I` | Insert at first non-blank of line |
| `A` | Insert at end of line |
| `o` / `{n}o` | Open line(s) below; a count repeats the entered line |
| `O` / `{n}O` | Open line(s) above; a count repeats the entered line |
| `gi` | Go to last insert position and enter insert mode |

**While in Insert Mode:**

| Key | Action |
|-----|--------|
| `Esc` or `Ctrl+[` | Exit insert mode |
| `Home` / `End` | Move to the start / end of the line |
| `Ctrl+Home` / `Ctrl+End` | Move to the first line of the buffer / past the end of the last one |
| `Ctrl+Left` / `Ctrl+Right` or `Shift+Left` / `Shift+Right` | Move a word left / right |
| `PageDown` / `Shift+Down` | Scroll a page down and stay in Insert mode; with the completion popup open, move down a page in the popup instead |
| `PageUp` / `Shift+Up` | Scroll a page up and stay in Insert mode; with the completion popup open, move up a page in the popup instead |
| `Backspace` or `Ctrl+h` | Delete the character before the cursor, or in the indent go back a `shiftwidth` |
| `Del` | Delete the character under the cursor; at the end of a line, join the next one |
| `Enter` or `Ctrl+j` | Break the line, with autoindent |
| `Tab` | Insert to the next tab stop (accepts or moves through the popup or a snippet first) |
| `Insert` | Switch between Insert and Replace mode |
| `Ctrl+w` | Delete the word before the cursor, stopping first where the insert started, as a new undo step |
| `Ctrl+u` | Delete to where the insert started on this line, or else to the indent, as a new undo step |
| `Ctrl+t` | Increase indent of current line to the next multiple of the tab width |
| `Ctrl+d` | Decrease indent of current line to the previous multiple of the tab width |
| `Ctrl+a` | Insert previously inserted text |
| `Ctrl+r {reg}` | Insert contents of register, a carriage return in it as `Enter`; `Ctrl+r` `Ctrl+r`, `Ctrl+o` or `Ctrl+p` `{reg}` put the text without typing it |
| `Ctrl+o` | Run one Normal or Visual mode command, then go on inserting (or replacing) where it left the cursor |
| `Ctrl+v {key}` or `Ctrl+q {key}` | Insert the next key literally (e.g. `Ctrl+v` `Ctrl+y` inserts the `0x19` control character, `Ctrl+v` `Tab` a real tab) |
| `Ctrl+v {code}` | Insert a character by its code: `065`, `x41`, `o101`, `u20ac`, `U0001f600` |
| `Ctrl+g u` | Start a new undo step |
| `Ctrl+g j` / `Ctrl+g k` | Move down / up to the column the insert started at |
| `Ctrl+e` | Insert the character from the line below the cursor, by screen column (with the completion popup open, closes the popup instead) |
| `Ctrl+y` | Insert the character from the line above the cursor, by screen column (with the completion popup open, accepts the selected item instead) |

A move starts a new undo step, and `.` then repeats only the text typed after it.

**Copilot (if enabled):**

| Key | Action |
|-----|--------|
| `Ctrl+l` | Accept visible Copilot suggestion |
| `Alt+]` | Next visible Copilot suggestion |
| `Alt+[` | Previous visible Copilot suggestion |

---

## Replace Mode

Enter replace mode with `R`, or with `Insert` while inserting. Printable
characters overwrite existing text and extend the line when the cursor reaches
its end. During straight-line input, `Backspace` restores text overwritten in
the current session and a count repeats the entered text. Moving the cursor
cancels that restoration and counted replay history.

The Insert mode keys work here too; what they type replaces characters.

| Key | Action |
|-----|--------|
| `Esc` or `Ctrl+[` | Exit replace mode |
| `Backspace` | Restore the previous straight-line replacement, or navigate backward after cursor movement |
| `Ctrl+w` / `Ctrl+u` | Restore the replaced word / line the same way |
| `Enter` | Insert a newline and continue replacing |
| `Tab` | Replace one character with a tab, or the spaces up to the next tab stop |
| `Ctrl+r {reg}`, `Ctrl+a`, `Ctrl+y`, `Ctrl+e` | Replace with a register, the last inserted text, or the character above / below |
| `Insert` | Switch to Insert mode |
| `PageDown` / `Shift+Down` | Scroll a page down and continue replacing; a move starts a new undo step |
| `PageUp` / `Shift+Up` | Scroll a page up and continue replacing; a move starts a new undo step |

---

## Visual Mode

| Key | Action |
|-----|--------|
| `v` | Enter character-wise visual mode |
| `V` | Enter line-wise visual mode |
| `Ctrl+v` | Enter block visual mode |
| `{n}v` / `{n}V` / `{n}Ctrl+v` | Select an area n times the size of the last one an operator took, of the same kind; with none yet, n characters or lines |
| `gh` / `gH` / `g Ctrl+h` | Start characterwise / linewise / blockwise [Select mode](#select-mode) |

**While in Visual Mode:**

| Key | Action |
|-----|--------|
| `Esc` | Exit visual mode |
| `Ctrl+z` | Exit visual mode and suspend to the shell |
| `G` / `gg`, `{n}G` / `{n}gg` | Extend the selection to the last line / first line, or to line n, keeping the column |
| `{n}%` | Extend the selection to the line n percent into the file |
| `_` | Extend the selection to the first nonblank; a count moves to the count-th line starting at the cursor |
| `$` | Extend the selection to the end of the line, including the line break; a count goes that many lines down, counting the current one. `j` / `k` then stay at the line ends, and a block takes every line to its own end |
| `Ctrl+f` / `PageDown` / `Shift+Down` | Extend the selection one page down |
| `Ctrl+b` / `PageUp` / `Shift+Up` | Extend the selection one page up |
| `Ctrl+d` / `Ctrl+u` | Extend the selection half a page down / up; a count sets the number of lines, as in Normal mode |
| `f{char}` / `F{char}` | Extend the selection to the next / previous {char} on the current line |
| `t{char}` / `T{char}` | Extend the selection to just before / after the next / previous {char} on the current line |
| `;` / `,` | Repeat the last `f`/`F`/`t`/`T` in the same / opposite direction, also one made in Normal mode |
| `ge` / `gE` | Extend the selection back to the end of the previous word / WORD |
| `g_` / `gM` / `go` | Extend the selection to the last non-blank, the middle of the line's text, or byte {n} of the file |
| `gj` / `gk` | Extend the selection down / up a screen line, keeping the column |
| `g0` / `g^` / `g$` / `gm` | Extend the selection to the start, first non-blank, end or middle of the screen line |
| `H` / `M` / `L` | Extend the selection to the top, middle or bottom of the screen, keeping the column |
| `(` / `)` | Extend the selection to the previous / next sentence |
| `\|` | Extend the selection to screen column {n} |
| `Enter` / `+` / `-` | Extend the selection to the first nonblank of the next / next / previous line |
| `Space` / `Backspace` | Extend the selection right / left, wrapping across lines. The leader key does not start a sequence here |
| `/` / `?` | Search and extend the selection to the match; `Esc` in the prompt brings the old selection back |
| `n` / `N` | Extend the selection to the next / previous match |
| `gn` / `gN` | Extend the selection to the end of the next match / the start of the previous one |
| `[[` / `]]` / `][` / `[]` | Extend the selection to a section start or end |
| `[{` / `]}` / `[(` / `])` | Extend the selection to an unmatched brace or parenthesis |
| `[m` / `]m` / `[M` / `]M` | Extend the selection to a method/function start or end |
| `m{a-z}` / `m{A-Z}` | Set a mark at the cursor, keeping the selection |
| `'{mark}` / `` `{mark} `` | Extend the selection to a mark; a mark in another file ends Visual mode first |
| `zz` / `zt` / `zb` | Scroll the cursor line to the center, top or bottom; a count moves the selection end to that line first |
| `z.` / `z-` / `z<CR>` | The same as `zz` / `zb` / `zt`, then move to the first nonblank |
| `zh` / `zl` / `zH` / `zL` / `zs` / `ze` | Scroll the view sideways (wrap off) |
| `Ctrl+e` / `Ctrl+y` | Scroll the view down / up by a count of lines; the selection end moves only when it would leave the view |
| `Home` / `End` | Same as `0` / `$` |
| `Ctrl+n` / `Ctrl+p` | Same as `j` / `k` |
| `Ctrl+m` | Same as `Enter`; a terminal without enhanced keyboard support sends it as `Enter` |
| `Shift+Right` / `Shift+Left` | Same as `w` / `b`, also with `Ctrl` held too |
| `Ctrl+Right` / `Ctrl+Left` | Same as `W` / `B` |
| `Shift+Home` / `Shift+End` | Same as `Home` / `End` |
| `Ctrl+Home` | Same as `gg`; a count names the line |
| `Ctrl+End` | Extend the selection to the end of the last line, including the line break, or of the line a count names |
| `Ctrl+q` | Same as `Ctrl+v` |
| `Ctrl+g` | Switch to [Select mode](#select-mode) of the same kind, and back |
| `gh` / `gH` / `g Ctrl+h` | Switch to characterwise / linewise / blockwise [Select mode](#select-mode); the one of the current kind ends the selection |
| `"{register}` | Use that register for the next `d`, `x`, `c`, `s`, `y` or `p`, or their uppercase forms; any other command drops it |
| `d` | Delete selection |
| `D` | Delete selected lines (or from block left edge to line end in block mode) |
| `X` | Delete selected lines (or block in block mode) |
| `c` | Change selection |
| `C` | Change selected lines (or from block left edge to line end in block mode) |
| `R` | Change selected lines |
| `y` | Yank selection |
| `Y` | Yank selected lines (or block in block mode) |
| `gy` | Copy a reference to the selection for an AI prompt to the system clipboard: the file's absolute path and line numbers, then the selected text in a fenced code block with the file's language. Registers and marks stay as they are, and a count or register is ignored |
| `p` | Paste over selection; an empty register just deletes it. Whole lines pasted over part of a line split it, and a count puts that many copies |
| `P` | Paste over selection without changing the register |
| `gp` / `gP` | Paste over selection and leave the cursor after the pasted text |
| `]p` / `[p` / `]P` / `[P` | Paste over selection, shifting pasted lines to the indent of where they land |
| `~` | Toggle case of selection |
| `u` / `U` | Lowercase / uppercase selection |
| `gu` / `gU` / `g~` | Lowercase / uppercase / toggle case of selection |
| `g?` | ROT13 the selection |
| `gq` / `gw` | [Reflow](#reflowing-text) the selected lines; `gw` keeps the cursor on its text |
| `Ctrl+a` / `Ctrl+x` | Add 1 (or count) to / subtract it from the first number of each selected line, looking only inside the selection |
| `g Ctrl+a` / `g Ctrl+x` | The same, but each line with a number changes by one step more than the one before (1, 2, 3) |
| `K` / `{n}K` | Open the [man page](#man-pages) of the selected text, in section n with a count |
| `zf` | [Fold](#folds) the selected lines |
| `zo` / `zO` | Open the folds on the selected lines, one level / every level |
| `zc` / `zC` | Close the folds on the selected lines, one level / every level |
| `za` / `zA` | Open or close the fold at the cursor, one level / every level |
| `zd` / `zD` | Delete the folds on the selected lines, one level / with those inside |
| `r{char}` | Replace every selected character with {char}; `Enter` writes carriage return characters, or splits the lines in block mode |
| `Del` | Delete selection; after a count it drops the last digit |
| `J` / `gJ` | Join the selected lines with / without spaces, at least two |
| `=` | Re-indent the selected lines |
| `*` / `#` | Search forward / backward for the selected text |
| `o` | Swap to other end of selection |
| `O` | Swap to other corner in visual block mode |
| `I` | Insert at the start of the first selected line, or at the cursor when the selection goes up. In block mode, insert before the block on each selected line. A count types the text that many times |
| `A` | Append after the cursor (before it in the first column), or at the start of the last selected line when the selection goes up. In block mode, append after the block on each selected line. A count types the text that many times |
| `>` | Indent selection |
| `<` | Dedent selection |
| `gc` | Toggle comment on selection |
| `S{char}` | Surround selection with character |
| `q{a-z}` / `q` | Start / stop recording a macro |
| `@{a-z}` / `@@` / `Q` | Replay a macro, extending the selection; in linewise Visual mode the macro runs once on each selected line instead |
| `Ctrl+w {key}` | Window commands. Moving to a window on the same buffer keeps the selection; splitting, closing, or reaching another buffer ends Visual mode |
| `gv` | Reselect the last selection; in Visual mode, swap the current selection with it |
| `:` | Leave Visual mode and open the command line with the range `'<,'>`, the selected lines |
| `!` | [Filter](#filters) the selected lines through an external command |
| `@:` | Run the last Ex command on `'<,'>`; in linewise Visual mode, run it once on each selected line |

Any other key after `g`, `z`, `Z`, `[`, `]` or another two-key prefix does nothing, and Visual mode stays active.

`.` repeats a change made here on a selection of the same size at the cursor, ignoring any count: as many lines after `V`, the same screen width after `v` on one line, the same line count and end column over several lines, the same rows and columns for a block, and still to the line ends after `$`. Where the text is shorter, the selection shrinks to fit. After a paste over a selection `.` deletes that much, and after `P` it also leaves the registers alone. `gv`, `'<` and `'>` stay as they were.

### Man Pages

`K` on a selection runs `man` for the selected text and shows the page in a read-only window below, as Neovim's default `keywordprg` (`:Man`) does. `printf`, `printf(3)` and, with a count, `3K` on `printf` are understood; blanks around the text are ignored, and blanks inside it become `_` if the text is no page name as it stands. Text on several lines, text starting with `-` and names holding `/`, `\`, `$`, a backtick or `"` are refused. Normal mode `K` stays [hover](#lsp).

The window is named like `man://printf(1)`. `q` or `:q` closes it and the page goes with it; it cannot be edited or saved. A second `K`, also on a word in the page, shows the new page in the same window. Nevi waits up to 10 seconds for `man`, and `Ctrl+C` stops it. Where no `man` program is installed, such as on Windows, `K` says so.

---

## Select Mode

A selection that typed text replaces, as in Vim (`:h Select-mode`). The status line shows `SELECT`, `S-LINE` or `S-BLOCK`.

| Key | Action |
|-----|--------|
| `gh` / `gH` / `g Ctrl+h` | Start characterwise / linewise / blockwise Select mode from Normal mode; a count works as for `v`, `V` and `Ctrl+v` |
| A character or `Enter` (also `Ctrl+j`, `Ctrl+m`) | Delete the selection, start Insert mode and type it. A block gets the text on every line, as with `c` |
| `Backspace` / `Ctrl+h` / `Del` | Delete the selection and return to Normal mode |
| Arrows, `Home`, `End`, `PageUp`, `PageDown`, with or without `Shift` and `Ctrl` | Extend the selection, as in Visual mode |
| `Ctrl+n` / `Ctrl+p` | Extend the selection down / up |
| `Ctrl+d` / `Ctrl+u` / `Ctrl+f` / `Ctrl+b` / `Ctrl+e` / `Ctrl+y` | As in Visual mode |
| `Ctrl+g` | Switch to Visual mode |
| `Ctrl+o` | Run one Visual mode command, then come back to Select mode |
| `Ctrl+r {register}` | Put the text that typing or deleting removes into that register. The choice stays for later selections, as in Neovim |
| `Esc` / `Ctrl+c` / `Ctrl+[` | Leave Select mode |

Typing over a selection is one undo step, and `.` does it again on a selection of the same size. The replaced text goes where `c` would put it. `gv` brings the area back in Visual mode. `Tab` does not replace the selection.

`gh` also works after `Ctrl+o` in Insert mode, where the status line shows `(INSERT) SELECT` and typing goes back to Insert mode. A click leaves Select mode and dragging selects in Visual mode.

`[[keymap.visual]]` mappings apply here to the keys that type nothing, such as `Ctrl` combinations. A mapping on a character stays a Visual mode mapping, so that typing over a selection works.

---

## Text Objects

Text objects define regions of text. Use them with operators (`d`, `c`, `y`, etc.).

**Inner vs Around:**
- `i` = inner (just the content)
- `a` = around (content + delimiters/whitespace)

| Text Object | Description |
|-------------|-------------|
| `iw` / `aw` | Inner/around word |
| `iW` / `aW` | Inner/around WORD |
| `i"` / `a"` | Inner/around double quotes |
| `i'` / `a'` | Inner/around single quotes |
| `` i` `` / `` a` `` | Inner/around backticks |
| `i(` / `a(` | Inner/around parentheses (`i)` / `a)` work too) |
| `ib` / `ab` | Inner/around parentheses (alias) |
| `i{` / `a{` | Inner/around braces (`i}` / `a}` work too) |
| `iB` / `aB` | Inner/around braces (alias) |
| `i[` / `a[` | Inner/around brackets (`i]` / `a]` work too) |
| `i<` / `a<` | Inner/around angle brackets (`i>` / `a>` work too) |
| `ip` / `ap` | Inner/around paragraph |
| `is` / `as` | Inner/around sentence |
| `it` / `at` | Inner/around HTML/XML tag |
| `gc` | The [comment](#comment) lines around the cursor, after an operator only |

A count takes that many objects, typed before the operator, after it, or both: `d2aw`, `2daw`, `c3i(` (the third block out). In Visual mode the count works too (`v2iw`), and another object extends the selection: `viwiw`, `vi(i(`, `vitit`, `vipip`. `ip` and `ap` work on whole lines, and in Visual mode switch to linewise selection.

> **Examples:**
> - `ci"` - Change inside double quotes
> - `da(` - Delete around parentheses (including the parens)
> - `yiw` - Yank inner word

---

## Registers

Registers are like named clipboards. Prefix operations with `"{register}`, in Normal or Visual mode. A delete of more than one line is also kept in `"1`, whichever register you name.

A register keeps what kind of text it took: characters, whole lines or a block (`Ctrl+v`). A block is put back as a column: `p` starts after the cursor and `P` on it, short lines are padded with spaces, and lines are added at the end of the file as needed.

| Register | Description |
|----------|-------------|
| `"a` - `"z` | Named registers |
| `"A` - `"Z` | Append to named registers |
| `"+` | System clipboard |
| `"*` | Selection clipboard (same as `+` on macOS) |
| `"_` | Black hole (delete without saving) |
| `"0` | Last yank |
| `".` | Last inserted text |
| `"%` | Current filename |
| `":` | Last command |
| `"/` | Last search pattern |
| `"#` | Alternate filename |
| `"=` | Expression register |

`".`, `"%`, `":`, `"/` and `"=` can only be read: by `p`, `Ctrl+r` while typing and in prompts, and by `@` for `".` and `":`. A delete or yank into one is refused and changes nothing, `c` then only starting Insert mode.

> **Examples:**
> - `"ayy` - Yank line into register `a`
> - `"ap` - Paste from register `a`
> - `"+y` - Yank to system clipboard
> - `"+p` - Paste from system clipboard
> - `"_dd` - Delete line without saving to any register
> - `"=1+2*3<Enter>p` - Paste evaluated expression result

> **Expression register:** supports arithmetic (`+`, `-`, `*`, `/`, parentheses) and quoted string literals. An empty expression stands for the one before.

---

## LSP

Language Server Protocol features for code intelligence.

| Key | Action |
|-----|--------|
| `gd` | Go to definition |
| `gD` | Go to declaration |
| `gI` | Go to implementation |
| `gf` | Open file under cursor |
| `gx` | Open URL under cursor |
| `gr` | Find references (`PageUp` / `PageDown` move a page through the list) |
| `K` | Show hover documentation (`Ctrl+d` / `Ctrl+u` or `PageDown` / `PageUp` page through a long one). In [Visual mode](#visual-mode) `K` opens the [man page](#man-pages) of the selection |
| `gl` | Show diagnostic in floating window |
| `]d` | Go to next diagnostic |
| `[d` | Go to previous diagnostic |
| `[D` / `]D` | Go to the first / last diagnostic in the buffer |

**Via Leader:**
| Key | Action |
|-----|--------|
| `<leader>ca` | Code actions (`1`-`9` apply that one, `PageUp` / `PageDown` move a page) |
| `<leader>rn` | Rename symbol |
| `<leader>d` | Search all diagnostics |
| `<leader>D` | Show line diagnostic |

---

## Surround

Add, change, or delete surrounding pairs (quotes, brackets, etc.).

| Key | Action |
|-----|--------|
| `ds{char}` | Delete surrounding pair |
| `cs{old}{new}` | Change surrounding pair |
| `ys{motion}{char}` | Add surrounding pair |
| `yss{char}` / `{n}yss{char}` | Add surrounding pair around current line, or n lines |

`yss` and `{n}yss` put the pair around the text of the lines, from the first non-blank of the first line to the last non-blank of the last one. A linewise motion or text object (`ysj`, `ysk`, `ysG`, `ys2j`, `ysip`) puts each half on a line of its own, above and below, at the indent of the first line. In Rust, JavaScript, TypeScript, CSS, SCSS, JSON, TOML, HTML, Go, PHP and Swift files the new lines are then indented as `=` does.

The `{motion}` of `ys` can also be any [text object](#text-objects) with an optional count: `ysa"]`, `ys3iw)`.

**In Visual Mode:**
| Key | Action |
|-----|--------|
| `S{char}` | Surround selection |

> **Examples:**
> - `ds"` - Delete surrounding double quotes
> - `cs"'` - Change double quotes to single quotes
> - `ysiw"` - Surround word with double quotes
> - `yss)` - Surround entire line with parentheses
> - (Visual) `S]` - Surround selection with brackets

---

## Comment

Toggle comments on code.

| Key | Action |
|-----|--------|
| `gcc` | Toggle comment on current line |
| `gc{motion}` | Toggle comment with motion |
| `{operator}gc` | The `gc` text object: the run of comment lines around the cursor, as in `dgc`, `ygc`, `cgc` and `gcgc` (which uncomments the block) |

The `gc` text object ends at a line that is not a comment, blank lines included, takes whole lines, and ignores a count. Off a comment it covers nothing.

**In Visual Mode:**
| Key | Action |
|-----|--------|
| `gc` | Toggle comment on selection |

> **Examples:**
> - `gcc` - Comment/uncomment current line
> - `gcj` - Comment/uncomment current and next line

---

## Window Management

Split and navigate between windows.

| Key | Action |
|-----|--------|
| `Ctrl+w v` | Split window vertically |
| `Ctrl+w s` | Split window horizontally |
| `Ctrl+w n` | Open a new window with an empty buffer |
| `Ctrl+w q` | Close current window |
| `Ctrl+w c` | Close current window, but never the last one |
| `Ctrl+w o` | Close all other windows |
| `Ctrl+w d` | Show the diagnostics for the cursor line in a floating window, same as `gl` (`Ctrl+w Ctrl+d` does the same) |
| `Ctrl+w w` | Move to next window |
| `Ctrl+w W` | Move to previous window |
| `Ctrl+w p` | Move to the previously used window |
| `Ctrl+w t` | Move to the top-left window |
| `Ctrl+w b` | Move to the bottom-right window |
| `Ctrl+w h` | Move to window on the left |
| `Ctrl+w j` | Move to window below |
| `Ctrl+w k` | Move to window above |
| `Ctrl+w l` | Move to window on the right |
| `Ctrl+w =` | Make all windows equal size |
| `Ctrl+w +` | Increase current split height |
| `Ctrl+w -` | Decrease current split height |
| `Ctrl+w >` | Increase current split width |
| `Ctrl+w <` | Decrease current split width |
| `Ctrl+w _` | Maximize current split height |
| `Ctrl+w \|` | Maximize current split width |
| `Ctrl+w r` | Rotate windows down/right |
| `Ctrl+w R` | Rotate windows up/left |
| `Ctrl+w x` | Exchange current window with next |
| `Ctrl+w H` | Move current window to the far left |
| `Ctrl+w J` | Move current window to the bottom |
| `Ctrl+w K` | Move current window to the top |
| `Ctrl+w L` | Move current window to the far right |
| `Ctrl+h` / `Ctrl+j` / `Ctrl+k` / `Ctrl+l` | Move directly to neighboring windows |

> **Note:** Currently all splits share the same orientation (all vertical OR all horizontal). Mixed layouts like having one vertical split with a horizontal split inside it are not yet supported.

---

## Leader Key Mappings

The leader key is `Space` by default. Press `Space` followed by these keys:
Press `Space` by itself to show available continuations, keep typing to narrow
the popup, or press `Esc` or `Ctrl+c` to cancel. The popup lists every
continuation in as many columns as the window takes, and says how many are not
shown when the window is too small for all of them.

### Files & Navigation (Telescope-like)

| Key | Action |
|-----|--------|
| `<leader>w` | Save file |
| `<leader>q` | Quit |
| `<leader>e` | Toggle file explorer |
| `<leader>ff` | Find files (fuzzy finder) |
| `<leader>fg` | Live grep (search in files) |
| `<leader>fl` | Find lines in current buffer |
| `<leader>sw` | Search word under cursor |
| `<leader>j` | Labeled jump to visible text, the same as `s` ([details](#labeled-jump)) |
| `<leader>fb` | Find buffers |
| `<leader>ft` | Theme picker |
| `<leader>tt` | Terminal picker |
| `<leader>tn` | New terminal session |
| `<leader>tj` | Next terminal session |
| `<leader>tk` | Previous terminal session |
| `<leader>tr` | Rename active terminal session |
| `<leader>tx` | Kill active terminal session |
| `<leader>t1` - `<leader>t4` | Jump to terminal session 1-4 |

### Floating Terminal

| Key / Mouse | Action |
|-------------|--------|
| `Ctrl+\` | Toggle the active floating terminal |
| `Ctrl+Shift+T` | New terminal session |
| `Ctrl+Tab` | Next terminal session |
| `Ctrl+Shift+Tab` | Previous terminal session |
| `Ctrl+Shift+W` | Close current terminal session |
| `Shift+PageUp` | Scroll the terminal scrollback up a page; a program on the alternate screen, such as `less` or `vim`, gets the key instead |
| `Shift+PageDown` | Scroll the terminal scrollback down a page; a program on the alternate screen gets the key instead |
| Mouse wheel | Scroll terminal scrollback when the shell app is not using mouse reporting |
| Drag with mouse | Select visible terminal text |
| `y` | Copy the current terminal selection |
| `Ctrl+Shift+C` | Copy the current terminal selection |
| `Cmd+C` | Copy the current terminal selection when the outer terminal forwards the key to Nevi |
| `Esc` / `Ctrl+[` | Clear the current terminal selection |
| Terminal paste (`Cmd+V`, `Ctrl+Shift+V`, or terminal menu) | Paste into the shell; bracketed paste is used when the shell requests it |

> **Note:** Some terminal apps reserve `Cmd+C` for their own native Copy command, so Nevi may never receive that key. Use `y` or `Ctrl+Shift+C` when copying from a floating terminal selection. Terminal-focused session and scrollback shortcuts can be remapped under `[terminal.shortcuts]`; set a shortcut to `"none"` to disable it. Some outer terminals keep `Shift+PageUp` / `Shift+PageDown` for their own scrollback, so Nevi may never see them, and `scroll_page_up` and `scroll_page_down` can then be remapped.

> **Tip:** In the file finder or grep, press `Ctrl+t` to toggle a preview panel showing file contents.

### LSP

| Key | Action |
|-----|--------|
| `<leader>ca` | Code actions (`1`-`9` apply that one, `PageUp` / `PageDown` move a page) |
| `<leader>rn` | Rename symbol |
| `<leader>d` | Search diagnostics |
| `<leader>D` | Show line diagnostic |

### Git

| Key | Action |
|-----|--------|
| `<leader>gg` | Open lazygit |
| `<leader>gc` | Open Git changes picker |

### Harpoon-like Quick Files

| Key | Action |
|-----|--------|
| `<leader>m` | Add current file to harpoon |
| `<leader>h` | Open harpoon menu |
| `<leader>1` | Jump to harpoon slot 1 |
| `<leader>2` | Jump to harpoon slot 2 |
| `<leader>3` | Jump to harpoon slot 3 |
| `<leader>4` | Jump to harpoon slot 4 |

---

## Finder/Picker (Telescope-like)

When a finder popup is open (file finder, grep, buffers, etc.):

### All Pickers

| Key | Action |
|-----|--------|
| `Ctrl+j` / `Ctrl+n` / `Down` | Move to next result |
| `Ctrl+k` / `Ctrl+p` / `Up` | Move to previous result |
| `PageUp` | Move up a page of results |
| `PageDown` | Move down a page of results |
| `Enter` | Open selected file |
| `Esc` / `Ctrl+[` / `Ctrl+c` | Close finder |
| `Ctrl+t` | Toggle preview panel |
| `Ctrl+d` | Scroll preview down |
| `Ctrl+u` | Scroll preview up |

### Normal Mode (Harpoon, marks and terminal pickers only)

These three pickers open in Normal mode. `i`, or typing any character that has
no action here, starts filtering; there is no way back to Normal mode, and
`Esc` closes the picker. The other pickers have no Normal mode: what you type
goes into the search.

| Key | Action |
|-----|--------|
| `j` / `k` | Move down/up |
| `g` | Go to first result |
| `G` | Go to last result |
| `i` | Enter insert mode |
| `p` | Toggle preview |

### Harpoon/Marks Finder Actions

| Key | Action |
|-----|--------|
| `d` | Delete selected Harpoon item or mark |
| `K` | Move selected Harpoon item up |
| `J` | Move selected Harpoon item down |

---

## File Explorer

When the file explorer sidebar is focused:

| Key | Action |
|-----|--------|
| `Esc` / `Ctrl+[` / `q` | Close explorer |
| `j` / `Down` | Move down |
| `k` / `Up` | Move up |
| `gg` | Move to top |
| `G` | Move to bottom |
| `Ctrl+d` / `Ctrl+u` | Move half page down/up |
| `Ctrl+f` / `PageDown` | Move page down |
| `Ctrl+b` / `PageUp` | Move page up |
| `Enter` | Toggle directory or open file |
| `l` / `Right` | Expand directory or open file |
| `h` / `Left` | Collapse directory |
| `Tab` | Toggle expand/collapse |
| `W` | Collapse all directories |
| `R` | Refresh explorer and git status |
| `?` | Show the explorer key card (any key closes it) |
| `-` | Go to parent directory |
| `Ctrl+l` | Focus editor and keep explorer open |
| `>` | Widen explorer sidebar |
| `<` | Narrow explorer sidebar |
| `=` | Reset explorer sidebar width |
| `a` | Create file or directory |
| `r` | Rename selected item |
| `d` | Delete selected item (then `y` to delete, `n` or `Esc` to keep) |
| `/` | Search explorer |
| `Ctrl+w` / `Ctrl+u` | Delete previous word / delete to start in explorer search |
| `n` / `N` | Next/previous search match |
| `c` | Copy selected item |
| `x` | Cut selected item |
| `p` | Paste copied/cut item |

---

## Harpoon-like Quick Files

Quick file switching for frequently used files (inspired by [harpoon.nvim](https://github.com/ThePrimeagen/harpoon)).

| Key | Action |
|-----|--------|
| `]h` | Go to next harpoon file |
| `[h` | Go to previous harpoon file |

See [Leader Key Mappings](#leader-key-mappings) for adding files and jumping to slots.

---

## Start Screen

Launching `nevi` with nothing to edit shows the start screen: recent files
with their projects, harpoon pins, and key hints.

| Key | Action |
|-----|--------|
| `1` - `9` | Open the numbered recent file |
| `h` then `1` - `9` | Jump to that harpoon slot (same slots as `<leader>1`-`<leader>4`) |

Every other key behaves as normal — start typing, open the finder, or open a
file and the screen goes away on its own.

## Commands

Type `:` to enter command mode. Implemented commands include:

### Command-Line Editing

While typing an Ex command after `:`.

| Key | Action |
|-----|--------|
| `Ctrl+b` | Move to beginning of command line |
| `Ctrl+e` | Move to end of command line |
| `Ctrl+w` | Delete word before cursor |
| `Ctrl+u` | Delete from cursor to beginning of command line |
| `Ctrl+r {reg}` | Insert register contents |
| `Ctrl+v {key}` / `Ctrl+q {key}` | Insert the next key literally |
| `Ctrl+v {code}` | Insert a character by its code: `065`, `x41`, `o101`, `u20ac`, `U0001f600` |
| `Ctrl+k {char1}{char2}` | Insert a Vim-compatible digraph, for example `a:` -> `ä` |
| `Ctrl+d` | List command-line completions |
| `Ctrl+l` | Complete longest common command prefix |
| `Ctrl+a` | Insert all matching command completions |
| `Ctrl+f` | Open command-line window |
| `PageUp` / `Shift+Up` | Recall the older command from history, whatever is typed; with the command history window open, move up a page |
| `PageDown` / `Shift+Down` | Recall the newer command from history, whatever is typed; with the command history window open, move down a page |
| `Alt+r` | Toggle command history window |
| `Tab` | Accept the selected completion: a command name, or an option name after `:set` |
| `Shift+Tab` | Accept previous completion |
| `Ctrl+n` / `Ctrl+p` | Select next / previous popup item |

### Ranges

A range in front of a command says which lines it works on, as in `:2,5d` or `:%s/a/b/`. A range on its own goes to its last line, as `:12`, `:$`, `:+3` or `:/fn main/`.

| Keys | Action |
|------|--------|
| `{n}:` | Open the command line with a range of n lines from the cursor line: `.`, or `.,.+{n-1}` |

An address is one of:

- `12`: line 12
- `.`: the cursor line, which is also what a left out address means
- `$`: the last line
- `'a`, `'A`, `'<`, `'>`: the line of a mark in this file
- `/pat/`, `?pat?`: the next or previous line that matches
- `\/`, `\?`, `\&`: the next or previous match of the last search pattern, or the next one of the last `:s` pattern

Any of these can be followed by `+n`, `-n`, `+` or `-`. Addresses are separated by `,`, or by `;` to move the cursor to the first before the second is read. `%` stands for `1,$` and `*` for `'<,'>`.

A command that takes no range refuses one with an error and does nothing. `:w`, `:wq` and `:update` accept a range that covers the whole buffer; writing part of a buffer is not supported. A range that goes backwards, as in `:3,1d`, asks `Backwards range given, OK to swap (y/n)?` as Neovim does: `y` runs the command on the lines swapped round, `n`, `Esc` or `Ctrl+c` gives it up with the rest of the line, and other keys do nothing. A macro, `:normal` or a mapping answers with its next keys. Inside `:g` it is an error instead. A backwards range on its own goes to its second line without asking, and is an error when `|` follows it.

`|` separates commands on one line, as in `:s/a/b/|d`. `:g`, `:v`, `:normal`, `:!`, `:r !`, `:w !` and the project replace and terminal rename commands take the rest of the line, `|` included. Write `\|` for a `|` in a file name.

### Substitute

| Command | Action |
|---------|--------|
| `:s/{pattern}/{replacement}/[flags] [count]` | Substitute in the current line, or in a range |
| `:%s/{pattern}/{replacement}/[flags]` | Substitute in the entire file |
| `:s [flags] [count]` / `:&` | Repeat the last substitute, without its flags |
| `:&&` | Repeat the last substitute with its flags |
| `:~` | Repeat the last substitute with the last search pattern |

Another punctuation character can stand in for `/`, as in `:s#/api#/v2#`. In the replacement, `&` or `\0` is the match, `\1` to `\9` its groups, `~` the previous replacement, `\r` a new line, `\t` a tab, and `\u` `\U` `\l` `\L` `\e` `\E` change case. `\=` expressions are not supported.

Flags: `g` every match in a line, `c` confirm each one, `i` and `I` ignore or keep case, `n` only count, `e` no error when nothing matches, `p` `#` `l` show the last changed line, `&` first keeps the flags of the last substitute, `r` uses the last search pattern when repeating.

The `c` flag highlights each match and waits for a key: `y` replace, `n` skip, `a` replace this and all the rest, `l` replace this and stop, `q` or `Esc` stop, `Ctrl+e` and `Ctrl+y` scroll. One `u` takes back everything replaced.

### Line Commands

Each takes a range and, without one, works on the cursor line. Names can be cut short as in Vim, and each command is one undo step.

| Command | Action |
|---------|--------|
| `:d[elete] [x] [count]` | Delete lines, into register `x` |
| `:y[ank] [x] [count]` | Yank lines, into register `x` |
| `:m[ove] {address}` | Move lines below the address; `:m0` moves them to the top |
| `:t {address}` / `:co[py] {address}` | Copy lines below the address |
| `:j[oin][!] [count]` | Join lines; with `!` without adding spaces |
| `:>` / `:<` | Indent or dedent lines; repeat the sign for more levels |
| `:norm[al][!] {keys}` | Type Normal mode keys, once from the start of each line of the range |
| `:g/{pattern}/{command}` | Run the command on each line that matches (the whole file without a range) |
| `:g!/{pattern}/{command}` / `:v/{pattern}/{command}` | Run the command on each line that does not match |
| `:sor[t][!] [flags] [/pattern/]` | Sort lines (the whole file without a range): `!` reverse, `n` `f` `x` `o` `b` numbers, `i` ignore case, `u` drop repeats, `r` sort on the match |
| `:r[ead] [file]` | Put the lines of a file below the line; `:0r` puts them at the top |
| `:r[ead] !{command}` | Put what the command prints below the line |
| `:{range}!{command}` | [Filter](#filters) the lines through the command |

`Ctrl+C` stops a `:g` or `:normal` that runs long; one `u` takes back what it did.

### File Operations

`Ctrl-S` uses the same format/save policy as `:w`. Explicit-path writes (`:w path` / `:w! path`) and autosave skip formatting. Formatting requires `format_on_save = true`; formatter failure still saves. Write-and-quit commands never request or wait for LSP formatting.

`:w !{command}` (also `:write !`, `:w! !` and `:{range}w !`) sends the lines, with the line ends of the file, to a command that has the terminal as `:!` gives it: it can ask for a password, as in `:w !sudo tee %`, and what it prints stays on the screen until a key is typed. Enter, Space and `Ctrl+C` only go back to the editor; any other key is also taken as the next command. Nothing is saved, formatted or renamed, and the buffer stays as modified as it was. In the command `%` is the current file and `#` the alternate one, and `\%` and `\#` stay as they are; filename modifiers such as `%:p` are refused. A command that fails is reported with `shell returned {n}`. The space matters: `:w!sort` is not a command for the shell. `:w \!name` writes a file called `!name`.

| Command | Action |
|---------|--------|
| `:w` / `:write` | Format if enabled, then save; refuse external disk changes |
| `:w!` / `:write!` | Format if enabled, then overwrite external disk changes |
| `:wa` / `:wall` | Format if enabled and save each modified named buffer |
| `:up` / `:update` | Like `:w`, but only if the buffer is modified |
| `:w !{command}` | Run a shell command with the buffer on its standard input, writing no file |
| `:q` / `:quit` | Quit |
| `:q!` / `:quit!` / `ZQ` | Force quit (discard changes) |
| `:qa` / `:qall` | Quit all |
| `:qa!` / `:qall!` | Force quit all |
| `:wq` | Format with an external formatter if enabled, then save and quit; never wait for LSP |
| `:wqa` / `:wqall` / `:xall` | Format externally if enabled, save all modified named buffers, and quit |
| `:x` / `:exit` / `ZZ` | If modified, format externally if enabled and save; then quit |
| `:xa` | Format externally if enabled, save all modified named buffers, and quit all |
| `:sus` / `:suspend` / `:st` / `:stop` / `Ctrl+z` | Suspend to the shell; `fg` resumes |
| `:e {file}` / `:edit {file}` | Edit/open a file |
| `:pw` / `:pwd` | Show the current working directory |
| `:e!` / `:edit!` | Reload current file and discard changes |
| `:new {path}` / `:touch {path}` | Create a file, or open it if it already exists |
| `:rm` | Delete current file with confirmation (`:delete` deletes lines, as in Vim) |
| `:rm!` | Force delete current file |
| `:rename {path}` / `:mv {path}` | Rename current file |
| `:mkdir {path}` | Create directory |

### Navigation

| Command | Action |
|---------|--------|
| `:{range}` | Go to the last line of a [range](#ranges), as `:{n}` |
| `:FindFiles` / `:ff` / `:files` | Open file finder |
| `:LiveGrep` / `:grep` / `:rg` | Search in files |
| `:BufferSearch` / `:FindLines` / `:Lines` / `:bl` | Find lines in current buffer |
| `:SearchWord` / `:sw` | Search word under cursor |
| `:Jump` / `:jump` | Start labeled jump mode, the same as `s` |
| `:FindBuffers` / `:fb` / `:buffers` | Open buffer finder |
| `:FindDiagnostics` / `:diag` / `:fd` | Open diagnostics finder |
| `:DiagnosticFloat` / `:df` / `:linediag` | Show diagnostics for cursor line |
| `:GitChanges` / `:gitchanges` / `:changes` / `:gc` | Open changed Git files picker with diff preview; `Enter` opens the selected file |
| `:Explorer` / `:ex` | Toggle file explorer |
| `:Explore` / `:Ex` | Open file explorer |

### Buffers

| Command | Action |
|---------|--------|
| `:bn` / `:bnext` / `:n` / `:next` | Next buffer |
| `:bp` / `:bprev` / `:N` / `:prev` | Previous buffer |
| `:bfirst` / `:bf` / `:brewind` / `:br` | First buffer |
| `:blast` | Last buffer |
| `Ctrl+^` | Switch to the alternate buffer, the one this window showed last (reopens it if closed) |
| `[b` / `]b` | Previous / next buffer, a count moves several |
| `[B` / `]B` | First / last buffer. With a count, go to that 1-based position in the buffer list. An out-of-range count reports `E86: Buffer {count} does not exist` and stays put. |
| `:bd` / `:bdelete` | Close current buffer (fails if unsaved) |
| `:bd!` / `:bdelete!` | Force close current buffer |

> **Note:** The alternate file is tracked once for the whole editor, not per window like Vim, so switching buffers in one split also changes what `Ctrl+^` and the `"#` register point at in the other.

### Splits

| Command | Action |
|---------|--------|
| `:vs` / `:vsplit` | Vertical split |
| `:sp` / `:split` | Horizontal split |
| `:only` / `:on` | Close all other panes |

### Search

| Command | Action |
|---------|--------|
| `:noh` / `:nohlsearch` | Clear search highlights |
| `:ProjectReplace/{pattern}/{replacement}/[g]` / `:PReplace/{pattern}/{replacement}/[g]` | Preview project-wide literal replace in a read-only `[project-replace]` buffer |
| `:ProjectReplaceApply` / `:PReplaceApply` | Apply the last project replace preview |

`ProjectReplace` is preview-first. It does not change files until
`:ProjectReplaceApply` is run. A file that is open in a buffer is changed in
that buffer as one undo step and left unsaved (use `:wa`); other files are
written to disk. V1 uses literal matching, respects the file finder ignore
settings, skips non-UTF-8 files, and blocks apply if a matched file has unsaved
changes, is open read-only, or changed after the preview was created. Use
an alternate delimiter such as `#` when the pattern or replacement contains `/`,
for example `:ProjectReplace#/api/v1#/api/v2#g`.

### LSP

| Command | Action |
|---------|--------|
| `:Format` / `:format` | Format current document |
| `:rn [name]` / `:lsprename [name]` | Rename symbol |
| `:codeaction` / `:ca` | Show code actions |
| `:ToolInstall` / `:LspInstall` | Open read-only `[tool-installer]` report with missing LSP/tool install commands |
| `:LspRestart` / `:lsprestart` | Restart the current file's language server |

### Other

| Command | Action |
|---------|--------|
| `:Themes` | Open theme picker (`PageUp` / `PageDown` move a page) |
| `:Keymaps` / `:keys` | Open the searchable keybinding cheatsheet |
| `:MarkdownPreview` / `:mdp` | Open a rendered Markdown reader for the current `.md` file (`j`/`k`, `Ctrl+d`/`Ctrl+u`, `PageDown`/`PageUp`, `g`/`G`, `q`) |
| `:set mouse` / `:set nomouse` / `:set mouse=` | Turn mouse capture on or off for the session |
| `:set signcolumn={auto,yes,no}` / `:set scl=...` | Show the git/diagnostic gutter always, only while a sign exists, or never |
| `:set number` / `:set nu` | Show line numbers. `:set nonumber` hides them, `:set number!` or `:set invnumber` flips the setting |
| `:set relativenumber` / `:set rnu` | Relative line numbers, with the same `no`, `!`, and `inv` forms |
| `:set wrap` | Soft wrap, with the same `no`, `!`, and `inv` forms |
| `:set wrapwidth={window,n}` | Where soft wrap breaks lines: at the window edge, or at column `n` when the window is wider. Does not turn `wrap` on or off |
| `:set cursorline` / `:set cul` | Highlight the cursor row, with the same `no`, `!`, and `inv` forms |
| `:set bufferline` / `:set nobufferline` | Show or hide the bufferline for the session, with the same `!` and `inv` forms |
| `:set ignorecase` / `:set ic` | Ignore case in `/`, `?`, `n`, `N`, `*`, `#` and `:s` patterns, with the same `no`, `!`, and `inv` forms |
| `:set smartcase` / `:set scs` | With `ignorecase` on, a typed pattern that has an uppercase letter matches case. `*` and `#` are not affected. Same `no`, `!`, and `inv` forms |
| `:set transparent` / `:set notransparent` | Keep the terminal's background, or paint the theme's, for the session, with the same `!` and `inv` forms |
| `:set tabstop={n}` / `:set ts={n}` | Tab width |
| `:set scrolloff={n}` / `:set so={n}` | Lines kept visible above and below the cursor |
| `:set fillchars=eob:{c}` / `:set fcs=...` | Character drawn on rows past the end of the file, like `eob:~`. `eob:\ ` is a blank, and `:set fcs=` goes back to the UI style's default |
| `:set fileformat={unix,dos}` / `:set ff=...` | Change the line ends the current file is written with, LF or CRLF. `:set ff?` shows which it has |
| `:set {option}?` | Show an option's current value. Several options can follow one `:set`, like `:set nu rnu so=3` |
| `:Theme {name}` / `:theme {name}` / `:colorscheme {name}` | Set theme |
| `:LazyGit` / `:lg` | Open lazygit |
| `:checkhealth` / `:CheckHealth` / `:Health` | Open read-only `[health]` report with config, keymap, profiling, LSP, and external tools |
| `:FlightRecorder` / `:WhySlow` / `:flight` | Open read-only `[flight-recorder]` report with recent in-memory timing events |
| `:ConfigOpen` / `:ConfigEdit` / `:config` | Open the user config file, creating it first if needed |
| `:ConfigDefaults` / `:defaults` | Open read-only `[config-defaults]` buffer with latest built-in default config |
| `:!{command}` | Run external shell command |
| `:Terminal` / `:term` | Toggle floating terminal |
| `:TerminalNew [name]` / `:termnew [name]` | Create floating terminal session |
| `:TerminalNext` / `:termnext` | Switch to next floating terminal session |
| `:TerminalPrev` / `:termprev` | Switch to previous floating terminal session |
| `:TerminalList` / `:termls` | List floating terminal sessions |
| `:Terminals` / `:termmenu` | Open floating terminal session picker (`Enter` selects, `d` kills, `n` creates, `r` renames) |
| `:TerminalSelect {n}` / `:termsel {n}` | Select floating terminal session |
| `:TerminalRename` / `:termrename` | Prefill a rename command for the active terminal session |
| `:TerminalRename [n] {name}` / `:termrename [n] {name}` | Rename active terminal or terminal session `n` |
| `:TerminalKill` / `:termkill` | Kill floating terminal |
| `:CopilotAuth` / `:Copilot` | Sign in to Copilot |
| `:CopilotSignOut` | Sign out of Copilot |
| `:CopilotStatus` | Show Copilot status |
| `:CopilotToggle` | Toggle Copilot |
| `:marks` | Show marks picker |
| `:delmarks {m}` / `:delm {m}` | Delete marks |
| `:delmarks!` / `:delm!` | Delete all local lowercase marks |
| `:HarpoonAdd` | Add to harpoon |
| `:HarpoonMenu` | Open harpoon menu |
| `:Harpoon1` - `:Harpoon4` | Jump to harpoon slot |

---

## Missing a keybind?

If there's a vim keybind you use that's not implemented, please [open an issue](https://github.com/anthonyamaro15/nevi/issues) and we'll prioritize adding it!
