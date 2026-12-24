use super::{handle_key, render_editor_to_string};
use crate::config::Settings;
use crate::editor::{Editor, Mode};
use crate::finder::{FinderInputMode, FinderItem, FinderMode};
use crate::input::key_notation::parse_key_sequence;
use std::path::PathBuf;

const FINDER_MODES: [FinderMode; 10] = [
    FinderMode::Files,
    FinderMode::Grep,
    FinderMode::Buffers,
    FinderMode::BufferLines,
    FinderMode::Diagnostics,
    FinderMode::Harpoon,
    FinderMode::Marks,
    FinderMode::GitChanges,
    FinderMode::Terminals,
    FinderMode::Keymaps,
];

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn finder_editor(mode: FinderMode, height: u16, count: usize) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(120, height);
    editor.finder.mode = mode;
    editor.finder.items = (0..count)
        .map(|n| FinderItem::new(format!("item{n:02}"), PathBuf::from("missing")))
        .collect();
    editor.finder.filtered = (0..count).collect();
    editor.mode = Mode::Finder;
    editor
}

fn finder_selections_after(editor: &mut Editor, key: &str, presses: usize) -> Vec<usize> {
    (0..presses)
        .map(|_| {
            feed(editor, key);
            editor.finder.selected
        })
        .collect()
}

fn finder_rows_on_screen(editor: &Editor, count: usize) -> usize {
    let screen = render_editor_to_string(editor);
    (0..count)
        .filter(|n| screen.contains(&format!("item{n:02}")))
        .count()
}

#[test]
fn page_keys_move_through_every_finder_list_by_a_page() {
    for mode in FINDER_MODES {
        for input_mode in [FinderInputMode::Insert, FinderInputMode::Normal] {
            let mut editor = finder_editor(mode, 40, 60);
            editor.finder.input_mode = input_mode;
            if editor.finder.is_normal_mode() && !editor.finder.mode_has_normal_mode() {
                continue;
            }

            let up = finder_selections_after(&mut editor, "<PageUp>", 4);
            let down = finder_selections_after(&mut editor, "<PageDown>", 4);

            assert_eq!(up, [24, 48, 59, 59], "{mode:?}");
            assert_eq!(down, [35, 11, 0, 0], "{mode:?}");
            assert_eq!(editor.finder.query, "", "{mode:?}");
        }
    }
}

#[test]
fn a_finder_page_is_the_number_of_rows_on_screen_and_keeps_the_selection_listed() {
    for height in [60, 40, 24, 12] {
        let mut editor = finder_editor(FinderMode::Buffers, height, 99);
        let rows = finder_rows_on_screen(&editor, 99);

        feed(&mut editor, "<PageUp>");

        assert!(rows > 0, "height {height}");
        assert_eq!(editor.finder.selected, rows, "height {height}");
        let screen = render_editor_to_string(&editor);
        assert!(
            screen.contains(&format!("item{rows:02}")),
            "height {height}"
        );
    }
}

#[test]
fn a_finder_page_move_schedules_the_preview_update() {
    for key in ["<PageUp>", "<PageDown>"] {
        let mut editor = finder_editor(FinderMode::Files, 40, 60);
        editor.finder.preview_enabled = true;
        editor.finder.selected = 30;
        editor.finder.preview_update_pending = false;

        feed(&mut editor, key);

        assert!(editor.finder.preview_update_pending, "{key}");
    }
}

#[test]
fn shift_arrows_do_not_page_the_finder() {
    let mut editor = finder_editor(FinderMode::Files, 40, 60);
    editor.finder.selected = 30;

    feed(&mut editor, "<S-Down><S-Up><S-Down>");

    assert_eq!(editor.finder.selected, 30);
    assert_eq!(editor.finder.query, "");
    assert_eq!(editor.mode, Mode::Finder);
}

struct Project {
    root: PathBuf,
}

impl Project {
    fn with_files(name: &str, count: usize) -> Self {
        let root = std::env::temp_dir().join(format!("nevi-list-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for n in 0..count {
            std::fs::write(root.join(format!("file{n:02}.txt")), "text\n").unwrap();
        }
        Self { root }
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn explorer_editor(project: &Project, settings: Settings) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(100, 24);
    editor.set_project_root(project.root.clone());
    editor.open_explorer();
    editor
}

fn explorer_selections_after(editor: &mut Editor, key: &str, presses: usize) -> Vec<usize> {
    (0..presses)
        .map(|_| {
            feed(editor, key);
            editor.explorer.selected
        })
        .collect()
}

#[test]
fn page_keys_move_the_explorer_selection_by_the_rows_it_shows() {
    let project = Project::with_files("explorer", 50);
    let mut editor = explorer_editor(&project, Settings::default());
    let last = editor.explorer.flat_view.len() - 1;
    let screen = render_editor_to_string(&editor);
    let files_on_screen = (0..50)
        .filter(|n| screen.contains(&format!("file{n:02}")))
        .count();

    feed(&mut editor, "<PageDown>");
    let page = editor.explorer.selected;

    assert_eq!(page, files_on_screen);
    assert_eq!(
        explorer_selections_after(&mut editor, "<PageDown>", 3),
        [page * 2, last, last]
    );
    assert_eq!(
        explorer_selections_after(&mut editor, "<PageUp>", 3),
        [last - page, last - page * 2, 0]
    );
}

#[test]
fn overriding_the_page_down_action_replaces_its_default_keys() {
    let project = Project::with_files("explorer-override", 50);
    let settings: Settings = toml::from_str(
        r#"
        [[keymap.explorer]]
        key = "o"
        action = "page_down"
        desc = "Move page down"
        "#,
    )
    .unwrap();
    let mut editor = explorer_editor(&project, settings);

    feed(&mut editor, "<PageDown>");
    assert_eq!(editor.explorer.selected, 0);

    feed(&mut editor, "o");
    let page = editor.explorer.selected;
    assert!(page > 1);

    feed(&mut editor, "<PageUp>");
    assert_eq!(editor.explorer.selected, 0);
}

#[test]
fn explorer_prompts_ignore_the_page_keys() {
    let project = Project::with_files("explorer-prompts", 50);
    for open in ["/", "a", "r", "d"] {
        let mut editor = explorer_editor(&project, Settings::default());
        feed(&mut editor, "jjj");
        feed(&mut editor, open);
        let before = (
            editor.explorer.selected,
            editor.explorer.is_searching,
            editor.explorer.pending_action.clone(),
            editor.explorer.input_buffer.clone(),
        );

        feed(&mut editor, "<PageDown><PageUp><PageDown>");

        let after = (
            editor.explorer.selected,
            editor.explorer.is_searching,
            editor.explorer.pending_action.clone(),
            editor.explorer.input_buffer.clone(),
        );
        assert_eq!(after, before, "{open}");
    }
}

fn preview_editor(project: &Project, height: u16) -> Editor {
    let path = project.root.join("notes.md");
    let text: String = (0..100).map(|n| format!("- item {n}\n")).collect();
    std::fs::write(&path, text).unwrap();
    let mut editor = Editor::default();
    editor.set_size(80, height);
    editor.open_file(path).unwrap();
    editor.open_markdown_preview().unwrap();
    editor
}

fn preview_scrolls_after(editor: &mut Editor, key: &str, presses: usize) -> Vec<usize> {
    (0..presses)
        .map(|_| {
            feed(editor, key);
            editor.markdown_preview.as_ref().unwrap().scroll
        })
        .collect()
}

#[test]
fn page_keys_scroll_the_markdown_preview_keeping_two_rows_of_overlap() {
    let project = Project::with_files("preview", 0);
    let mut editor = preview_editor(&project, 30);
    let visible_rows = super::Terminal::markdown_preview_visible_rows(&editor);
    let max_scroll = editor
        .markdown_preview
        .as_ref()
        .unwrap()
        .max_scroll(visible_rows);
    let page = visible_rows - 2;

    let down = preview_scrolls_after(&mut editor, "<PageDown>", 6);
    let up = preview_scrolls_after(&mut editor, "<PageUp>", 6);

    assert_eq!(down[..2], [page, page * 2]);
    assert_eq!(down[4..], [max_scroll, max_scroll]);
    assert_eq!(up[0], max_scroll - page);
    assert_eq!(up[4..], [0, 0]);
}

#[test]
fn a_markdown_preview_of_two_rows_still_moves_a_row_per_page() {
    let project = Project::with_files("preview-small", 0);
    let mut editor = preview_editor(&project, 5);
    assert_eq!(super::Terminal::markdown_preview_visible_rows(&editor), 2);

    assert_eq!(preview_scrolls_after(&mut editor, "<PageDown>", 2), [1, 2]);
}
