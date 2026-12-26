//! `v`, `V` and `CTRL-V` after an operator, where the oracle cannot go: the
//! pending keys of the status line.

use super::{handle_key, render_editor_to_string, screen_row_text};
use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;

fn status_line_after(keys: &str) -> String {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.replace_buffer_content("one two\nthree four\n");
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(&mut editor, key);
    }
    let rendered = render_editor_to_string(&editor);
    (0..24)
        .map(|row| screen_row_text(&rendered, row))
        .find(|row| row.contains("NORMAL"))
        .expect("a status line")
}

#[test]
fn pending_keys_show_the_forced_kind() {
    for (keys, shown) in [
        ("dv", "dv"),
        ("yV", "yV"),
        ("gU<C-v>", "gU^V"),
        ("dvV", "dV"),
        ("cgh", "cv"),
    ] {
        let row = status_line_after(keys);
        assert!(row.contains(&format!("[{shown}]")), "{keys}: {row}");
    }
}
