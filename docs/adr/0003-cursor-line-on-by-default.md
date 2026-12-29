---
status: accepted
---

# The cursor line is highlighted by default

Nevi now paints the theme's `cursor_line` color behind the cursor's row without being asked. Neovim ships with `cursorline` off, so this is a deliberate difference: the point is finding the cursor at a glance. `cursor_line = false` under `[editor]` in config.toml turns it off for good, and `:set nocul` for the current session.

The highlight changes the background and never a text color. Unused code and the text a labeled jump dims are mixed toward the theme's background on the cursor line as on every other line. As in Neovim, the background is not drawn while a Visual or Select selection is shown, so the selection is the only thing marked.

The price is lower text contrast on that row: comments in `monokai` have a contrast ratio of 3.03 on the theme's background and 2.23 on its cursor line. Several themes also pick a cursor line that hardly shows on their own background: 1.07 in `onedark`, the default theme, and 1.36 in `monokai`. We accept both and keep the theme colors as they are.

## Considered Options

- An underline instead of a background. Rejected because it runs into `_` in code and into the underlines that mark errors and deprecated code.
- Brighter theme colors, so the row stands out more. Rejected because it lowers text contrast further.
- Off by default, as in Neovim. Rejected because people who don't know the option never see it.

## What this changes going forward

- Anything new that draws on the cursor's row may take its background from the cursor line, but not its text color. The line number is the exception: it keeps its brighter `line_number_active` color there, also in Visual mode.
