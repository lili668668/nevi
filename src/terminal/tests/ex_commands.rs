//! What the Neovim comparison cannot see of Ex commands: messages, the `c`
//! prompt on screen, files, refused ranges and Ctrl+C.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::{RenderLineContextFactory, handle_key};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_with(text: &str) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor
}

fn status(editor: &Editor) -> &str {
    editor.status_message.as_deref().unwrap_or("")
}

fn content(editor: &Editor) -> String {
    editor.buffer().content()
}

/// A directory of its own, removed when the test is over.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("nevi_ex_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn editor_on(path: &Path) -> Editor {
    let mut editor = Editor::default();
    editor.set_size(80, 24);
    editor.open_file(path.to_path_buf()).unwrap();
    editor
}

fn interrupt_at_check(editor: &mut Editor, check: usize) {
    let mut checks_left = check;
    editor.set_interrupt_check(move || {
        checks_left = checks_left.saturating_sub(1);
        checks_left == 0
    });
}

fn current_match(editor: &Editor, line: usize) -> Option<(usize, usize, usize)> {
    RenderLineContextFactory::new(editor, None, 4)
        .context(line, 0, 0, &[], false, None, &[])
        .current_search_match
        .filter(|(at, ..)| *at == line)
}

#[test]
fn the_confirm_prompt_asks_and_highlights_the_match_it_means() {
    let mut editor = editor_with("foo bar foo\nfoo\n");

    feed(&mut editor, ":%s/foo/x\\ty/gc<CR>");
    assert_eq!(status(&editor), "replace with x\\ty (y/n/a/q/l/^E/^Y)?");
    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(current_match(&editor, 0), Some((0, 0, 3)));

    feed(&mut editor, "n");
    assert_eq!(current_match(&editor, 0), Some((0, 8, 11)));
    feed(&mut editor, "y");
    assert_eq!(current_match(&editor, 0), None);
    assert_eq!(current_match(&editor, 1), Some((1, 0, 3)));

    // Other keys are no answer and do not reach the buffer.
    feed(&mut editor, "dd<CR>");
    assert_eq!(content(&editor), "foo bar x\ty\nfoo\n");
    assert_eq!(current_match(&editor, 1), Some((1, 0, 3)));

    feed(&mut editor, "q");
    assert!(editor.search_matches.is_empty());
    assert_eq!(status(&editor), "");
}

#[test]
fn a_confirm_prompt_ends_when_the_text_changes_under_it() {
    let mut editor = editor_with("foo\nfoo\n");
    feed(&mut editor, ":%s/foo/x/c<CR>");

    editor.replace_buffer_content("something else\n");
    feed(&mut editor, "y");

    assert!(editor.substitute_confirm.is_none());
    assert_eq!(content(&editor), "something else\n");
}

#[test]
fn delete_takes_lines_and_leaves_the_file() {
    let scratch = Scratch::new("delete");
    let path = scratch.file("kept.txt", "one\ntwo\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, ":delete<CR>");

    assert_eq!(content(&editor), "two\n");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "one\ntwo\n");
}

#[test]
fn rm_asks_first_and_rm_bang_deletes_the_file() {
    let scratch = Scratch::new("rm");
    let path = scratch.file("gone.txt", "one\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, ":rm<CR>");
    assert!(status(&editor).ends_with("Use :rm! to confirm"));
    assert!(path.exists());

    feed(&mut editor, ":rm!<CR>");
    assert!(!path.exists());
}

#[test]
fn a_command_that_takes_no_range_never_runs_on_the_whole_file() {
    let scratch = Scratch::new("refused");
    let path = scratch.file("file.txt", "one\ntwo\nthree\n");
    let other = scratch.0.join("other.txt");
    let other_name = other.display().to_string();

    for (command, message) in [
        ("w".to_string(), "E140: Use ! to write partial buffer"),
        (
            "w!".to_string(),
            "Writing part of the buffer is not supported",
        ),
        (
            format!("w {other_name}"),
            "Writing part of the buffer is not supported",
        ),
        ("wq".to_string(), "E140: Use ! to write partial buffer"),
        ("q".to_string(), "E16: Invalid range"),
        ("q!".to_string(), "E16: Invalid range"),
        ("bd".to_string(), "E16: Invalid range"),
        (
            "ProjectReplace/one/1/".to_string(),
            "E481: No range allowed",
        ),
        ("e".to_string(), "E481: No range allowed"),
    ] {
        let mut editor = editor_on(&path);
        feed(&mut editor, "xjV");

        feed(&mut editor, &format!(":{command}<CR>"));

        assert_eq!(status(&editor), message, "{command}");
        assert!(!editor.should_quit, "{command}");
        assert_eq!(content(&editor), "ne\ntwo\nthree\n", "{command}");
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "one\ntwo\nthree\n",
            "{command}"
        );
        assert!(!other.exists(), "{command}");
    }
}

#[test]
fn writing_a_range_that_is_the_whole_buffer_is_allowed() {
    let scratch = Scratch::new("whole");
    let path = scratch.file("file.txt", "one\ntwo\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, "x:%w<CR>");

    assert_eq!(std::fs::read_to_string(&path).unwrap(), "ne\ntwo\n");
}

#[test]
fn ctrl_c_stops_a_filter_that_does_not_end() {
    let mut editor = editor_with("one\ntwo\n");
    interrupt_at_check(&mut editor, 3);
    let started = Instant::now();

    feed(&mut editor, ":%!sleep 60<CR>");

    assert!(started.elapsed() < Duration::from_secs(20));
    assert_eq!(status(&editor), "Interrupted");
    assert_eq!(content(&editor), "one\ntwo\n");
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn a_filter_is_not_run_while_it_is_typed() {
    let scratch = Scratch::new("typed");
    let witness = scratch.0.join("ran");
    let mut editor = editor_with("one\n");

    feed(&mut editor, &format!("!!touch {}", witness.display()));
    assert_eq!(editor.mode, Mode::Command);
    assert!(!witness.exists());
    feed(&mut editor, "<Esc>");

    assert!(!witness.exists());
    assert_eq!(content(&editor), "one\n");
}

#[test]
fn a_filter_says_how_its_command_ended() {
    let mut editor = editor_with("one\n");

    feed(&mut editor, ":%!false<CR>");

    assert_eq!(status(&editor), "shell returned 1");
    assert_eq!(content(&editor), "");
    feed(&mut editor, "u");
    assert_eq!(content(&editor), "one\n");
}

#[test]
fn ctrl_c_stops_a_global_and_one_undo_takes_back_what_it_did() {
    let mut editor = editor_with(&"line\n".repeat(50));
    interrupt_at_check(&mut editor, 3);

    feed(&mut editor, ":g/line/s//done/<CR>");

    assert_eq!(status(&editor), "Interrupted");
    assert_eq!(content(&editor).matches("done").count(), 2);
    feed(&mut editor, "u");
    assert_eq!(content(&editor), "line\n".repeat(50));
}

#[test]
fn a_command_that_fails_stops_the_macro_that_typed_it() {
    for command in [
        "s/zzz/x/",
        "zzz",
        "g/(/zzz",
        "'qd",
        "99d",
        "/zzz/d",
        "m99",
        "1,2quit",
        "s/a/\\=1/",
    ] {
        let mut editor = editor_with("(abc)\n");

        feed(&mut editor, &format!("qa:{command}<CR>A!<Esc>q"));
        let recorded = content(&editor);
        feed(&mut editor, "@a");

        assert_eq!(content(&editor), recorded, "{command}");
    }
}

#[test]
fn reading_a_file_with_dos_line_ends_drops_them() {
    let scratch = Scratch::new("read");
    let path = scratch.file("dos.txt", "a\r\nb\r\n");
    let mut editor = editor_with("one\n");

    feed(&mut editor, &format!(":r {}<CR>", path.display()));

    assert_eq!(content(&editor), "one\na\nb\n");
}

#[test]
fn a_file_that_cannot_be_read_says_so() {
    let mut editor = editor_with("one\n");

    feed(&mut editor, ":r /nevi/no/such/file<CR>");

    assert_eq!(status(&editor), "E484: Can't open file /nevi/no/such/file");
    assert_eq!(content(&editor), "one\n");
}

#[test]
fn a_normal_command_that_runs_itself_ends() {
    let mut editor = editor_with("one\n");
    editor
        .macros
        .set_macro('q', parse_key_sequence(":normal @q<lt>CR><CR>").unwrap());

    feed(&mut editor, "@q");

    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(content(&editor), "one\n");
}

#[test]
fn matches_across_lines_are_found_past_the_lines_searched_at_once() {
    let text = "a\nb\n".repeat(3000);
    for keys in [":%s/a\\nb/ab/<CR>", ":g/a/s/a\\nb/ab/<CR>"] {
        let mut editor = editor_with(&text);

        feed(&mut editor, keys);

        assert_eq!(content(&editor), "ab\n".repeat(3000), "{keys}");
    }
    let mut editor = editor_with(&"a\n".repeat(5000));

    feed(&mut editor, ":%s/a\\na\\na/b/<CR>");

    assert_eq!(content(&editor), "b\n".repeat(1666) + "a\na\n");
}

#[test]
fn completion_and_history_work_after_a_range() {
    for (typed, completed) in [
        ("%sor<Tab>", "%sort"),
        ("1,2norm<Tab>", "1,2normal "),
        ("'<lt>,'>sor<Tab>", "'<,'>sort"),
        (".,$w<Tab>", ".,$w"),
    ] {
        let mut editor = editor_with("one\n");

        feed(&mut editor, &format!(":{typed}"));

        assert_eq!(editor.command_line.input, completed, "{typed}");
    }
    let mut editor = editor_with("one\ntwo\nthree\n");

    feed(&mut editor, ":2,3d<CR>:<Up>");

    assert_eq!(editor.command_line.input, "2,3d");
}

/// What the queued `:w !cmd` would give its command, oldest first.
fn queued(editor: &mut Editor) -> Vec<(String, String)> {
    editor
        .pending_external_commands
        .drain(..)
        .map(|command| (command.command_line, command.input.expect("has input")))
        .collect()
}

#[test]
fn write_to_a_command_queues_the_lines_and_writes_no_file() {
    let scratch = Scratch::new("write_shell");
    let path = scratch.file("a.txt", "pear\napple\nfig\n");
    let mut editor = editor_on(&path);
    feed(&mut editor, "jdd");

    for line in [
        ":w !sort",
        ":w  !sort",
        ":write !sort",
        ":w! !sort",
        ":w!!sort",
    ] {
        feed(&mut editor, &format!("{line}<CR>"));
        assert_eq!(
            queued(&mut editor),
            [("sort".to_string(), "pear\nfig\n".to_string())],
            "{line}"
        );
    }

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "pear\napple\nfig\n"
    );
    assert_eq!(std::fs::read_dir(&scratch.0).unwrap().count(), 1);
    assert!(editor.has_unsaved_changes());
    assert_eq!(editor.buffer().path.as_deref(), Some(path.as_path()));
    assert_eq!(
        (editor.cursor.line, content(&editor)),
        (1, "pear\nfig\n".into())
    );
}

#[test]
fn write_to_a_command_takes_a_range_and_keeps_the_bar() {
    let mut editor = editor_with("one\ntwo\nthree\n");
    let sent = |command: &str, input: &str| [(command.to_string(), input.to_string())];

    feed(&mut editor, ":2,3w !cat | wc<CR>");
    assert_eq!(queued(&mut editor), sent("cat | wc", "two\nthree\n"));
    feed(&mut editor, "jVj:w !cat<CR>");
    assert_eq!(queued(&mut editor), sent("cat", "two\nthree\n"));
    feed(&mut editor, ":3,2w !cat<CR>y");
    assert_eq!(queued(&mut editor), sent("cat", "two\nthree\n"));
    feed(&mut editor, ":9w !cat<CR>");
    assert_eq!(queued(&mut editor), []);
    assert_eq!(status(&editor), "E16: Invalid range");
    feed(&mut editor, ":w !<CR>");
    assert_eq!(queued(&mut editor), []);
}

#[test]
fn write_to_a_command_runs_once_for_each_line_of_a_global() {
    let mut editor = editor_with("one\ntwo\nthree\n");

    feed(&mut editor, ":g/o/.w !cat<CR>");

    let inputs: Vec<String> = queued(&mut editor).into_iter().map(|sent| sent.1).collect();
    assert_eq!(inputs, ["one\n", "two\n"]);
}

#[test]
fn write_to_a_command_sends_the_line_ends_of_the_file() {
    let scratch = Scratch::new("write_shell_dos");
    let path = scratch.file("dos.txt", "one\r\ntwo\r\n");
    let mut editor = editor_on(&path);

    feed(&mut editor, ":w !cat<CR>:2w !cat<CR>");

    let inputs: Vec<String> = queued(&mut editor).into_iter().map(|sent| sent.1).collect();
    assert_eq!(inputs, ["one\r\ntwo\r\n", "two\r\n"]);
}

#[test]
fn write_to_a_command_names_the_current_and_the_alternate_file() {
    let scratch = Scratch::new("write_shell_names");
    let first = scratch.file("first.txt", "a\n");
    let second = scratch.file("second.txt", "b\n");
    let mut editor = editor_on(&second);

    feed(&mut editor, ":w !echo #<CR>");
    assert!(status(&editor).starts_with("E194"), "{}", status(&editor));
    editor.open_file(first.clone()).unwrap();
    feed(&mut editor, r":w !tee % # \% \# %:p<CR>");
    assert_eq!(status(&editor), "Filename modifiers are not supported");
    feed(&mut editor, r":w !tee % # \% \#<CR>");

    let commands: Vec<String> = queued(&mut editor).into_iter().map(|sent| sent.0).collect();
    assert_eq!(
        commands,
        [format!("tee {} {} % #", first.display(), second.display())]
    );

    let mut unnamed = editor_with("a\n");
    feed(&mut unnamed, ":w !tee %<CR>");
    assert!(status(&unnamed).starts_with("E499"), "{}", status(&unnamed));
    assert_eq!(queued(&mut unnamed), []);
}

#[test]
fn an_escaped_bang_starts_a_file_name() {
    let scratch = Scratch::new("write_bang_name");
    let target = scratch.0.join("!name");
    let mut editor = editor_with("a\n");

    let parsed = crate::commands::parse_command(r"w \!name");
    assert!(matches!(
        parsed,
        crate::commands::Command::Write(Some(path)) if path == Path::new("!name")
    ));
    feed(&mut editor, &format!(":w {}<CR>", target.display()));

    assert!(editor.pending_external_commands.is_empty());
    assert_eq!(std::fs::read_to_string(target).unwrap(), "a\n");
}

#[cfg(unix)]
#[test]
fn a_command_given_lines_gets_them_and_need_not_read_them() {
    let scratch = Scratch::new("write_shell_run");
    let out = scratch.0.join("out");
    let run = |command_line: String, input: String| {
        crate::shell::ExternalCommand {
            command_line,
            input: Some(input),
        }
        .run()
        .unwrap()
    };

    assert!(run(format!("cat > '{}'", out.display()), "a\nb\n".into()).success());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "a\nb\n");
    assert!(run("true".into(), "line\n".repeat(1_000_000)).success());
    assert_eq!(run("exit 3".into(), String::new()).code(), Some(3));
}
