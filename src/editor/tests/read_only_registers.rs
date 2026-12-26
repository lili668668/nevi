//! The register cases are in vim_oracle/read_only_register_cases.rs. The file
//! name register needs a buffer with a name, which the oracle cannot compare.

use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use crate::terminal::handle_key;
use std::time::{SystemTime, UNIX_EPOCH};

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).expect("parse keys") {
        handle_key(editor, key);
    }
}

#[test]
fn the_file_name_register_is_read_but_never_written() {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nevi_read_only_register_{stamp}"));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("name.txt");
    std::fs::write(&path, "abc\n").expect("write file");
    let mut editor = Editor::default();
    editor.open_file(path.clone()).expect("open file");
    let name = editor
        .buffer()
        .path
        .as_ref()
        .expect("a named buffer")
        .to_string_lossy()
        .to_string();

    feed(&mut editor, "\"%dd\"%yw");
    assert_eq!(editor.buffer().content(), "abc\n");

    feed(&mut editor, "\"%P");
    assert_eq!(editor.buffer().content(), format!("{name}abc\n"));

    feed(&mut editor, "u0i<C-r>%<Esc>");
    assert_eq!(editor.buffer().content(), format!("{name}abc\n"));

    feed(&mut editor, "u0vl\"%p");
    assert_eq!(editor.buffer().content(), format!("{name}c\n"));

    let _ = std::fs::remove_dir_all(dir);
}
