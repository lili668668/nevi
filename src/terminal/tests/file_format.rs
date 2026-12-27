//! 'fileformat' where the Neovim comparison cannot see it: the bytes of files,
//! messages, rendering, language servers, formatters, git and the clipboard.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::{handle_key, render_editor_to_string, screen_row_text};
use crate::editor::file_format::FileFormat;
use crate::editor::save_test_support::Fixture;
use crate::editor::{Editor, RegisterContent};
use crate::input::key_notation::parse_key_sequence;
use crate::lsp::path_to_uri;
use crate::lsp::types::TextEdit;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_on(path: &Path) -> Editor {
    let mut editor = Editor::default();
    editor.languages_config = Default::default();
    editor.set_size(80, 24);
    editor.open_file(path.to_path_buf()).unwrap();
    editor
}

fn status(editor: &Editor) -> &str {
    editor.status_message.as_deref().unwrap_or("")
}

fn bytes(path: &Path) -> String {
    String::from_utf8(std::fs::read(path).unwrap()).unwrap()
}

fn format_of(editor: &Editor) -> FileFormat {
    editor.buffer().file_format()
}

/// What another program writes, later than anything the editor has seen.
fn change_outside(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() + Duration::from_secs(60))
        .unwrap();
}

/// File contents, each with what a save leaves: only a missing final line end
/// is added, a CRLF in a `dos` file.
fn contents_and_saved() -> Vec<(String, String)> {
    let mut cases: Vec<(String, String)> = [
        ("", ""),
        ("\r\n", "\r\n"),
        ("\n", "\n"),
        ("\r", "\r\n"),
        ("a", "a\n"),
        ("a\r", "a\r\n"),
        ("a\r\n", "a\r\n"),
        ("a\r\nb", "a\r\nb\r\n"),
        ("a\r\nb\r", "a\r\nb\r\r\n"),
        ("a\r\n\r\nb\r\n", "a\r\n\r\nb\r\n"),
        ("a\r\nb\n", "a\r\nb\n"),
        ("a\nb\r\n", "a\nb\r\n"),
        ("a\r\r\nb\r\n", "a\r\r\nb\r\n"),
        ("a\rb\r\nc\r\n", "a\rb\r\nc\r\n"),
        ("a\rb\nc\r", "a\rb\nc\r\n"),
        (
            "\u{4e2d}\u{6587} e\u{301}\r\n\u{1f600}x\r\n",
            "\u{4e2d}\u{6587} e\u{301}\r\n\u{1f600}x\r\n",
        ),
        (
            "\u{4e2d}\u{6587} e\u{301}\r\n\u{1f600}x\n",
            "\u{4e2d}\u{6587} e\u{301}\r\n\u{1f600}x\n",
        ),
        ("a\r\n\u{1a}", "a\r\n\u{1a}\r\n"),
    ]
    .map(|(text, saved)| (text.to_string(), saved.to_string()))
    .into();
    let dos = "a line of a large file\r\n".repeat(20_000);
    let mixed = format!("{dos}last\n");
    cases.push((dos.clone(), dos));
    cases.push((mixed.clone(), mixed));
    cases
}

/// Write the current buffer in one of the ways there is, and give the file that
/// was written.
fn write_by(editor: &mut Editor, way: &str, path: &Path) -> PathBuf {
    let other = path.with_extension("other");
    match way {
        ":w other" => feed(editor, &format!(":w {}<CR>", other.display())),
        "autosave" => editor
            .save_buffer(editor.current_buffer_index(), false)
            .unwrap(),
        "ZZ" => feed(editor, "ZZ"),
        command => feed(editor, &format!("{command}<CR>")),
    }
    match way {
        ":w other" => other,
        _ => path.to_path_buf(),
    }
}

const WAYS_TO_WRITE: [&str; 4] = [":w", ":w other", ":wq", "autosave"];
/// These write only a buffer that has changes.
const WAYS_TO_WRITE_CHANGES: [&str; 4] = [":wa", ":x", ":update", "ZZ"];

#[test]
fn opening_and_writing_a_file_keeps_every_byte() {
    let scratch = Fixture::new();
    for (text, saved) in contents_and_saved() {
        for way in WAYS_TO_WRITE {
            let path = scratch.file("case.txt", &text);
            let mut editor = editor_on(&path);
            let written = write_by(&mut editor, way, &path);
            assert!(
                bytes(&written) == saved,
                "{way} {:?}",
                &text[..text.len().min(40)]
            );
        }
    }
}

#[test]
fn writing_after_an_edit_changes_only_the_edited_line() {
    let scratch = Fixture::new();
    for (text, saved) in contents_and_saved() {
        for way in WAYS_TO_WRITE.into_iter().chain(WAYS_TO_WRITE_CHANGES) {
            let path = scratch.file("case.txt", &text);
            let mut editor = editor_on(&path);
            feed(&mut editor, "0iX<Esc>");
            let written = write_by(&mut editor, way, &path);
            let expected = match text.is_empty() {
                true => "X\n".to_string(),
                false => format!("X{saved}"),
            };
            assert!(
                bytes(&written) == expected,
                "{way} {:?}",
                &text[..text.len().min(40)]
            );
        }
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "stand-in formatter or server is a Unix tool (sh, sed, cat, false); see WINDOWS.md"
)]
fn format_on_save_keeps_every_byte() {
    let scratch = Fixture::new();
    for (text, saved) in contents_and_saved() {
        let mut editor = scratch.editor("a.md");
        scratch.formatter(&mut editor, "cat", &[]);
        let path = scratch.file("a.md", &text);
        editor.reload().unwrap();
        feed(&mut editor, ":w<CR>");
        assert!(bytes(&path) == saved, "{:?}", &text[..text.len().min(40)]);
    }
}

#[test]
fn undo_and_redo_across_a_write_keep_the_line_ends() {
    let scratch = Fixture::new();
    let path = scratch.file("dos.txt", "ab\r\ncd\r\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, "Jx:w<CR>");
    assert_eq!(bytes(&path), "abcd\r\n");
    feed(&mut editor, "uu:w<CR>");
    assert_eq!(bytes(&path), "ab\r\ncd\r\n");
    feed(&mut editor, "<C-r><C-r>:w<CR>");
    assert_eq!(bytes(&path), "abcd\r\n");
}

#[test]
fn reloading_and_opening_find_the_format_again() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "a\r\nb\r\n");
    let other = scratch.file("b.txt", "c\nd\n");
    let mut editor = editor_on(&path);
    assert_eq!(format_of(&editor), FileFormat::Dos);

    change_outside(&path, "a\nb\n");
    feed(&mut editor, "x:w<CR>");
    assert_eq!(
        bytes(&path),
        "a\nb\n",
        "a write must not overwrite the change"
    );

    feed(&mut editor, ":e!<CR>");
    assert_eq!(format_of(&editor), FileFormat::Unix);
    assert_eq!(editor.buffer().content(), "a\nb\n");

    change_outside(&path, "a\r\nz\r\n");
    editor.reload().unwrap();
    assert_eq!(format_of(&editor), FileFormat::Dos);
    assert_eq!(editor.buffer().content(), "a\nz\n");

    feed(&mut editor, &format!(":e {}<CR>", other.display()));
    assert_eq!(format_of(&editor), FileFormat::Unix);
    feed(&mut editor, ":w<CR>");
    assert_eq!(bytes(&other), "c\nd\n");
}

#[test]
fn set_fileformat_converts_the_file() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "a\r\nb\r\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, ":set ff?<CR>");
    assert_eq!(status(&editor), "  fileformat=dos");
    feed(&mut editor, ":set fileformat<CR>");
    assert_eq!(status(&editor), "  fileformat=dos");
    feed(&mut editor, ":set ff=unix<CR>");
    assert!(editor.buffer().dirty);
    feed(&mut editor, ":w<CR>");
    assert_eq!(bytes(&path), "a\nb\n");
    assert!(!editor.buffer().dirty);
    feed(&mut editor, ":set fileformat=dos<CR>:w<CR>");
    assert_eq!(bytes(&path), "a\r\nb\r\n");
}

#[test]
fn a_cr_stays_in_the_line_when_a_unix_file_becomes_dos() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "a\r\nb\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, ":set ff=dos<CR>:w<CR>");

    assert_eq!(bytes(&path), "a\r\r\nb\r\n");
}

/// Neovim's 'modified' is also set while 'fileformat' differs from the file's,
/// and undo leaves the option alone.
#[test]
fn set_fileformat_modifies_the_buffer_until_it_is_set_back() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "ab\r\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, ":set ff=dos<CR>");
    assert!(!editor.buffer().dirty, "nothing changed");
    feed(&mut editor, ":set ff=unix<CR>u");
    assert_eq!(format_of(&editor), FileFormat::Unix);
    assert!(editor.buffer().dirty);
    feed(&mut editor, ":set ff=dos<CR>");
    assert!(!editor.buffer().dirty);

    feed(&mut editor, "x:set ff=unix<CR>:set ff=dos<CR>");
    assert!(editor.buffer().dirty, "the text changed too");
    feed(&mut editor, ":w<CR>:set ff=unix<CR>");
    assert!(editor.buffer().dirty);
}

#[test]
fn set_fileformat_refuses_what_it_cannot_do() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "a\n");
    let mut editor = editor_on(&path);

    for args in ["ff=mac", "ff=", "ff=DOS", "noff", "ff!"] {
        feed(&mut editor, &format!(":set {args}<CR>"));
        assert_eq!(status(&editor), format!("E: Invalid argument: {args}"));
        assert_eq!(format_of(&editor), FileFormat::Unix, "{args}");
    }

    editor.buffer_mut().set_read_only(true);
    feed(&mut editor, ":set ff=dos<CR>");
    assert_eq!(status(&editor), "E: Buffer is read-only");
    assert_eq!(format_of(&editor), FileFormat::Unix);
    assert!(!editor.buffer().dirty);
}

#[test]
fn messages_name_the_dos_format() {
    let scratch = Fixture::new();
    let dos = scratch.file("dos.txt", "a\r\n");
    let unix = scratch.file("unix.txt", "a\n");
    let mut editor = editor_on(&unix);

    feed(&mut editor, &format!(":e {}<CR>", dos.display()));
    assert_eq!(status(&editor), "\"dos.txt\" [dos]");
    feed(&mut editor, ":w<CR>");
    assert_eq!(status(&editor), "\"dos.txt\" [dos] written");
    editor.save().unwrap();
    assert_eq!(status(&editor), "\"dos.txt\" [dos] written");

    feed(&mut editor, &format!(":e {}<CR>", unix.display()));
    assert_eq!(status(&editor), "\"unix.txt\"");
    feed(&mut editor, ":w<CR>");
    assert_eq!(status(&editor), "\"unix.txt\" written");
}

/// Numbers from Neovim 0.11.6 on the same files.
#[test]
fn g_ctrl_g_counts_both_bytes_of_a_dos_line_end() {
    let scratch = Fixture::new();
    for (text, keys, message) in [
        (
            "\u{e9} x\r\nc\r\n",
            "j",
            "Col 1 of 1; Line 2 of 2; Word 3 of 3; Char 6 of 8; Byte 7 of 9",
        ),
        (
            "ab\r\n\r\ncd\r\n",
            "j",
            "Col 1 of 0; Line 2 of 3; Word 1 of 2; Byte 6 of 10",
        ),
        (
            "\r\n",
            "",
            "Col 1 of 0; Line 1 of 1; Word 0 of 0; Byte 2 of 2",
        ),
        (
            "a\r\nbb\n",
            "",
            "Col 1 of 2-3; Line 1 of 2; Word 1 of 2; Byte 1 of 6",
        ),
    ] {
        let mut editor = editor_on(&scratch.file("a.txt", text));
        feed(&mut editor, &format!("{keys}g<C-g>"));
        assert_eq!(status(&editor), message, "{text:?}");
    }
}

#[test]
fn a_cr_in_a_unix_file_draws_as_neovim_shows_it() {
    let scratch = Fixture::new();
    let editor = editor_on(&scratch.file("a.txt", "ab\r\ncd\n"));

    let screen = render_editor_to_string(&editor);

    assert!(screen_row_text(&screen, 0).contains("ab^M"));
    assert!(!screen_row_text(&screen, 1).contains("^M"));
}

fn edit(line: usize, end_line: usize, new_text: &str) -> TextEdit {
    TextEdit {
        start_line: line,
        start_col: 0,
        end_line,
        end_col: 1,
        new_text: new_text.to_string(),
    }
}

/// A server is sent the file's own line ends, as Neovim sends them, and may
/// answer with either.
#[test]
fn server_edits_to_an_open_dos_file_add_no_second_cr() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "a\r\nb\r\n");
    for new_text in ["x\r\ny", "x\ny"] {
        let mut editor = editor_on(&path);
        assert_eq!(editor.buffer().file_text(), "a\r\nb\r\n");

        editor.apply_text_edits(&[edit(0, 0, new_text)]);

        assert_eq!(editor.buffer().content(), "x\ny\nb\n");
        assert_eq!(editor.buffer().file_text(), "x\r\ny\r\nb\r\n");
    }
}

#[test]
fn server_edits_keep_the_crs_of_a_mixed_file() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "a\r\nb\n");
    let mut editor = editor_on(&path);

    editor.apply_text_edits(&[edit(1, 1, "x\r\ny")]);

    assert_eq!(editor.buffer().content(), "a\r\nx\r\ny\n");
}

#[test]
fn edits_to_a_file_that_is_not_open_keep_its_format() {
    let scratch = Fixture::new();
    for (text, new_text, written) in [
        ("a\r\nb\r\n", "x\ny", "x\r\ny\r\nb\r\n"),
        ("a\r\nb\r\n", "x\r\ny", "x\r\ny\r\nb\r\n"),
        ("a\r\nb", "x\ny", "x\r\ny\r\nb"),
        ("a\nb\n", "x\r\ny", "x\ny\nb\n"),
        ("a\r\nb\n", "x", "x\r\nb\n"),
    ] {
        let path = scratch.file("closed.txt", text);
        let mut editor = Editor::default();

        let outcome =
            editor.apply_workspace_edit(&[(path_to_uri(&path), vec![edit(0, 0, new_text)])]);

        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(bytes(&path), written, "{text:?} {new_text:?}");
    }
}

#[test]
#[cfg_attr(
    windows,
    ignore = "stand-in formatter or server is a Unix tool (sh, sed, cat, false); see WINDOWS.md"
)]
fn a_formatter_reads_the_files_line_ends_and_may_answer_with_either() {
    let scratch = Fixture::new();
    for (text, answer, written) in [
        ("a\r\n", "x\\r\\ny\\r\\n", "x\r\ny\r\n"),
        ("a\r\n", "x\\ny\\n", "x\r\ny\r\n"),
        ("a\n", "x\\r\\ny\\r\\n", "x\ny\n"),
        ("a\r\nb\n", "x\\r\\ny\\n", "x\r\ny\n"),
    ] {
        let mut editor = scratch.editor("a.md");
        let path = scratch.file("a.md", text);
        editor.reload().unwrap();
        let format = format_of(&editor);
        let seen = scratch.0.join("seen");
        let script = format!("cat > \"$1\"; printf '{answer}'");
        scratch.formatter(
            &mut editor,
            "sh",
            &["-c", &script, "formatter", seen.to_str().unwrap()],
        );

        feed(&mut editor, ":w<CR>");

        assert_eq!(bytes(&seen), text, "sent for {text:?}");
        assert_eq!(bytes(&path), written, "{text:?} {answer}");
        assert_eq!(format_of(&editor), format);
    }
}

#[test]
fn git_signs_compare_a_dos_file_as_it_is_on_disk() {
    let scratch = Fixture::new();
    scratch.file("a.txt", "a\r\nb\r\n");
    let root = crate::paths::canonicalize(&scratch.0).unwrap();
    let repository = git2::Repository::init(&root).unwrap();
    let mut index = repository.index().unwrap();
    index.add_path(Path::new("a.txt")).unwrap();
    let tree = repository.find_tree(index.write_tree().unwrap()).unwrap();
    let signature = git2::Signature::now("Nevi Test", "nevi-test@example.com").unwrap();
    repository
        .commit(Some("HEAD"), &signature, &signature, "one", &tree, &[])
        .unwrap();
    let mut editor = Editor::default();
    editor.set_project_root(root.clone());
    editor.init_git();
    editor.open_file(root.join("a.txt")).unwrap();

    editor.update_git_diff();
    assert_eq!(editor.current_git_diff_totals(), Some((0, 0)));
    feed(&mut editor, "jx:w<CR>");
    assert_eq!(editor.current_git_diff_totals(), Some((0, 1)));
    assert_eq!(editor.git_status_for_line(0), None);
}

/// `:s/\r$//` can no longer be what converts a file, so the CR it would look
/// for is not in the buffer.
#[test]
fn a_dos_buffer_has_no_cr_to_search_for() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "a\r\nb\r\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, ":%s/\\r$//<CR>:w<CR>");

    assert_eq!(bytes(&path), "a\r\nb\r\n");
}

#[test]
fn surround_and_pasted_text_add_no_stray_cr_to_a_dos_file() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "one\r\ntwo\r\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, "yss)");
    feed(&mut editor, "jA<Esc>");
    editor.paste_text("\r\nx\r\n");
    feed(&mut editor, ":w<CR>");

    assert_eq!(bytes(&path), "(one)\r\ntwo\r\nx\r\n\r\n");
}

#[test]
fn crlf_from_another_programs_clipboard_ends_lines_in_a_dos_file() {
    let scratch = Fixture::new();
    let path = scratch.file("a.txt", "a\r\n");
    for keys in ["p", "\"+p"] {
        let mut editor = editor_on(&path);
        editor
            .registers
            .set_clipboard(&RegisterContent::Lines("x\r\ny\r\n".to_string()));

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().content(), "a\nx\ny\n", "{keys}");
    }
}

#[test]
fn a_yanked_cr_is_put_as_it_was() {
    let scratch = Fixture::new();
    let mixed = scratch.file("mixed.txt", "a\r\nb\n");
    let dos = scratch.file("dos.txt", "z\r\n");
    for (yank, put) in [("yy", "p"), ("\"ayy", "\"ap"), ("yy", "\"+p")] {
        let mut editor = editor_on(&mixed);
        feed(&mut editor, yank);
        feed(&mut editor, &format!(":e {}<CR>", dos.display()));

        feed(&mut editor, put);

        assert_eq!(editor.buffer().content(), "z\na\r\n", "{yank} {put}");
    }
}
