//! `''` across files and windows, which the single-file Neovim comparison cannot
//! see. Every case was measured in `nvim --headless -u NONE`.

use std::path::{Path, PathBuf};

use super::handle_key;
use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;

const A: &str = "l1\nl2\nl3\nl4\nl5\nl6\n";
const B: &str = "b1\nb2\nb3\nb4\n";

/// `a.txt`, open in the editor, and `b.txt` beside it, removed when the test
/// is over.
struct Files {
    dir: PathBuf,
}

impl Files {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("nevi_context_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), A).unwrap();
        std::fs::write(dir.join("b.txt"), B).unwrap();
        Files { dir }
    }

    fn editor(&self) -> Editor {
        let mut editor = Editor::default();
        editor.set_size(80, 24);
        editor.open_file(self.dir.join("a.txt")).unwrap();
        editor
    }

    /// Type `keys`, with `A/` and `B/` standing for the two files.
    fn after(&self, keys: &str) -> Editor {
        let keys = keys
            .replace("A/", &self.dir.join("a.txt").display().to_string())
            .replace("B/", &self.dir.join("b.txt").display().to_string());
        let mut editor = self.editor();
        for key in parse_key_sequence(&keys).unwrap() {
            handle_key(&mut editor, key);
        }
        editor
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn shown(editor: &Editor) -> (&str, usize, usize) {
    let name = editor.buffer().path.as_deref().and_then(Path::file_name);
    (
        name.and_then(|name| name.to_str()).unwrap_or(""),
        editor.cursor.line,
        editor.cursor.col,
    )
}

fn check(name: &str, cases: &[(&str, (&str, usize, usize))]) {
    let files = Files::new(name);
    for (keys, expected) in cases {
        assert_eq!(shown(&files.after(keys)), *expected, "{keys}");
    }
}

#[test]
fn editing_another_file_leaves_the_previous_context_on_its_first_line() {
    check(
        "edit",
        &[
            ("2jG:e B/<CR>''", ("b.txt", 0, 0)),
            ("2jG:e B/<CR>3G''", ("b.txt", 0, 0)),
            ("2jG:e B/<CR>''''", ("b.txt", 0, 0)),
            ("3G:e B/<CR>2G:e A/<CR>''", ("a.txt", 0, 0)),
            ("3G5G:e A/<CR>''", ("a.txt", 0, 0)),
            ("3G5G:e!<CR>''", ("a.txt", 0, 0)),
            (":e B/<CR>3G<C-^>''", ("a.txt", 0, 0)),
            ("3G5G:sp B/<CR>''", ("b.txt", 0, 0)),
            ("3G5G:sp A/<CR>''", ("a.txt", 0, 0)),
            (":e B/<CR>3G:bd<CR>''", ("a.txt", 0, 0)),
        ],
    );
}

#[test]
fn a_mark_or_a_jump_into_another_file_leaves_the_previous_context_on_its_first_line() {
    check(
        "jump",
        &[
            ("3GmA:e B/<CR>2G'A''", ("a.txt", 0, 0)),
            (":e B/<CR>3G<C-o>", ("b.txt", 0, 0)),
            ("3G3G:e B/<CR><C-o>", ("a.txt", 2, 0)),
            ("3G3G:e B/<CR><C-o>''", ("a.txt", 0, 0)),
            ("3G:e B/<CR>3G<C-o><C-o>''", ("a.txt", 0, 0)),
            ("3G:e B/<CR>3G<C-o><C-o><C-i>''", ("b.txt", 0, 0)),
        ],
    );
}

#[test]
fn buffer_commands_keep_the_position_that_was_left() {
    check(
        "buffer",
        &[
            (":e B/<CR>4Gl:bp<CR>``", ("a.txt", 3, 1)),
            (":e B/<CR>4Gl:bf<CR>``", ("a.txt", 3, 1)),
            (":e B/<CR>3G:e A/<CR>4G:bn<CR>''", ("b.txt", 3, 0)),
            ("3G5G:bn<CR>''", ("a.txt", 2, 0)),
        ],
    );
}

#[test]
fn each_window_has_its_own_previous_context() {
    check(
        "window",
        &[
            ("3G5G<C-w>s''", ("a.txt", 2, 0)),
            ("3G5G<C-w>s2G<C-w>w''", ("a.txt", 2, 0)),
            ("3G<C-w>s3G5G<C-w>w6G<C-w>w''", ("a.txt", 2, 0)),
            ("3G5G<C-w>s:e B/<CR><C-w>w''", ("a.txt", 2, 0)),
            ("3G5G:sp B/<CR><C-w>w''", ("a.txt", 2, 0)),
            ("3G5G<C-w>v:e B/<CR><C-w>q''", ("a.txt", 2, 0)),
            ("3G5G:sp<CR>6G<C-w>c''", ("a.txt", 2, 0)),
            ("5G6G<C-w>sgg3Gdj<C-w>w''", ("a.txt", 3, 0)),
        ],
    );
}

#[test]
fn an_operator_or_an_edit_uses_the_previous_context_of_the_file_shown() {
    let files = Files::new("operator");
    for (keys, expected) in [
        ("2jG:e B/<CR>''x", "1\nb2\nb3\nb4\n"),
        (":e B/<CR>2Gd''", "b3\nb4\n"),
        (":e B/<CR>Ozz<Esc>''ix<Esc>", "zz\nxb1\nb2\nb3\nb4\n"),
    ] {
        assert_eq!(files.after(keys).buffer().content(), expected, "{keys}");
    }
}
