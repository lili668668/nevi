//! Uppercase marks in a buffer without a file name, where the oracle cannot
//! look: other buffers, the saved marks and the marks picker.

use super::handle_key;
use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use std::path::PathBuf;

const TEXT: &str = "a1\nb2\nc3\n";

fn keys(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn marked_unnamed_buffer() -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.replace_buffer_content(TEXT);
    keys(&mut editor, "jlmAgg");
    editor
}

struct TempFile(PathBuf);

impl TempFile {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("nevi_mark_{}_{name}", std::process::id()));
        std::fs::write(&path, "other\n").expect("write temporary file");
        Self(path)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn a_mark_in_an_unnamed_buffer_is_reached_from_another_buffer() {
    let other = TempFile::new("reach");
    for (jump, col) in [("'A", 0), ("`A", 1)] {
        let mut editor = marked_unnamed_buffer();
        editor.open_file(other.0.clone()).expect("open file");

        keys(&mut editor, jump);

        assert_eq!(editor.buffer().path, None, "{jump}");
        assert_eq!(editor.buffer().content(), TEXT, "{jump}");
        assert_eq!((editor.cursor.line, editor.cursor.col), (1, col), "{jump}");
    }
}

#[test]
fn a_mark_in_an_unnamed_buffer_means_nothing_in_another_buffer() {
    let other = TempFile::new("elsewhere");
    for command in ["d'A", "d`A", ":'Ad<CR>", ":'A,'Ad<CR>"] {
        let mut editor = marked_unnamed_buffer();
        editor.open_file(other.0.clone()).expect("open file");

        keys(&mut editor, command);

        assert_eq!(editor.buffer().path.as_ref(), Some(&other.0), "{command}");
        assert_eq!(editor.buffer().content(), "other\n", "{command}");
    }
}

#[test]
fn a_mark_without_a_file_name_is_not_saved() {
    let editor = marked_unnamed_buffer();

    let state = editor.export_shada();

    assert!(state.global_marks.is_empty());
    let mut restored = Editor::default();
    restored.apply_shada(state);
    assert!(restored.marks.get_global('A').is_none());
}

#[test]
fn a_mark_follows_its_buffer_to_the_file_it_is_written_to() {
    let target = TempFile::new("written");
    let mut editor = marked_unnamed_buffer();

    keys(&mut editor, &format!(":w! {}<CR>", target.0.display()));

    let state = editor.export_shada();
    let saved = &state.global_marks[&'A'];
    assert_eq!((&saved.path, saved.line, saved.col), (&target.0, 1, 1));

    keys(&mut editor, ":bd<CR>`A");
    assert_eq!(editor.buffer().path.as_ref(), Some(&target.0));
    assert_eq!((editor.cursor.line, editor.cursor.col), (1, 1));
}

#[test]
fn a_mark_is_lost_with_its_unnamed_buffer() {
    let mut editor = marked_unnamed_buffer();

    keys(&mut editor, ":bd!<CR>ix<Esc>'Aiy<Esc>");

    assert_eq!(editor.buffer().content(), "yx\n");
    assert!(editor.marks.get_global('A').is_none());
}

#[test]
fn the_marks_picker_lists_and_reaches_marks_of_an_unnamed_buffer() {
    let other = TempFile::new("picker");
    let mut editor = marked_unnamed_buffer();
    keys(&mut editor, "Gmbgg");

    keys(&mut editor, ":marks<CR>");
    let listed: Vec<char> = editor
        .finder
        .items
        .iter()
        .filter_map(|item| item.display.chars().nth(1))
        .collect();
    assert_eq!(listed, ['A', 'b']);
    keys(&mut editor, "<Esc><Esc>");

    editor.open_file(other.0.clone()).expect("open file");
    keys(&mut editor, ":marks<CR><CR>");
    assert_eq!(editor.buffer().content(), TEXT);
    assert_eq!((editor.cursor.line, editor.cursor.col), (1, 1));

    keys(&mut editor, ":delmarks b<CR>");
    keys(&mut editor, "gg'b");
    assert_eq!(editor.cursor.line, 0);
}
