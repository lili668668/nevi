use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use crate::lsp::types::TextEdit;
use crate::terminal::handle_key;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

// Vim parity of the positions that follow their text is pinned by the oracle
// cases in vim_oracle/mark_adjust_cases.rs; these cover what needs a file,
// several windows or buffers, or an edit no key makes.
const TEXT: &str = "one\ntwo\nthree\nfour\nfive\nsix\n";

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).expect("parse keys") {
        handle_key(editor, key);
    }
}

fn editor_with(text: &str) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor
}

fn temp_file(name: &str, text: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nevi_mark_adjust_{stamp}_{name}"));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join(name);
    std::fs::write(&path, text).expect("write file");
    path
}

fn editor_on(path: &PathBuf) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.open_file(path.clone()).expect("open file");
    editor
}

fn position(editor: &Editor) -> (usize, usize) {
    (editor.cursor.line, editor.cursor.col)
}

fn line_edit(line: usize, end_line: usize, new_text: &str) -> TextEdit {
    TextEdit {
        start_line: line,
        start_col: 0,
        end_line,
        end_col: 0,
        new_text: new_text.to_string(),
    }
}

#[test]
fn a_global_mark_moves_with_its_line_and_survives_its_deletion() {
    let path = temp_file("global.txt", TEXT);
    let mut editor = editor_on(&path);
    feed(&mut editor, "3G0llmAggOx<Esc>`A");
    assert_eq!(position(&editor), (3, 2));
    feed(&mut editor, "dd");
    let mark = editor.marks.get_global('A').expect("mark A is kept");
    assert_eq!((mark.line, mark.col), (3, 2));
    feed(&mut editor, "u");
    let mark = editor.marks.get_global('A').expect("mark A is kept");
    assert_eq!((mark.line, mark.col), (4, 2), "undo does not restore A-Z");
}

#[test]
fn saved_session_state_holds_the_moved_positions() {
    let path = temp_file("session.txt", TEXT);
    let mut editor = editor_on(&path);
    feed(&mut editor, "4GmA6Gggggdd");
    let state = editor.export_shada();
    assert_eq!(state.global_marks[&'A'].line, 2);
    let lines: Vec<usize> = state.jumplist.iter().map(|jump| jump.line).collect();
    assert_eq!(lines, [2, 4, 0]);
}

#[test]
fn another_window_keeps_its_cursor_and_top_line_on_the_same_text() {
    let text: String = (1..=60).map(|i| format!("line {i:02}\n")).collect();
    let mut editor = editor_with(&text);
    feed(&mut editor, "<C-w>s40G0llzt<C-w>w");
    let top = editor.panes()[1].viewport_offset;
    feed(&mut editor, "10G5dd<C-w>w");
    assert_eq!(position(&editor), (34, 2));
    assert_eq!(editor.viewport_offset, top - 5);
}

#[test]
fn another_window_on_a_deleted_line_moves_to_the_line_above() {
    let mut editor = editor_with(TEXT);
    feed(&mut editor, "<C-w>s4G0ll<C-w>w3G3dd<C-w>w");
    assert_eq!(position(&editor), (1, 0));
}

#[test]
fn a_join_moves_the_cursor_of_another_window_with_its_text() {
    let mut editor = editor_with(TEXT);
    feed(&mut editor, "<C-w>s4G0ll<C-w>w3GJ<C-w>w");
    assert_eq!(position(&editor), (2, 8));
}

#[test]
fn a_shorter_line_clamps_the_cursor_of_another_window() {
    let mut editor = editor_with(TEXT);
    feed(&mut editor, "<C-w>s3G$<C-w>w3G0D<C-w>w");
    assert_eq!(position(&editor), (2, 0));
}

#[test]
fn a_formatter_rewrite_keeps_marks_on_the_lines_it_leaves_alone() {
    let mut editor = editor_with(TEXT);
    feed(&mut editor, "2Gma5Gmb");
    editor.replace_buffer_content_with_undo("zero\none\ntwo\nthree\nfour\nfive\nsix\n");
    feed(&mut editor, "`b");
    assert_eq!(editor.cursor.line, 5);
    feed(&mut editor, "`a");
    assert_eq!(editor.cursor.line, 2);
    feed(&mut editor, "u`b");
    assert_eq!(editor.cursor.line, 4);
}

#[test]
fn a_language_server_edit_moves_the_marks_below_it() {
    let mut editor = editor_with(TEXT);
    feed(&mut editor, "4Gmagg");
    editor.apply_text_edits(&[line_edit(0, 0, "use a;\nuse b;\n")]);
    feed(&mut editor, "`a");
    assert_eq!(editor.cursor.line, 5);
}

#[test]
fn an_edit_in_another_buffer_moves_only_the_positions_of_that_buffer() {
    let first = temp_file("first.txt", TEXT);
    let second = temp_file("second.txt", TEXT);
    let mut editor = editor_on(&first);
    feed(&mut editor, "4Gmajvj<Esc>Ax<Esc>");
    editor.open_file(second).expect("open second");
    let visual = editor.last_visual_selection.clone().expect("selection");
    let insert = editor.last_insert_position;

    feed(&mut editor, "gg3dd");
    assert_eq!(editor.last_insert_position, insert);
    assert_eq!(
        editor
            .last_visual_selection
            .as_ref()
            .map(|selection| (selection.anchor_line, selection.cursor_line)),
        Some((visual.anchor_line, visual.cursor_line))
    );

    let listed = editor.change_list.latest().expect("listed change").line;
    let uri = crate::lsp::path_to_uri(&first);
    editor.apply_workspace_edit(&[(uri, vec![line_edit(0, 1, "")])]);
    assert_eq!(
        editor.change_list.latest().expect("listed change").line,
        listed
    );
    editor.open_file(first).expect("back to first");
    feed(&mut editor, "`a");
    assert_eq!(editor.cursor.line, 2);
    assert_eq!(
        editor
            .last_visual_selection
            .as_ref()
            .map(|selection| (selection.anchor_line, selection.cursor_line)),
        Some((visual.anchor_line - 1, visual.cursor_line - 1))
    );
}

#[test]
fn a_deleted_previous_position_fails_like_a_deleted_mark() {
    let mut editor = editor_with(TEXT);
    feed(&mut editor, "qq``xq");
    feed(&mut editor, "4Gggjjjddkk@q");
    assert_eq!(editor.buffer().content(), "ne\ntwo\nthree\nfive\nsix\n");
}
