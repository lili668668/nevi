---
status: accepted
---

# The terminal's background shows through by default

Nevi used to paint the theme's background on every cell, which hid the terminal's own color, translucency and background image, and left a dark editor on screen after the terminal switched to light. It now paints no background of its own: every surface is sent as the terminal's default (SGR 49), in the text area, the explorer, the statusline, the bufferline, every popup and the floating terminal. What marks something out, such as the cursor line, selections, search matches and the colored statusline blocks, is still painted.

The price is that text colors can now clash with the background behind them, because each theme picked them for its own. Measured as contrast ratios, where 4.5 is the usual minimum for body text, the default `onedark` foreground is 2.13 on white, the other 15 dark bundled themes range from 1.07 to 3.16 on white, and `github-light` is 1.33 on black. We accept this. The way out is to switch to a theme that matches the terminal, or to set `transparent = false` under `[theme]` in config.toml, or `:set notransparent` for the current session.

## Considered Options

- Ask the terminal for its background color with OSC 11 and paint that. Rejected: in most terminals a painted color covers translucency and background images, a color change mid-session would need another query, and crossterm 0.28 does not parse OSC replies, so a late one would arrive as keystrokes and run in Normal mode.
- Off by default, opt-in. Rejected because what was asked for is an editor that follows the terminal out of the box.
- Transparent text area only. Rejected because the explorer, the statusline and the popups would be left as blocks of a color that matches nothing around them.

## What this changes going forward

- Popup borders and the explorer separator use the theme's `line_number` color while transparent. The border colors were picked against the theme's background and can all but vanish on another: `onedark`'s popup border is 1.19 against its own, `line_number` 2.32.
- Faded text (unfocused splits, unused code, the labeled jump) is still mixed toward the theme's background, the only real color Nevi knows. In a terminal of the opposite shade the fade raises contrast instead of lowering it.
- Anything that uses a background color as a text color, or mixes with one, has to take it from `UiColors::solid`. The painted fields are `Color::Reset` while transparent, which as a text color means the terminal's default text color.
- The option is `transparent`, not `background`, because Vim's `background` means dark or light.
