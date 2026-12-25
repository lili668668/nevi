//! What the Neovim comparison cannot see of a search: messages, highlights,
//! the counter, the time limit and the prompt keys it cannot type.

use std::time::{Duration, Instant};

use super::{RenderLineContextFactory, RenderTextOptions};
use super::{handle_key, render_line_text_with_context};
use crate::config::{KeymapEntry, Settings};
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

fn cursor(editor: &Editor) -> (usize, usize) {
    (editor.cursor.line, editor.cursor.col)
}

#[test]
fn a_pattern_that_cannot_be_read_says_why_and_stays_put() {
    for (keys, message) in [
        ("/\\(a<CR>", "E54: Unmatched \\("),
        (
            "?a**<CR>",
            "E871: (NFA regexp) Can't have a multi follow a multi",
        ),
        ("/\\1<CR>", "E65: Illegal back reference"),
        ("/~<CR>", "E33: No previous substitute regular expression"),
        ("/a/e;<CR>", "E386: Expected '?' or '/' after ';'"),
        (
            "/\\%2l\\n<CR>",
            "Not supported in a search pattern: a position atom (\\%l, \\%c, \\%v, \\%V, \\%#, \\%'m) in a pattern that spans lines",
        ),
    ] {
        let mut editor = editor_with("one\nabc\n");
        feed(&mut editor, keys);
        assert_eq!(status(&editor), message, "{keys}");
        assert_eq!(editor.mode, Mode::Normal, "{keys}");
        assert_eq!(cursor(&editor), (0, 0), "{keys}");
    }
}

#[test]
fn the_not_found_message_leaves_the_offset_out() {
    let mut editor = editor_with("one\n");
    feed(&mut editor, "/zzz/e+1<CR>");
    assert_eq!(status(&editor), "E486: Pattern not found: zzz");
    assert_eq!(editor.search.last_pattern.as_deref(), Some("zzz"));
    assert_eq!(
        editor.search.history.last().map(String::as_str),
        Some("zzz/e+1")
    );
}

#[test]
fn a_pattern_that_backtracks_too_much_stops_with_an_error() {
    let mut editor = editor_with(&format!("x{}\n", "a".repeat(20_000)));
    let started = Instant::now();

    feed(&mut editor, "/\\(a*\\)*\\1\\(a*\\)*\\2b");
    assert_eq!(editor.mode, Mode::Search);
    feed(&mut editor, "<CR>");

    assert!(status(&editor).starts_with("Pattern took too long to match"));
    assert_eq!(cursor(&editor), (0, 0));
    assert!(started.elapsed() < Duration::from_secs(60));
}

#[test]
fn highlights_cover_matches_across_lines_and_line_ends() {
    let mut editor = editor_with("one two\nthree\n\n");

    feed(&mut editor, "/two\\nth<CR>");
    assert_eq!(editor.search_matches, vec![(0, 4, 8), (1, 0, 2)]);
    assert_eq!(editor.search_multiline_matches, vec![((0, 4), (1, 2))]);
    assert_eq!(editor.search.match_stats, Some((1, 1)));

    feed(&mut editor, "/$<CR>");
    assert_eq!(editor.search_matches, vec![(0, 7, 8), (1, 5, 6), (2, 0, 1)]);
}

#[test]
fn a_match_on_a_line_break_takes_a_cell_past_the_text() {
    let mut editor = editor_with("ab\n\ncd\n");
    feed(&mut editor, "/$<CR>");
    let factory = RenderLineContextFactory::new(&editor, None, 4);

    for (line, text, cells) in [(0, "ab", 3), (1, "", 1), (2, "cd", 3)] {
        let context = factory.context(line, 0, 0, &[], false, None, &[]);
        let options = RenderTextOptions {
            extend_visual_selection_past_line_end: true,
        };
        let rendered = render_line_text_with_context(&mut Vec::new(), text, &context, options);

        assert_eq!(rendered.unwrap(), cells, "line {line}");
    }
}

#[test]
fn every_line_of_the_match_under_the_cursor_is_current() {
    let mut editor = editor_with("one two\nthree\ntwo\nthis\n");
    feed(&mut editor, "/two\\nth<CR>");
    let factory = RenderLineContextFactory::new(&editor, None, 4);
    let current = |line| {
        factory
            .context(line, 0, 0, &[], false, None, &[])
            .current_search_match
            .filter(|(at, ..)| *at == line)
    };

    assert_eq!(current(0), Some((0, 4, usize::MAX)));
    assert_eq!(current(1), Some((1, 0, 2)));
    assert_eq!(current(2), None);
    assert_eq!(current(3), None);
}

#[test]
fn highlights_and_counter_follow_the_pattern_without_its_offset() {
    let mut editor = editor_with("cat cot\ncut\n");

    feed(&mut editor, "/c.t/e<CR>");

    assert_eq!(cursor(&editor), (0, 2));
    assert_eq!(editor.search_matches, vec![(0, 0, 3), (0, 4, 7), (1, 0, 3)]);
    assert_eq!(editor.search.match_stats, Some((1, 3)));
}

#[test]
fn typing_previews_the_start_of_a_match_with_an_end_offset() {
    let mut editor = editor_with("x one two one\n");

    feed(&mut editor, "/one/e");
    assert_eq!(cursor(&editor), (0, 2));
    feed(&mut editor, "<C-g>");
    assert_eq!(cursor(&editor), (0, 10));
    feed(&mut editor, "<CR>");
    assert_eq!(cursor(&editor), (0, 4));
}

#[test]
fn a_carriage_return_is_not_part_of_the_line() {
    let mut editor = editor_with("ab\r\ncd\r\n");

    feed(&mut editor, "/b$<CR>");
    assert_eq!(cursor(&editor), (0, 1));
    feed(&mut editor, "/d\\n<CR>");
    assert_eq!(cursor(&editor), (1, 1));
}

#[test]
fn substitute_reads_its_pattern_as_a_search_does() {
    let mut editor = editor_with("abc a.c\n");

    feed(&mut editor, ":%s/a.c/x/g<CR>");

    assert_eq!(editor.buffer().content(), "x x\n");
}

#[test]
fn escape_from_a_mapping_runs_the_search_and_ctrl_c_cancels_it() {
    for (to, landed) in [("/two<Esc>", (0, 4)), ("/two<C-c>", (0, 0))] {
        let mut settings = Settings::default();
        settings.keymap.normal.push(KeymapEntry {
            from: "Q".to_string(),
            to: to.to_string(),
        });
        let mut editor = Editor::new(settings);
        editor.set_size(80, 24);
        editor.replace_buffer_content("one two\n");

        feed(&mut editor, "Q");

        assert_eq!(cursor(&editor), landed, "{to}");
        assert_eq!(editor.mode, Mode::Normal, "{to}");
    }
}

#[test]
fn dot_after_a_mapped_operator_search_runs_the_mapping_again() {
    let mut settings = Settings::default();
    settings.keymap.normal.push(KeymapEntry {
        from: "Q".to_string(),
        to: "d/two<CR>".to_string(),
    });
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content("one two\none two\n");

    feed(&mut editor, "Qj0.");

    assert_eq!(editor.buffer().content(), "two\ntwo\n");
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn a_typed_escape_cancels_the_search_of_an_operator() {
    let mut editor = editor_with("one two\n");

    feed(&mut editor, "d/two<Esc>x");

    assert_eq!(editor.buffer().content(), "ne two\n");
}
