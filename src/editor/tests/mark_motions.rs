//! Operators on mark motions are pinned by the oracle cases in
//! vim_oracle/jump_cases.rs; uppercase marks need files with names.

use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use crate::terminal::handle_key;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).expect("parse keys") {
        handle_key(editor, key);
    }
}

fn temp_file(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nevi_mark_motions_{stamp}_{name}"));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join(name);
    std::fs::write(&path, "one\ntwo\nthree\nfour\n").expect("write file");
    path
}

#[test]
fn an_operator_reaches_an_uppercase_mark_of_the_current_file_only() {
    let first = temp_file("first.txt");
    let second = temp_file("second.txt");
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.open_file(first.clone()).expect("open first");

    feed(&mut editor, "jmAggd'A");
    assert_eq!(editor.buffer().content(), "three\nfour\n");

    editor.open_file(second.clone()).expect("open second");
    for keys in ["d'A", "d`B"] {
        feed(&mut editor, keys);
        assert_eq!(editor.buffer().content(), "one\ntwo\nthree\nfour\n");
        assert_eq!(editor.buffer().path.as_ref(), Some(&second));
    }
    assert_eq!(editor.status_message.as_deref(), Some("Mark 'B' not set"));
}
