use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use crate::terminal::handle_key;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn fixture(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("nevi-undo-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create fixture directory");
    dir
}

#[test]
fn each_buffer_travels_through_its_own_history() {
    let dir = fixture("buffers");
    let first = dir.join("first.txt");
    let second = dir.join("second.txt");
    std::fs::write(&first, "first\n").expect("write fixture");
    std::fs::write(&second, "second\n").expect("write fixture");
    let mut editor = Editor::default();
    editor.open_file(first).expect("open first");
    feed(&mut editor, "x");
    editor.open_file(second).expect("open second");
    feed(&mut editor, "Ax<Esc>");

    feed(&mut editor, "g-");
    assert_eq!(editor.buffer().content(), "second\n");
    editor.prev_buffer();
    assert_eq!(editor.buffer().content(), "irst\n");
    feed(&mut editor, "g-");
    assert_eq!(editor.buffer().content(), "first\n");
    editor.next_buffer();
    feed(&mut editor, "g+");
    assert_eq!(editor.buffer().content(), "secondx\n");

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn reloading_a_file_forgets_the_history_and_the_line_u_saved() {
    let dir = fixture("reload");
    let path = dir.join("file.txt");
    std::fs::write(&path, "text\n").expect("write fixture");
    let mut editor = Editor::default();
    editor.open_file(path).expect("open file");
    feed(&mut editor, "x");

    editor.reload().expect("reload");
    feed(&mut editor, "g-");
    assert_eq!(
        editor.status_message.as_deref(),
        Some("Already at oldest change")
    );
    feed(&mut editor, "U");
    assert_eq!(editor.buffer().content(), "text\n");

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn travelling_and_u_mark_the_buffer_modified() {
    let mut editor = Editor::default();
    editor.replace_buffer_content("text\n");
    feed(&mut editor, "x");

    for keys in ["g-", "g+", "U"] {
        editor.buffers[editor.current_buffer_idx].dirty = false;
        feed(&mut editor, keys);
        assert!(editor.buffer().dirty, "{keys}");
    }
}

#[test]
fn running_out_of_states_says_so() {
    let mut editor = Editor::default();
    editor.replace_buffer_content("text\n");

    feed(&mut editor, "g+");
    assert_eq!(
        editor.status_message.as_deref(),
        Some("Already at newest change")
    );
}
