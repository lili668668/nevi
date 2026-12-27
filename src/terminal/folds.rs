//! The row of a closed fold: the signs and number of its first line, then
//! Neovim's 'foldtext' filled to the pane's width.

use std::io::Write;

use crossterm::{
    execute,
    style::{Attribute, Color, SetAttribute, SetBackgroundColor, SetForegroundColor},
};

use super::{
    INACTIVE_PANE_TEXT_KEEP, Terminal, fade_toward, line_number_color, pane_text_color,
    severity_flags,
};
use crate::editor::{ClosedFolds, Editor, Pane};
use crate::screen_column;

/// Neovim's default 'fillchars' `fold` item.
const FILL: char = '·';

/// A closed fold as one pane shows it.
pub(super) struct FoldRow {
    /// Its first and last line.
    pub(super) lines: (usize, usize),
    pub(super) level: usize,
    /// Screen rows between it and the cursor's.
    pub(super) distance: usize,
    pub(super) on_cursor: bool,
    /// The Visual area takes some of its lines.
    pub(super) selected: bool,
}

impl FoldRow {
    /// The closed fold holding `line`, in a pane with the Visual area
    /// `visual`, given as `get_visual_range` gives it.
    pub(super) fn of(
        folds: &ClosedFolds,
        line: usize,
        pane: &Pane,
        is_active: bool,
        visual: Option<(usize, usize, usize, usize)>,
    ) -> Self {
        let lines = folds.containing(line).unwrap_or((line, line));
        let (first, last) = lines;
        FoldRow {
            lines,
            level: folds.level(line),
            distance: folds.row_of(line).abs_diff(folds.row_of(pane.cursor.line)),
            on_cursor: is_active && (first..=last).contains(&pane.cursor.line),
            selected: visual.is_some_and(|(start, _, end, _)| start <= last && end >= first),
        }
    }
}

impl Terminal {
    /// Draw `fold` on the row the terminal cursor is at.
    pub(super) fn render_fold_row(
        &mut self,
        editor: &Editor,
        pane: &Pane,
        is_active: bool,
        fold: FoldRow,
    ) -> anyhow::Result<()> {
        let theme = editor.theme();
        let buffer = &editor.buffer_at(pane.buffer_idx).unwrap();
        let (first, _) = fold.lines;
        let editor_bg = theme.ui.background;
        let editor_fg = pane_text_color(theme, is_active);
        execute!(
            self.stdout,
            SetAttribute(Attribute::Reset),
            SetBackgroundColor(editor_bg),
            SetForegroundColor(editor_fg)
        )?;

        let diagnostics = match is_active.then(|| editor.current_buffer_uri()).flatten() {
            Some(uri) => editor.diagnostics_for_line_cached(first, &uri),
            None => Vec::new(),
        };
        let flags = severity_flags(&diagnostics);
        if editor.sign_column_width(pane.buffer_idx) > 0 {
            let git_status = buffer
                .path
                .as_ref()
                .filter(|_| is_active)
                .and_then(|path| editor.git_status_for_line_in_file(path, first));
            self.render_sign_cells(editor, theme, git_status, flags, editor_fg, editor_bg)?;
        }
        if editor.settings.editor.line_numbers {
            let number = match editor.settings.editor.relative_numbers && fold.distance > 0 {
                true => fold.distance,
                false => first + 1,
            };
            let width = buffer.addressable_line_count().to_string().len().max(3);
            execute!(
                self.stdout,
                SetForegroundColor(line_number_color(theme, flags, fold.on_cursor))
            )?;
            write!(self.stdout, "{number:>width$} ")?;
        }

        let foreground = match editor.labeled_jump.is_some() {
            true => Color::DarkGrey,
            false if is_active => theme.ui.folded_fg,
            false => fade_toward(
                theme.ui.folded_fg,
                theme.ui.solid.editor,
                INACTIVE_PANE_TEXT_KEEP,
            ),
        };
        let background = match fold.selected {
            true => theme.ui.selection,
            false => theme.ui.folded_bg,
        };
        execute!(
            self.stdout,
            SetForegroundColor(foreground),
            SetBackgroundColor(background)
        )?;
        let width =
            usize::from(pane.rect.width).saturating_sub(editor.gutter_width(pane.buffer_idx));
        let text = editor.closed_fold_text(pane.buffer_idx, fold.lines, fold.level);
        write!(self.stdout, "{}", filled(&text, width))?;
        execute!(
            self.stdout,
            SetForegroundColor(editor_fg),
            SetBackgroundColor(editor_bg)
        )?;
        Ok(())
    }
}

/// `text` cut to `width` cells, or filled up to them.
fn filled(text: &str, width: usize) -> String {
    let mut shown = String::new();
    let mut column = 0;
    for cell in screen_column::cells(text.chars(), 0, 1) {
        if cell.column + cell.width > width {
            break;
        }
        shown.push(cell.ch);
        column = cell.column + cell.width;
    }
    shown.extend(std::iter::repeat_n(FILL, width - column));
    shown
}

#[cfg(test)]
mod tests {
    use super::filled;

    #[test]
    fn fold_text_fills_the_cells_it_is_given() {
        assert_eq!(filled("ab", 5), "ab···");
        assert_eq!(filled("abcdef", 4), "abcd");
        assert_eq!(filled("a中b", 2), "a·");
        assert_eq!(filled("a中", 3), "a中");
        assert_eq!(filled("e\u{301}x", 3), "e\u{301}x·");
        assert_eq!(filled("ab", 0), "");
    }
}
