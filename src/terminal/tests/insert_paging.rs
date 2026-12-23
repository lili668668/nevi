use super::handle_key;
use crate::config::{KeymapEntry, Settings};
use crate::editor::{CopilotAction, CopilotGhostText, Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crate::lsp::types::{CompletionItem, CompletionKind};

const PAGE_KEYS: [&str; 4] = ["<PageDown>", "<S-Down>", "<PageUp>", "<S-Up>"];

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn numbered_lines() -> String {
    (1..=100).map(|n| format!("line {n:03}\n")).collect()
}

fn editor_with(settings: Settings, text: &str) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor
}

fn numbered_editor() -> Editor {
    editor_with(Settings::default(), &numbered_lines())
}

fn count_of(editor: &Editor, ch: char) -> usize {
    editor.buffer().content().matches(ch).count()
}

#[test]
fn page_keys_scroll_a_page_and_stay_in_insert_or_replace_mode() {
    for (enter, mode) in [("i", Mode::Insert), ("R", Mode::Replace)] {
        for (page_key, normal_twin) in [
            ("<PageDown>", "<C-f>"),
            ("<S-Down>", "<C-f>"),
            ("<PageUp>", "<C-b>"),
            ("<S-Up>", "<C-b>"),
        ] {
            let mut normal = numbered_editor();
            feed(&mut normal, "50G");
            feed(&mut normal, normal_twin);

            let mut editor = numbered_editor();
            feed(&mut editor, "50G");
            feed(&mut editor, enter);
            feed(&mut editor, page_key);

            assert_eq!(editor.mode, mode, "{enter} {page_key}");
            assert_eq!(
                (editor.cursor.line, editor.viewport_offset),
                (normal.cursor.line, normal.viewport_offset),
                "{enter} {page_key}"
            );
        }
    }
}

#[test]
fn undo_after_a_page_move_removes_only_the_text_typed_after_it() {
    for enter in ["i", "R"] {
        for page_key in PAGE_KEYS {
            let mut editor = numbered_editor();
            feed(&mut editor, "50G");
            feed(&mut editor, enter);
            feed(&mut editor, "X");
            let after_first_text = editor.buffer().content();
            feed(&mut editor, page_key);
            feed(&mut editor, "Y<Esc>");
            assert_eq!(count_of(&editor, 'Y'), 1, "{enter} {page_key}");

            feed(&mut editor, "u");
            assert_eq!(
                editor.buffer().content(),
                after_first_text,
                "{enter} {page_key}"
            );

            feed(&mut editor, "u");
            assert_eq!(
                editor.buffer().content(),
                numbered_lines(),
                "{enter} {page_key}"
            );
        }
    }
}

#[test]
fn a_page_move_drops_the_insert_or_replace_count() {
    for enter in ["3i", "3R"] {
        for page_key in PAGE_KEYS {
            let mut editor = numbered_editor();
            feed(&mut editor, "50G");
            feed(&mut editor, enter);
            feed(&mut editor, "X");
            feed(&mut editor, page_key);
            feed(&mut editor, "Y<Esc>");

            assert_eq!(
                (count_of(&editor, 'X'), count_of(&editor, 'Y')),
                (1, 1),
                "{enter} {page_key}"
            );
        }
    }
}

fn line_at_cursor(editor: &Editor) -> String {
    let content = editor.buffer().content();
    content
        .lines()
        .nth(editor.cursor.line)
        .unwrap_or_default()
        .to_string()
}

#[test]
fn dot_after_a_page_move_repeats_only_the_text_typed_after_it() {
    for (enter, repeated) in [("i", "Yline"), ("R", "Yine")] {
        for page_key in PAGE_KEYS {
            let mut editor = numbered_editor();
            feed(&mut editor, "50G");
            feed(&mut editor, enter);
            feed(&mut editor, "X");
            feed(&mut editor, page_key);
            feed(&mut editor, "Y<Esc>j0");
            let (line, view) = (editor.cursor.line, editor.viewport_offset);
            let expected = format!("{repeated} {:03}", line + 1);

            feed(&mut editor, ".");

            assert_eq!(
                (editor.cursor.line, editor.viewport_offset),
                (line, view),
                "{enter} {page_key}"
            );
            assert_eq!(line_at_cursor(&editor), expected, "{enter} {page_key}");
            assert_eq!(
                (count_of(&editor, 'X'), count_of(&editor, 'Y')),
                (1, 2),
                "{enter} {page_key}"
            );
        }
    }
}

#[test]
fn dot_after_a_page_move_with_nothing_typed_repeats_the_text_before_it() {
    for (enter, repeated) in [("i", "Xline"), ("R", "Xine")] {
        for page_key in PAGE_KEYS {
            let mut editor = numbered_editor();
            feed(&mut editor, "50G");
            feed(&mut editor, enter);
            feed(&mut editor, "X");
            feed(&mut editor, page_key);
            feed(&mut editor, "<Esc>j0");
            let (line, view) = (editor.cursor.line, editor.viewport_offset);
            let expected = format!("{repeated} {:03}", line + 1);

            feed(&mut editor, ".");

            assert_eq!(
                (editor.cursor.line, editor.viewport_offset),
                (line, view),
                "{enter} {page_key}"
            );
            assert_eq!(line_at_cursor(&editor), expected, "{enter} {page_key}");
            assert_eq!(count_of(&editor, 'X'), 2, "{enter} {page_key}");
        }
    }
}

#[test]
fn a_blocked_page_key_splits_no_undo_step_and_keeps_the_count() {
    for page_key in ["<PageUp>", "<S-Up>"] {
        let mut editor = numbered_editor();
        feed(&mut editor, "3iX");
        feed(&mut editor, page_key);
        feed(&mut editor, "Y<Esc>");

        assert_eq!(
            editor.buffer().content().lines().next(),
            Some("XYXYXYline 001"),
            "{page_key}"
        );

        feed(&mut editor, "j0.");
        assert_eq!(
            editor.buffer().content().lines().nth(1),
            Some("XYXYXYline 002"),
            "{page_key}"
        );

        feed(&mut editor, "uu");
        assert_eq!(editor.buffer().content(), numbered_lines(), "{page_key}");
    }
}

#[test]
fn a_blocked_page_key_leaves_the_replace_cursor_past_the_line_end() {
    let mut editor = editor_with(Settings::default(), "ab\ncd\n");
    feed(&mut editor, "$RXY<PageUp>");

    assert_eq!((editor.cursor.line, editor.cursor.col), (0, 3));
    assert_eq!(
        editor.panes()[editor.active_pane_idx()].cursor,
        editor.cursor
    );

    feed(&mut editor, "Z<Esc>");
    assert_eq!(editor.buffer().content(), "aXYZ\ncd\n");

    feed(&mut editor, "u");
    assert_eq!(editor.buffer().content(), "ab\ncd\n");
}

#[test]
fn backspace_after_a_page_move_does_not_restore_earlier_replacements() {
    let mut editor = numbered_editor();
    feed(&mut editor, "50GRX<PageDown><BS><Esc>");

    assert_eq!(editor.buffer().content().lines().nth(49), Some("Xine 050"));
}

#[test]
fn page_keys_dismiss_copilot_ghost_text() {
    for page_key in PAGE_KEYS {
        let mut editor = numbered_editor();
        feed(&mut editor, "50Gi");
        editor.copilot_ghost = Some(CopilotGhostText {
            inline_text: "ghost".to_string(),
            additional_lines: Vec::new(),
            trigger_line: 49,
            trigger_col: 0,
            count_display: String::new(),
        });

        feed(&mut editor, page_key);

        assert!(editor.copilot_ghost.is_none(), "{page_key}");
        assert_eq!(
            editor.pending_copilot_action,
            Some(CopilotAction::Dismiss),
            "{page_key}"
        );
    }
}

#[test]
fn an_insert_mapping_on_shift_down_wins_over_the_page_scroll() {
    let mut settings = Settings::default();
    settings.keymap.insert.push(KeymapEntry {
        from: "<S-Down>".to_string(),
        to: "<Down>".to_string(),
    });
    let mut editor = editor_with(settings, &numbered_lines());

    feed(&mut editor, "i<S-Down>");

    assert_eq!(editor.cursor.line, 1);
}

fn editor_with_completions(count: usize) -> Editor {
    let mut editor = numbered_editor();
    feed(&mut editor, "50Gi");
    let items = (0..count)
        .map(|n| CompletionItem {
            item_id: 0,
            label: format!("item{n:02}"),
            kind: CompletionKind::Text,
            detail: None,
            documentation: None,
            insert_text: None,
            filter_text: None,
            sort_text: Some(format!("item{n:02}")),
            text_edit: None,
            additional_text_edits: Vec::new(),
            raw_data: None,
        })
        .collect();
    editor.completion.show(items, 49, 0, false);
    editor
}

fn selections_after(editor: &mut Editor, page_key: &str, presses: usize) -> Vec<usize> {
    (0..presses)
        .map(|_| {
            feed(editor, page_key);
            editor.completion.selected
        })
        .collect()
}

fn text_cursor_and_view(editor: &Editor) -> (String, usize, usize, usize) {
    (
        editor.buffer().content(),
        editor.cursor.line,
        editor.cursor.col,
        editor.viewport_offset,
    )
}

#[test]
fn page_keys_page_through_the_completion_popup_without_wrapping() {
    for (down, up) in [("<PageDown>", "<PageUp>"), ("<S-Down>", "<S-Up>")] {
        let mut editor = editor_with_completions(30);
        let before = text_cursor_and_view(&editor);

        assert_eq!(
            selections_after(&mut editor, down, 5),
            [8, 16, 24, 29, 29],
            "{down}"
        );
        assert_eq!(
            selections_after(&mut editor, up, 5),
            [21, 13, 5, 0, 0],
            "{up}"
        );
        assert!(editor.completion.active);
        assert_eq!(editor.mode, Mode::Insert);
        assert_eq!(text_cursor_and_view(&editor), before);
    }
}

#[test]
fn the_completion_page_step_follows_the_rows_the_popup_shows() {
    for (count, expected) in [
        (1, [0, 0]),
        (3, [2, 2]),
        (4, [2, 3]),
        (5, [3, 4]),
        (9, [7, 8]),
    ] {
        let mut editor = editor_with_completions(count);
        assert_eq!(
            selections_after(&mut editor, "<PageDown>", 2),
            expected,
            "{count} items"
        );
    }
}

#[test]
fn paging_the_completion_popup_keeps_match_highlights_on_visible_rows() {
    let mut editor = editor_with_completions(30);
    editor.completion.update_filter("item");

    feed(&mut editor, "<PageDown><PageDown>");

    let selected_item = editor.completion.filtered[editor.completion.selected];
    assert!(
        !editor
            .completion
            .match_indices_for(selected_item)
            .is_empty()
    );
}

#[test]
fn dot_after_paging_the_completion_popup_does_not_scroll() {
    let mut editor = numbered_editor();
    feed(&mut editor, "iab");
    let items = vec![CompletionItem {
        item_id: 0,
        label: "abc".to_string(),
        kind: CompletionKind::Text,
        detail: None,
        documentation: None,
        insert_text: None,
        filter_text: None,
        sort_text: None,
        text_edit: None,
        additional_text_edits: Vec::new(),
        raw_data: None,
    }];
    editor.completion.show(items, 0, 0, false);

    feed(&mut editor, "<PageDown><Esc><Esc>j0.");

    assert_eq!((editor.cursor.line, editor.viewport_offset), (1, 0));
    assert_eq!(editor.buffer().content().lines().nth(1), Some("abline 002"));
}
