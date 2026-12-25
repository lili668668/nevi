use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use crate::terminal::handle_key;

fn editor_in_insert_at_line_end(content: &str, line: usize) -> Editor {
    let mut editor = Editor::default();
    editor.replace_buffer_content(content);
    editor.cursor.line = line;
    editor.enter_insert_mode_end();
    editor
}

#[test]
fn closing_brace_after_tabs_removes_one_level_and_undo_restores_the_tabs() {
    let mut editor = editor_in_insert_at_line_end("\t\t\t\t\n", 0);

    editor.insert_char('}');

    assert_eq!(editor.buffer().content(), "\t\t\t}\n");
    assert_eq!(editor.cursor.col, 4);
    editor.enter_normal_mode();
    editor.undo();
    assert_eq!(editor.buffer().content(), "\t\t\t\t\n");
}

#[test]
fn closing_brace_counts_a_tab_as_one_level() {
    let mut editor = editor_in_insert_at_line_end("{\n\t\n", 1);

    editor.insert_char('}');

    assert_eq!(editor.buffer().content(), "{\n}\n");
}

#[test]
fn linewise_changes_leave_no_indent_without_auto_indent() {
    for keys in ["ccX<Esc>", "VcX<Esc>", "SX<Esc>", "cjX<Esc>"] {
        let mut editor = Editor::default();
        editor.settings.editor.auto_indent = false;
        editor.replace_buffer_content("\tabc\n\tdef\n");

        for key in parse_key_sequence(keys).expect("parse keys") {
            handle_key(&mut editor, key);
        }

        let expected = if keys == "cjX<Esc>" {
            "X\n"
        } else {
            "X\n\tdef\n"
        };
        assert_eq!(editor.buffer().content(), expected, "{keys}");
    }
}
