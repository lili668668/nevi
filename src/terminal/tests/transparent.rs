//! `[theme] transparent`: every surface keeps the terminal's own background,
//! while highlights, text colors and the opaque look stay as they were.

use super::{
    AlacrittyConfig, AlacrittyTerm, Column, INACTIVE_PANE_TEXT_KEEP, Line, ReplayDimensions,
    SharedOutput, Terminal, UNNECESSARY_TEXT_KEEP, VoidListener, VteProcessor, diagnostic,
    execute_command, fade_toward, handle_key, render_editor_to_string, unique_temp_dir,
};
use crate::commands::Command;
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crate::lsp::types::{CompletionItem, CompletionKind, DiagnosticSeverity, DiagnosticTags};
use crate::lsp::{CodeActionItem, Location, ParameterInfo, SignatureHelpResult, SignatureInfo};
use crate::theme::Theme;
use alacritty_terminal::vte::ansi::{Color as AnsiColor, NamedColor};
use crossterm::style::Color;
use std::path::PathBuf;

pub(super) const COLS: u16 = 100;
pub(super) const ROWS: u16 = 30;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cell {
    pub(super) ch: char,
    pub(super) fg: Color,
    pub(super) bg: Color,
}

pub(super) type Screen = Vec<Vec<Cell>>;

fn color(color: AnsiColor) -> Color {
    match color {
        AnsiColor::Spec(rgb) => Color::Rgb {
            r: rgb.r,
            g: rgb.g,
            b: rgb.b,
        },
        AnsiColor::Indexed(index) => Color::AnsiValue(index),
        AnsiColor::Named(NamedColor::Foreground | NamedColor::Background) => Color::Reset,
        AnsiColor::Named(named) => Color::AnsiValue(named as u8),
    }
}

pub(super) fn replay(bytes: &str) -> Screen {
    let dimensions = ReplayDimensions {
        rows: ROWS as usize,
        cols: COLS as usize,
    };
    let mut term = AlacrittyTerm::new(AlacrittyConfig::default(), &dimensions, VoidListener);
    let mut processor: VteProcessor = VteProcessor::new();
    processor.advance(&mut term, bytes.as_bytes());
    (0..ROWS as usize)
        .map(|row| {
            (0..COLS as usize)
                .map(|col| {
                    let cell = &term.grid()[Line(row as i32)][Column(col)];
                    Cell {
                        ch: cell.c,
                        fg: color(cell.fg),
                        bg: color(cell.bg),
                    }
                })
                .collect()
        })
        .collect()
}

pub(super) fn draw(editor: &Editor) -> Screen {
    replay(&render_editor_to_string(editor))
}

fn draw_as(editor: &mut Editor, transparent: bool) -> Screen {
    editor.settings.theme.transparent = transparent;
    draw(editor)
}

fn surfaces(theme: &Theme) -> [Color; 7] {
    let ui = &theme.ui;
    [
        ui.background,
        ui.statusline_bg,
        ui.popup_bg,
        ui.completion_bg,
        ui.finder_bg,
        ui.explorer_bg,
        ui.harpoon_bg,
    ]
}

fn painted_surfaces(screen: &Screen, theme: &Theme) -> Vec<(usize, usize, Color)> {
    let surfaces = surfaces(theme);
    screen
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .map(move |(col, cell)| (row, col, cell.bg))
        })
        .filter(|(_, _, bg)| surfaces.contains(bg))
        .collect()
}

fn text(screen: &Screen, row: usize) -> String {
    screen[row].iter().map(|cell| cell.ch).collect()
}

pub(super) fn find(screen: &Screen, needle: &str) -> (usize, usize) {
    (0..screen.len())
        .find_map(|row| {
            let text = text(screen, row);
            text.find(needle)
                .map(|at| (row, text[..at].chars().count()))
        })
        .unwrap_or_else(|| panic!("{needle:?} is not on screen"))
}

pub(super) fn cell(screen: &Screen, needle: &str) -> Cell {
    let (row, col) = find(screen, needle);
    screen[row][col]
}

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).expect("parse keys") {
        handle_key(editor, key);
    }
}

fn editor_with(content: &str) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(COLS, ROWS);
    editor.replace_buffer_content(content);
    editor
}

fn project(name: &str) -> PathBuf {
    let dir = unique_temp_dir(name);
    std::fs::create_dir_all(dir.join("src")).expect("create temp dir");
    std::fs::write(dir.join("first.txt"), "alpha\nbravo\ncharlie\n").expect("write file");
    std::fs::write(dir.join("second.txt"), "delta\necho\n").expect("write file");
    std::fs::write(dir.join("notes.md"), "# Title\n\nbody text\n").expect("write file");
    dir
}

/// An explorer, a bufferline with two tabs, a file and a git branch.
fn workspace() -> Editor {
    let dir = project("nevi_transparent_workspace");
    let mut editor = Editor::default();
    editor.settings.editor.bufferline = true;
    editor.settings.editor.cursor_line = true;
    editor.set_size(COLS, ROWS);
    editor.set_project_root(dir.clone());
    editor.open_file(dir.join("first.txt")).expect("open first");
    editor
        .open_file(dir.join("second.txt"))
        .expect("open second");
    editor.open_explorer();
    editor.mode = Mode::Normal;
    editor.git_branch = Some("topic".to_string());
    let _ = std::fs::remove_dir_all(&dir);
    editor
}

#[test]
fn every_part_of_the_window_keeps_the_terminal_background() {
    let mut editor = workspace();
    let theme = editor.theme_manager.theme().clone();
    let clear = draw_as(&mut editor, true);
    let opaque = draw_as(&mut editor, false);

    assert_eq!(painted_surfaces(&clear, &theme), []);

    let gutter_col = usize::from(editor.explorer.width) + 1;
    let explorer_edge = usize::from(editor.explorer.width) - 1;
    let text_row = find(&clear, "echo").0;
    let end_row = editor.text_rows() - 1;
    let status_row = usize::from(ROWS) - 2;
    let far_right = usize::from(COLS) - 30;
    for (what, row, col, surface) in [
        ("text", text_row, far_right, theme.ui.background),
        ("gutter", text_row, gutter_col, theme.ui.background),
        ("end of buffer", end_row, far_right, theme.ui.background),
        ("explorer", end_row, explorer_edge, theme.ui.explorer_bg),
        ("statusline", status_row, far_right, theme.ui.statusline_bg),
        ("bufferline", 0, far_right, theme.ui.statusline_bg),
    ] {
        assert_eq!(clear[row][col].bg, Color::Reset, "{what}");
        assert_eq!(opaque[row][col].bg, surface, "{what}");
    }
    assert_eq!(cell(&clear, "first.txt ").bg, Color::Reset, "inactive tab");

    let cursor_row = find(&clear, "delta").0;
    assert_eq!(clear[cursor_row][far_right].bg, theme.ui.cursor_line);
    assert_eq!(
        cell(&clear, "second.txt ").bg,
        theme.ui.statusline_section_bg,
        "active tab"
    );
    assert_eq!(cell(&clear, "topic").bg, theme.ui.statusline_section_bg);
    assert_eq!(clear[1][1].bg, theme.ui.explorer_selected);

    let mode = cell(&clear, "NORMAL");
    assert_eq!(mode.bg, theme.ui.statusline_mode_normal);
    assert_eq!(mode.fg, theme.ui.statusline_bg);
    let position = cell(&clear, "1:1");
    assert_eq!(position.bg, theme.ui.statusline_mode_normal);
    assert_eq!(position.fg, theme.ui.statusline_bg);

    let separator = usize::from(editor.explorer.width);
    assert_eq!(clear[text_row][separator].ch, '│');
    assert_eq!(clear[text_row][separator].fg, theme.ui.line_number);
    assert_eq!(opaque[text_row][separator].fg, theme.ui.explorer_border);
    for (row, (clear, opaque)) in clear.iter().zip(&opaque).enumerate() {
        for (col, (clear, opaque)) in clear.iter().zip(opaque).enumerate() {
            if col != separator {
                assert_eq!(clear.fg, opaque.fg, "text color at {row},{col}");
            }
        }
    }
}

#[test]
fn the_start_screen_keeps_the_terminal_background() {
    let mut editor = Editor::default();
    editor.set_size(COLS, ROWS);
    assert!(editor.dashboard_active());
    let theme = editor.theme_manager.theme().clone();

    let clear = draw_as(&mut editor, true);
    for row in clear.iter().take(editor.text_rows()) {
        assert!(row.iter().all(|cell| cell.bg == Color::Reset));
    }

    let opaque = draw_as(&mut editor, false);
    assert_eq!(opaque[0][0].bg, theme.ui.background);
}

#[derive(Clone, Copy, Debug)]
enum Outline {
    Popup,
    Completion,
    Finder,
    Danger,
}

impl Outline {
    fn opaque(self, theme: &Theme) -> Color {
        match self {
            Outline::Popup => theme.ui.popup_border,
            Outline::Completion => theme.ui.completion_border,
            Outline::Finder => theme.ui.finder_border,
            Outline::Danger => theme.diagnostic.error,
        }
    }

    fn transparent(self, theme: &Theme) -> Color {
        match self {
            Outline::Danger => theme.diagnostic.error,
            _ => theme.ui.line_number,
        }
    }
}

struct Popup {
    name: &'static str,
    editor: Editor,
    outline: Outline,
    selected: Option<fn(&Theme) -> Color>,
}

fn popups() -> Vec<Popup> {
    let mut popups = Vec::new();
    let mut add = |name, editor, outline, selected| {
        popups.push(Popup {
            name,
            editor,
            outline,
            selected,
        })
    };
    let popup_selection: fn(&Theme) -> Color = |theme| theme.ui.popup_selection;
    let finder_selected: fn(&Theme) -> Color = |theme| theme.ui.finder_selected;

    let mut finder = editor_with("demo\n");
    finder
        .finder
        .open_harpoon(vec![PathBuf::from("alpha.rs"), PathBuf::from("beta.rs")]);
    finder.finder.preview_enabled = true;
    finder.mode = Mode::Finder;
    add("finder", finder, Outline::Finder, Some(finder_selected));

    let mut completion = editor_with("dem\n");
    completion.mode = Mode::Insert;
    completion.cursor.col = 3;
    let item = |id, label: &str| CompletionItem {
        item_id: id,
        label: label.to_string(),
        kind: CompletionKind::Function,
        detail: Some("fn demo()".to_string()),
        documentation: Some("Returns a value.".to_string()),
        insert_text: None,
        filter_text: None,
        sort_text: None,
        text_edit: None,
        additional_text_edits: Vec::new(),
        raw_data: None,
    };
    completion.show_completions(vec![item(1, "demo"), item(2, "demand")], 0, 0, false);
    add(
        "completion",
        completion,
        Outline::Completion,
        Some(|theme: &Theme| theme.ui.completion_selected),
    );

    let mut signature = editor_with("demo(\n\n\n\n\n\n");
    signature.mode = Mode::Insert;
    signature.cursor.col = 5;
    signature.signature_help = Some(SignatureHelpResult {
        signatures: vec![SignatureInfo {
            label: "demo(value)".to_string(),
            documentation: None,
            parameters: vec![ParameterInfo {
                label_offsets: Some((5, 10)),
                label: "value".to_string(),
                documentation: None,
            }],
        }],
        active_signature: 0,
        active_parameter: Some(0),
    });
    add("signature help", signature, Outline::Completion, None);

    let mut hover = editor_with("demo\n");
    hover.hover = crate::hover::Hover::for_editor(&hover, "Returns an example value.");
    add("hover", hover, Outline::Popup, None);

    let dir = project("nevi_transparent_popups");
    let file = dir.join("first.txt");
    let uri = crate::lsp::path_to_uri(&file);
    let opened = || {
        let mut editor = Editor::default();
        editor.set_size(COLS, ROWS);
        editor.set_project_root(dir.clone());
        editor.open_file(file.clone()).expect("open file");
        editor
    };

    let mut float = opened();
    float.set_diagnostics(
        uri.clone(),
        vec![diagnostic(0, 0, 4, DiagnosticSeverity::Error)],
    );
    float.show_diagnostic_float = true;
    add("diagnostic float", float, Outline::Popup, None);

    let mut references = opened();
    references.show_references_picker(vec![
        Location {
            uri: uri.clone(),
            line: 0,
            col: 0,
        },
        Location {
            uri: uri.clone(),
            line: 1,
            col: 0,
        },
    ]);
    add(
        "references",
        references,
        Outline::Popup,
        Some(popup_selection),
    );

    let mut actions = opened();
    let action = |title: &str| CodeActionItem {
        title: title.to_string(),
        kind: Some("quickfix".to_string()),
        is_preferred: false,
        edits: Vec::new(),
        command: None,
    };
    actions.show_code_actions_picker(vec![action("Fix it"), action("Ignore it")]);
    add(
        "code actions",
        actions,
        Outline::Popup,
        Some(popup_selection),
    );

    let mut command = editor_with("demo\n");
    feed(&mut command, ":set ");
    add(
        "command popup",
        command,
        Outline::Popup,
        Some(popup_selection),
    );

    let mut leader = editor_with("demo\n");
    feed(&mut leader, " ");
    add("leader popup", leader, Outline::Popup, None);

    let mut picker = editor_with("demo\n");
    picker.open_theme_picker();
    add(
        "theme picker",
        picker,
        Outline::Finder,
        Some(finder_selected),
    );

    let mut keys = opened();
    keys.open_explorer();
    keys.explorer.show_keys = true;
    add("explorer keys", keys, Outline::Popup, None);

    let mut prompt = opened();
    prompt.open_explorer();
    prompt.explorer.start_add();
    add("explorer prompt", prompt, Outline::Popup, None);

    let mut delete = opened();
    delete.open_explorer();
    delete.explorer.selected = 1;
    delete.explorer.start_delete();
    add("explorer delete", delete, Outline::Danger, None);

    let mut preview = Editor::default();
    preview.set_size(COLS, ROWS);
    preview.open_file(dir.join("notes.md")).expect("open notes");
    execute_command(&mut preview, Command::MarkdownPreview);
    assert!(preview.markdown_preview.is_some());
    add("markdown preview", preview, Outline::Popup, None);

    let mut shell = editor_with("demo\n");
    shell.floating_terminal.show_without_shell_for_test();
    add("floating terminal", shell, Outline::Popup, None);

    let _ = std::fs::remove_dir_all(&dir);
    popups
}

#[test]
fn popups_keep_the_terminal_background_and_outline_in_the_line_number_color() {
    for Popup {
        name,
        mut editor,
        outline,
        selected,
    } in popups()
    {
        let theme = editor.theme_manager.theme().clone();
        for transparent in [true, false] {
            let screen = draw_as(&mut editor, transparent);

            let corners: Vec<Color> = screen
                .iter()
                .flatten()
                .filter(|cell| matches!(cell.ch, '╭' | '╮' | '╰' | '╯'))
                .map(|cell| cell.fg)
                .collect();
            let expected = if transparent {
                outline.transparent(&theme)
            } else {
                outline.opaque(&theme)
            };
            assert!(!corners.is_empty(), "{name}: no popup on screen");
            assert!(
                corners.iter().all(|fg| *fg == expected),
                "{name}, transparent={transparent}: {corners:?} != {expected:?}"
            );

            let painted = painted_surfaces(&screen, &theme);
            assert_eq!(
                painted.is_empty(),
                transparent,
                "{name}, transparent={transparent}: {:?}",
                painted.first()
            );
            if let Some(selected) = selected {
                let selected = selected(&theme);
                assert!(
                    screen.iter().flatten().any(|cell| cell.bg == selected),
                    "{name}, transparent={transparent}: no selected row"
                );
            }
        }
    }
}

#[test]
fn inverse_cells_in_the_floating_terminal_keep_a_solid_text_color() {
    let mut editor = editor_with("demo\n");
    editor.floating_terminal.show_without_shell_for_test();
    editor
        .floating_terminal
        .process_bytes(b"\x1b[7mINVERSE\x1b[0m plain \x1b[7;38;2;1;2;3mTINTED\x1b[0m");
    let theme = editor.theme_manager.theme().clone();

    for transparent in [true, false] {
        let screen = draw_as(&mut editor, transparent);
        let inverse = cell(&screen, "INVERSE");
        assert_eq!(inverse.fg, theme.ui.popup_bg, "transparent={transparent}");
        assert_eq!(inverse.bg, theme.ui.foreground);

        let tinted = cell(&screen, "TINTED");
        assert_eq!(tinted.fg, theme.ui.popup_bg, "transparent={transparent}");
        assert_eq!(tinted.bg, Color::Rgb { r: 1, g: 2, b: 3 });

        let plain = cell(&screen, "plain");
        let behind = if transparent {
            Color::Reset
        } else {
            theme.ui.popup_bg
        };
        assert_eq!(plain.bg, behind);
        assert_eq!(plain.fg, theme.ui.foreground);
    }
}

fn assert_same_text_colors(editor: &mut Editor) -> Screen {
    let clear = draw_as(editor, true);
    let opaque = draw_as(editor, false);
    for (row, (clear, opaque)) in clear.iter().zip(&opaque).enumerate() {
        for (col, (clear, opaque)) in clear.iter().zip(opaque).enumerate() {
            assert_eq!(clear.fg, opaque.fg, "text color at {row},{col}");
        }
    }
    clear
}

#[test]
fn an_unfocused_split_fades_the_same_way() {
    let mut editor = editor_with("alpha\n");
    feed(&mut editor, ":vsplit<CR>");
    let theme = editor.theme_manager.theme().clone();

    let screen = assert_same_text_colors(&mut editor);

    let unfocused = editor.panes()[1 - editor.active_pane_idx()].rect;
    let gutter = editor.gutter_width(0);
    let faded = screen[0][usize::from(unfocused.x) + gutter];
    assert_eq!(faded.ch, 'a');
    assert_eq!(
        faded.fg,
        fade_toward(
            theme.ui.foreground,
            theme.ui.background,
            INACTIVE_PANE_TEXT_KEEP
        )
    );
}

#[test]
fn unnecessary_code_fades_the_same_way_on_and_off_the_cursor_line() {
    let dir = project("nevi_transparent_unnecessary");
    let file = dir.join("first.txt");
    let mut editor = Editor::default();
    editor.settings.editor.cursor_line = true;
    editor.set_size(COLS, ROWS);
    editor.open_file(file.clone()).expect("open file");
    let unused = |line| {
        let mut diagnostic = diagnostic(line, 0, 5, DiagnosticSeverity::Warning);
        diagnostic.tags = DiagnosticTags {
            unnecessary: true,
            deprecated: false,
        };
        diagnostic
    };
    editor.set_diagnostics(crate::lsp::path_to_uri(&file), vec![unused(0), unused(1)]);
    let theme = editor.theme_manager.theme().clone();

    let screen = assert_same_text_colors(&mut editor);

    for word in ["alpha", "bravo"] {
        assert_eq!(
            cell(&screen, word).fg,
            fade_toward(
                theme.ui.foreground,
                theme.ui.background,
                UNNECESSARY_TEXT_KEEP
            ),
            "{word}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_labeled_jump_dims_text_the_same_way() {
    let mut editor = editor_with("alpha\nbravo\n");
    let plain = cell(&draw(&editor), "bravo").fg;
    feed(&mut editor, "s");

    let screen = assert_same_text_colors(&mut editor);

    let dimmed = cell(&screen, "bravo").fg;
    assert_ne!(dimmed, plain);
    assert!(matches!(dimmed, Color::Rgb { .. }), "{dimmed:?}");
}

#[test]
fn previewing_another_theme_stays_transparent() {
    let mut editor = editor_with("demo\n");
    // github-light's cursor line has the color of one of its surfaces.
    editor.settings.editor.cursor_line = false;
    editor.open_theme_picker();
    editor.preview_theme("github-light");
    let light = editor.theme_manager.theme().clone();

    let screen = draw(&editor);

    assert_eq!(light.name, "github-light");
    for row in screen.iter().take(editor.text_rows()) {
        assert!(row.iter().all(|cell| !surfaces(&light).contains(&cell.bg)));
    }
    assert_eq!(cell(&screen, "demo").fg, light.ui.foreground);

    editor.close_theme_picker(false);
    assert_eq!(editor.theme().name, "onedark");
    assert_eq!(editor.theme().ui.background, Color::Reset);
}

fn backgrounds(screen: &Screen) -> Vec<Vec<Color>> {
    screen
        .iter()
        .map(|row| row.iter().map(|cell| cell.bg).collect())
        .collect()
}

#[test]
fn set_transparent_leaves_no_old_background_behind() {
    let mut editor = workspace();
    editor.vsplit(None).expect("vsplit");
    editor.hsplit(None).expect("hsplit");
    editor.settings.theme.transparent = false;
    let output = SharedOutput::default();
    let mut terminal = Terminal::new_for_test(Box::new(output.clone()));
    let mut render = |editor: &mut Editor| {
        terminal.render(editor).expect("render");
        editor.render_damage.clear_after_full_render();
        replay(&output.into_string())
    };
    let theme = editor.theme_manager.theme().clone();
    assert!(!painted_surfaces(&render(&mut editor), &theme).is_empty());

    for (command, transparent) in [
        ("set transparent", true),
        ("set notransparent", false),
        ("set invtransparent", true),
        ("set transparent!", false),
        ("set transparent!", true),
    ] {
        feed(&mut editor, &format!(":{command}<CR>"));
        assert_eq!(editor.settings.theme.transparent, transparent, "{command}");

        let screen = render(&mut editor);

        assert_eq!(
            painted_surfaces(&screen, &theme).is_empty(),
            transparent,
            "{command}"
        );
        assert_eq!(
            backgrounds(&screen),
            backgrounds(&draw(&editor)),
            "{command}: differs from a frame drawn from scratch"
        );
    }
}
