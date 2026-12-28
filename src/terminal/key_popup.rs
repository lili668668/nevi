//! The popup above the status line that lists the keys which can follow the
//! leader key or `g`, in as many columns as the window takes.

use std::io::Write;

use crossterm::style::{ResetColor, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{self, ClearType};
use crossterm::{cursor, execute, queue};

use super::{Terminal, draw_popup_bottom_border, draw_popup_top_border};
use crate::editor::Editor;
use crate::finder::row::{cell_width, text_width};

/// Columns are no wider than this while more of them fit across the window.
const COMFORTABLE_COLUMN_CELLS: usize = 32;
/// Columns are squeezed down to this to list everything.
const NARROWEST_COLUMN_CELLS: usize = 18;

struct KeyPopup {
    title: String,
    flat_title: String,
    items: Vec<(String, String)>,
}

/// How many columns and rows the popup takes, and how many items it lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Grid {
    columns: usize,
    rows: usize,
    listed: usize,
}

fn grid(count: usize, widest_item: usize, width: usize, max_rows: usize) -> Grid {
    let comfortable = widest_item.clamp(1, COMFORTABLE_COLUMN_CELLS);
    let mut columns = (width / comfortable).max(1);
    if columns.saturating_mul(max_rows) < count {
        let most = (width / NARROWEST_COLUMN_CELLS).max(1);
        columns = columns.max(count.div_ceil(max_rows).min(most));
    }
    let rows = count.div_ceil(columns).min(max_rows);
    if rows.saturating_mul(columns) >= count {
        Grid {
            columns: count.div_ceil(rows),
            rows,
            listed: count,
        }
    } else {
        Grid {
            columns,
            rows,
            listed: (rows * columns).saturating_sub(1),
        }
    }
}

/// `text` cut with "..." or padded to exactly `width` cells.
fn fit_cells(text: &str, width: usize) -> String {
    let cut = text_width(text) > width;
    let dots = if cut && width > 3 { "..." } else { "" };
    let budget = width - dots.len();
    let mut fitted = String::new();
    let mut used = 0;
    for ch in text.chars() {
        if used + cell_width(ch) > budget {
            break;
        }
        used += cell_width(ch);
        fitted.push(ch);
    }
    fitted.push_str(dots);
    used += dots.len();
    fitted.extend(std::iter::repeat_n(' ', width - used));
    fitted
}

/// The text of each row, every one `width` cells.
fn popup_lines(items: &[(String, String)], width: usize, max_rows: usize) -> Vec<String> {
    let widest_key = items.iter().map(|(key, _)| text_width(key)).max();
    let widest_description = items.iter().map(|(_, text)| text_width(text)).max();
    let widest_item = 3 + widest_key.unwrap_or(0) + widest_description.unwrap_or(0);
    let grid = grid(items.len(), widest_item, width, max_rows);

    let mut lines = vec![String::new(); grid.rows];
    let mut left = 0;
    for column in 0..grid.columns {
        let right = width * (column + 1) / grid.columns;
        let cells = right - left;
        left = right;

        let first = column * grid.rows;
        let listed = items
            .get(first.min(grid.listed)..(first + grid.rows).min(grid.listed))
            .unwrap_or_default();
        let key_cells = listed.iter().map(|(key, _)| text_width(key)).max();
        let key_cells = key_cells.unwrap_or(0);
        for (row, line) in lines.iter_mut().enumerate() {
            let text = match listed.get(row) {
                Some((key, description)) => {
                    let pad = " ".repeat(key_cells - text_width(key));
                    format!("  {key}{pad} {description}")
                }
                None if first + row == grid.listed && grid.listed < items.len() => {
                    format!("  +{} more", items.len() - grid.listed)
                }
                None => String::new(),
            };
            line.push_str(&fit_cells(&text, cells));
        }
    }
    lines
}

impl KeyPopup {
    fn of(editor: &Editor) -> Option<Self> {
        let hints = editor.g_popup_items();
        if !hints.is_empty() {
            return Some(Self {
                title: "g".to_string(),
                flat_title: "[g]".to_string(),
                items: hints
                    .iter()
                    .map(|hint| (hint.key.clone(), hint.description.clone()))
                    .collect(),
            });
        }

        let items = editor.leader_popup_items();
        let prefix = editor.leader_sequence.as_deref()?;
        if items.is_empty() {
            return None;
        }
        let title = format!("<leader>{prefix}");
        Some(Self {
            flat_title: format!("[LEADER {title}]"),
            title,
            items: items
                .into_iter()
                .map(|item| {
                    let key = if item.has_children {
                        format!("{} +", item.key)
                    } else {
                        item.key
                    };
                    let mut description = if item.description == "prefix" {
                        "more...".to_string()
                    } else {
                        item.description
                    };
                    if item.is_exact && item.has_children && !description.is_empty() {
                        description.push_str(" (more)");
                    }
                    (key, description)
                })
                .collect(),
        })
    }
}

impl Terminal {
    pub(super) fn has_key_popup(editor: &Editor) -> bool {
        !editor.g_popup_items().is_empty() || !editor.leader_popup_items().is_empty()
    }

    /// Render the keys that can follow above the status line.
    pub(super) fn render_key_popup(&mut self, editor: &Editor) -> anyhow::Result<()> {
        let Some(popup) = KeyPopup::of(editor) else {
            return self.clear_key_popup_area(editor);
        };

        let status_row = editor.term_height.saturating_sub(2);
        let term_width = editor.term_width as usize;
        let minimal = editor.settings.resolved_ui_style().is_minimal();
        // Rich wraps the list in a bordered box (top border with title +
        // bottom border); minimal keeps the flat one-row header.
        let chrome_rows = if minimal { 1 } else { 2 };
        if term_width < 12 || usize::from(status_row) < chrome_rows + 1 {
            self.key_popup_rect = None;
            return Ok(());
        }

        // Side borders in rich mode shrink the usable row width by two.
        let content_width = if minimal { term_width } else { term_width - 2 };
        let max_rows = usize::from(status_row) - chrome_rows;
        let lines = popup_lines(&popup.items, content_width, max_rows);

        let total_rows = (lines.len() + chrome_rows) as u16;
        let popup_top_row = status_row.saturating_sub(total_rows);
        self.key_popup_rect = Some((popup_top_row, total_rows));

        let glyphs = editor.ui_glyphs();
        let theme = editor.theme();
        let popup_fg = theme.ui.foreground;
        let popup_bg = theme.ui.popup_bg;
        let border_color = theme.ui.popup_border;

        execute!(
            self.stdout,
            cursor::MoveTo(0, popup_top_row),
            terminal::Clear(ClearType::CurrentLine)
        )?;
        if minimal {
            let header = format!("{} Esc:cancel", popup.flat_title);
            execute!(
                self.stdout,
                SetForegroundColor(theme.ui.statusline_mode_normal),
                SetBackgroundColor(theme.ui.statusline_bg)
            )?;
            terminal_print!(
                self,
                "{}",
                fit_cells(&Self::truncate_inline(&header, term_width), term_width)
            );
        } else {
            let title = format!(" {}{} ", glyphs.leader_title_icon, popup.title);
            draw_popup_top_border(
                &mut self.stdout,
                glyphs,
                term_width,
                &title,
                " Esc:cancel ",
                border_color,
                theme.ui.finder_prompt,
                theme.ui.line_number,
                popup_bg,
            )?;
        }
        execute!(self.stdout, ResetColor)?;

        for (row, line) in (popup_top_row + 1..).zip(&lines) {
            execute!(
                self.stdout,
                cursor::MoveTo(0, row),
                terminal::Clear(ClearType::CurrentLine)
            )?;
            if !minimal {
                queue!(
                    self.stdout,
                    SetForegroundColor(border_color),
                    SetBackgroundColor(popup_bg)
                )?;
                write!(self.stdout, "\u{2502}")?;
            }
            execute!(
                self.stdout,
                SetForegroundColor(popup_fg),
                SetBackgroundColor(popup_bg)
            )?;
            terminal_print!(self, "{}", line);
            if !minimal {
                queue!(self.stdout, SetForegroundColor(border_color))?;
                write!(self.stdout, "\u{2502}")?;
            }
            execute!(self.stdout, ResetColor)?;
        }

        if !minimal {
            let row = popup_top_row + total_rows - 1;
            execute!(
                self.stdout,
                cursor::MoveTo(0, row),
                terminal::Clear(ClearType::CurrentLine)
            )?;
            draw_popup_bottom_border(&mut self.stdout, glyphs, term_width, border_color, popup_bg)?;
            execute!(self.stdout, ResetColor)?;
        }

        Ok(())
    }

    pub(super) fn clear_key_popup_area(&mut self, editor: &Editor) -> anyhow::Result<()> {
        let Some((top_row, rows)) = self.key_popup_rect.take() else {
            return Ok(());
        };

        let max_row = editor.term_height.saturating_sub(1);
        let end_row = top_row.saturating_add(rows).min(max_row);
        for row in top_row..end_row {
            execute!(
                self.stdout,
                cursor::MoveTo(0, row),
                terminal::Clear(ClearType::CurrentLine)
            )?;
        }
        execute!(self.stdout, ResetColor)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_takes_more_columns_only_when_the_rows_run_out() {
        let fits = grid(8, 25, 78, 20);
        assert_eq!((fits.columns, fits.rows, fits.listed), (3, 3, 8));

        let squeezed = grid(44, 60, 78, 20);
        assert_eq!(
            (squeezed.columns, squeezed.rows, squeezed.listed),
            (3, 15, 44)
        );

        let cut = grid(44, 60, 38, 6);
        assert_eq!((cut.columns, cut.rows, cut.listed), (2, 6, 11));
    }

    #[test]
    fn popup_lines_are_exactly_as_wide_as_asked() {
        let items: Vec<(String, String)> = (0..30)
            .map(|index| (format!("{index}"), "開啟檔案 and more text".to_string()))
            .collect();

        for width in [10, 17, 40, 78, 158] {
            for max_rows in [1, 2, 7, 40] {
                for line in popup_lines(&items, width, max_rows) {
                    assert_eq!(text_width(&line), width, "{width} {max_rows} {line:?}");
                }
            }
        }
    }
}
