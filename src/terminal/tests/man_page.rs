//! `{Visual}K` with a stand-in for `man`, so no test needs installed pages.

use super::handle_key;
use crate::config::Settings;
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;

fn fake_man(
    args: &[&str],
    width: usize,
    _interrupted: &mut dyn FnMut() -> bool,
) -> Result<Option<String>, String> {
    Ok(match args {
        ["-w", "3", "printf"] => Some("/m/man3/printf.3\n".into()),
        ["-w", "printf"] => Some("/m/man1/printf.1\n".into()),
        ["-w", "ls"] => Some("/m/man1/ls.1.gz\n".into()),
        ["-w", "git_commit"] => Some("/m/man1/git_commit.1\n".into()),
        [path] => Some(format!("\n\n{path} at {width}\nB\u{8}Bo\u{8}old\nsecond\n")),
        _ => None,
    })
}

fn no_man(
    _args: &[&str],
    _width: usize,
    _interrupted: &mut dyn FnMut() -> bool,
) -> Result<Option<String>, String> {
    Err("man: the `man` program was not found".to_string())
}

fn editor(text: &str) -> Editor {
    let mut editor = Editor::new(Settings::default());
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor.man_program = fake_man;
    editor
}

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn after(text: &str, keys: &str) -> Editor {
    let mut editor = editor(text);
    feed(&mut editor, keys);
    editor
}

fn status(editor: &Editor) -> &str {
    editor.status_message.as_deref().unwrap_or("")
}

#[test]
fn k_opens_the_page_in_a_read_only_split() {
    let editor = after("printf(3)\n", "v$hK");

    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(editor.panes().len(), 2);
    assert_eq!(editor.buffer().display_name(), "man://printf(3)");
    assert!(editor.buffer().is_read_only());
    assert!(editor.buffer().path.is_none());
    assert_eq!((editor.cursor.line, editor.cursor.col), (0, 0));
    let text = editor.buffer().content();
    assert!(text.starts_with("/m/man3/printf.3 at "), "{text:?}");
    assert!(text.ends_with("\nBold\nsecond\n"), "{text:?}");
}

#[test]
fn the_page_cannot_be_edited_or_saved() {
    let mut editor = after("ls\n", "veK");
    let page = editor.buffer().content();

    feed(&mut editor, "xddiz<Esc>p:w<CR>");

    assert_eq!(editor.buffer().content(), page);
    assert!(!editor.buffer().dirty);
    assert!(editor.buffer().path.is_none());
}

#[test]
fn the_page_goes_away_with_its_window() {
    for keys in ["q", ":q<CR>", "<C-w>c", "<C-w>k<C-w>o"] {
        let mut editor = after("ls\n", "veK");

        feed(&mut editor, keys);

        assert_eq!(editor.panes().len(), 1, "{keys}");
        assert_eq!(editor.buffers().len(), 1, "{keys}");
        assert_eq!(editor.buffer().content(), "ls\n", "{keys}");
        assert!(!editor.should_quit, "{keys}");
    }
}

#[test]
fn a_second_k_uses_the_same_window() {
    let mut editor = after("ls\nprintf\n", "veK<C-w>k");

    feed(&mut editor, "j0veK");

    assert_eq!(editor.buffer().display_name(), "man://printf(1)");
    assert_eq!(editor.panes().len(), 2);
    assert_eq!(editor.buffers().len(), 2);
}

#[test]
fn k_in_the_page_looks_up_what_is_selected_there() {
    let mut editor = after("ls\n", "veK");
    editor.man_program = |args, _, _| {
        Ok(match args {
            ["-w", "second"] => Some("/m/man1/second.1".into()),
            [_] => Some("another page\n".into()),
            _ => None,
        })
    };

    feed(&mut editor, "GveK");

    assert_eq!(editor.panes().len(), 2);
    assert_eq!(editor.buffer().display_name(), "man://second(1)");
    assert_eq!(editor.buffer().content(), "another page\n");
    assert_eq!(editor.cursor.line, 0);
}

#[test]
fn a_count_names_the_section_and_spaces_become_underscores() {
    let editor_with_count = after("printf\n", "ve3K");
    assert_eq!(editor_with_count.buffer().display_name(), "man://printf(3)");

    let two_words = after("git commit\n", "v$hK");
    assert_eq!(two_words.buffer().display_name(), "man://git_commit(1)");

    let whole_line = after("  ls  \n", "VK");
    assert_eq!(whole_line.buffer().display_name(), "man://ls(1)");

    let block = after("xx ls yy\n", "3l<C-v>lK");
    assert_eq!(block.buffer().display_name(), "man://ls(1)");
}

#[test]
fn several_lines_are_no_name_and_visual_mode_stays() {
    for keys in ["vjK", "VjK", "<C-v>jK"] {
        let editor = after("ls\nls\n", keys);

        assert!(editor.mode.is_visual(), "{keys}");
        assert_eq!(editor.panes().len(), 1, "{keys}");
    }
}

#[test]
fn a_page_that_cannot_be_shown_says_why() {
    for (text, expected) in [
        ("nothing\n", "man.lua: no manual entry for nothing"),
        ("-P\n", "man.lua: invalid manpage reference \"-P\""),
        ("/etc/hosts\n", "man.lua: no manual entry for /etc/hosts"),
    ] {
        let editor = after(text, "v$hK");

        assert_eq!(status(&editor), expected, "{text}");
        assert_eq!(editor.mode, Mode::Normal, "{text}");
        assert_eq!(editor.panes().len(), 1, "{text}");
    }

    let mut without_man = editor("ls\n");
    without_man.man_program = no_man;
    feed(&mut without_man, "veK");
    assert_eq!(status(&without_man), "man: the `man` program was not found");
    assert_eq!(without_man.panes().len(), 1);
}

#[test]
fn a_missing_page_stops_a_macro() {
    let mut editor = after("nothing\n", "qqveKA!<Esc>q0");
    assert_eq!(editor.buffer().content(), "nothing!\n");

    feed(&mut editor, "@q");

    assert_eq!(editor.buffer().content(), "nothing!\n");
}

#[test]
fn normal_mode_k_is_still_hover() {
    let editor = after("ls\n", "K");

    assert_eq!(editor.panes().len(), 1);
}
