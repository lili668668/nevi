use super::{
    PartialRenderKind, RenderLineContextFactory, Terminal, execute_command, fade_toward,
    handle_key, render_editor_to_string,
};
use crate::commands::Command;
use crate::config::{KeymapEntry, LeaderMapping, Settings, SignColumn, WrapWidth};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crate::labeled_jump::LabeledJumpTarget;
use crate::syntax::{HighlightSpan, SyntaxStyle};
use crate::terminal::execute_timed_out_leader_action;
use crossterm::style::Color;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn sized(settings: Settings, width: u16, height: u16, text: &str) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(width, height);
    editor.replace_buffer_content(text);
    editor
}

fn editor_with(text: &str) -> Editor {
    sized(Settings::default(), 80, 12, text)
}

fn cursor(editor: &Editor) -> (usize, usize) {
    (editor.cursor.line, editor.cursor.col)
}

fn targets(editor: &Editor) -> &[LabeledJumpTarget] {
    &editor
        .labeled_jump
        .as_ref()
        .expect("jump is active")
        .targets
}

fn positions(editor: &Editor) -> Vec<(usize, usize)> {
    targets(editor)
        .iter()
        .map(|target| (target.line, target.col))
        .collect()
}

fn label_at(editor: &Editor, line: usize, col: usize) -> char {
    targets(editor)
        .iter()
        .find(|target| (target.line, target.col) == (line, col))
        .and_then(|target| target.label)
        .unwrap_or_else(|| panic!("no label at {line}:{col} in {:?}", targets(editor)))
}

fn jump_to(editor: &mut Editor, line: usize, col: usize) {
    let label = label_at(editor, line, col);
    feed(editor, &label.to_string());
}

fn query(editor: &Editor) -> &str {
    &editor.labeled_jump.as_ref().expect("jump is active").query
}

fn status(editor: &Editor) -> &str {
    editor.status_message.as_deref().unwrap_or_default()
}

fn no_gutter_settings() -> Settings {
    let mut settings = Settings::default();
    settings.editor.line_numbers = false;
    settings.editor.sign_column = SignColumn::No;
    settings
}

fn normal_mapping(from: &str, to: &str) -> Settings {
    let mut settings = Settings::default();
    settings.keymap.normal.push(KeymapEntry {
        from: from.to_string(),
        to: to.to_string(),
    });
    settings
}

#[test]
fn s_jumps_to_the_label_typed_after_the_query() {
    let mut editor = editor_with("first old\nsecond old\nthird\n");

    feed(&mut editor, "sol");
    assert_eq!(positions(&editor), vec![(0, 6), (1, 7)]);
    jump_to(&mut editor, 1, 7);

    assert!(editor.labeled_jump.is_none());
    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(cursor(&editor), (1, 7));
    assert_eq!(editor.buffer().content(), "first old\nsecond old\nthird\n");
}

#[test]
fn leader_j_starts_the_same_labeled_jump() {
    let mut editor = editor_with("first old\nsecond old\n");

    feed(&mut editor, "<Space>jold");
    jump_to(&mut editor, 1, 7);

    assert_eq!(cursor(&editor), (1, 7));
}

#[test]
fn jump_command_starts_the_same_labeled_jump() {
    let mut editor = editor_with("first old\nsecond old\n");

    feed(&mut editor, ":Jump<CR>");

    assert_eq!(query(&editor), "");
    assert_eq!(status(&editor), "Jump: type to search, Esc cancels");
    feed(&mut editor, "old");
    jump_to(&mut editor, 1, 7);
    assert_eq!(cursor(&editor), (1, 7));
}

#[test]
fn count_before_s_is_ignored_and_does_not_reach_the_next_command() {
    let mut editor = editor_with("abcdef\n");

    feed(&mut editor, "3s<Esc>l");

    assert_eq!(cursor(&editor), (0, 1));
    assert_eq!(editor.buffer().content(), "abcdef\n");
}

#[test]
fn register_before_s_does_not_reach_the_next_command() {
    let mut editor = editor_with("abc\n");

    feed(&mut editor, "\"as<Esc>x");

    assert!(editor.registers.get(Some('a')).is_none());
}

#[test]
fn mapping_s_to_cl_restores_substitute_also_with_a_count() {
    for (keys, expected) in [("sX<Esc>", "Xbcdef\n"), ("3sX<Esc>", "Xdef\n")] {
        let mut editor = sized(normal_mapping("s", "cl"), 80, 12, "abcdef\n");

        feed(&mut editor, keys);

        assert_eq!(editor.buffer().content(), expected, "{keys}");
        assert!(editor.labeled_jump.is_none());
    }
}

#[test]
fn mapping_keys_after_s_go_to_the_jump() {
    let mut editor = sized(normal_mapping("t", "sol"), 80, 12, "xx\nfirst old\ndd\n");

    feed(&mut editor, "t");

    assert_eq!(query(&editor), "ol");
    assert_eq!(positions(&editor), vec![(1, 6)]);
    assert_eq!(editor.buffer().content(), "xx\nfirst old\ndd\n");
}

#[test]
fn mapping_keys_after_a_refused_jump_do_not_run() {
    let mut editor = sized(normal_mapping("t", "sdd"), 80, 12, "one\ntwo\n");

    feed(&mut editor, "qatq");

    assert_eq!(editor.buffer().content(), "one\ntwo\n");
    assert!(editor.labeled_jump.is_none());
    feed(&mut editor, "x");
    assert_eq!(editor.buffer().content(), "ne\ntwo\n");
}

#[test]
fn ctrl_o_s_returns_to_insert_at_the_target() {
    let mut editor = editor_with("abc\nxyz\n");

    feed(&mut editor, "iQ<C-o>syz");
    assert_eq!(editor.mode, Mode::Normal);
    jump_to(&mut editor, 1, 1);
    assert_eq!(editor.mode, Mode::Insert);
    assert_eq!(cursor(&editor), (1, 1));
    feed(&mut editor, "NEW<Esc>");

    assert_eq!(editor.buffer().content(), "Qabc\nxNEWyz\n");
    feed(&mut editor, "u");
    assert_eq!(editor.buffer().content(), "Qabc\nxyz\n");
}

#[test]
fn dot_after_a_ctrl_o_jump_repeats_the_text_typed_after_it() {
    let mut editor = editor_with("abc\nxyz\n");

    feed(&mut editor, "i<C-o>syz");
    jump_to(&mut editor, 1, 1);
    feed(&mut editor, "N<Esc>0.");

    assert_eq!(editor.buffer().content(), "abc\nNxNyz\n");
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn cancelling_a_ctrl_o_jump_returns_to_insert() {
    for keys in [
        "i<C-o>s<Esc>",
        "i<C-o>sb<C-c>",
        "i<C-o>s<BS>",
        "i<C-o><Space>j<Esc>",
    ] {
        let mut editor = editor_with("abc\n");

        feed(&mut editor, keys);

        assert_eq!(editor.mode, Mode::Insert, "{keys}");
        assert!(!editor.pending_insert_normal_once, "{keys}");
        assert!(editor.labeled_jump.is_none(), "{keys}");
        assert_eq!(editor.buffer().content(), "abc\n", "{keys}");
    }
}

#[test]
fn ctrl_o_leader_j_jumps_and_returns_to_insert() {
    let mut editor = editor_with("abc\nxyz\n");

    feed(&mut editor, "i<C-o><Space>jy");
    jump_to(&mut editor, 1, 1);
    feed(&mut editor, "N<Esc>");

    assert_eq!(editor.buffer().content(), "abc\nxNyz\n");
}

#[test]
fn ctrl_o_leader_jump_started_by_timeout_still_waits_for_the_jump() {
    let mut settings = Settings::default();
    settings.keymap.leader_mappings.push(LeaderMapping {
        key: "jj".to_string(),
        action: ":w".to_string(),
        desc: None,
    });
    let mut editor = sized(settings, 80, 12, "abc\nxyz\n");

    feed(&mut editor, "i<C-o><Space>j");
    let action = editor.leader_pending_action.take().expect("pending action");
    editor.leader_sequence = None;
    editor.leader_sequence_start = None;
    execute_timed_out_leader_action(&mut editor, &action);

    assert_eq!(editor.mode, Mode::Normal);
    feed(&mut editor, "y");
    jump_to(&mut editor, 1, 1);
    assert_eq!(editor.mode, Mode::Insert);
    assert_eq!(cursor(&editor), (1, 1));
}

#[test]
fn recording_refuses_every_entry_point() {
    for keys in ["s", "<Space>j", ":Jump<CR>"] {
        let mut editor = editor_with("abc\n");

        feed(&mut editor, &format!("qa{keys}"));

        assert!(editor.labeled_jump.is_none(), "{keys}");
        assert_eq!(
            status(&editor),
            "Jump is off while recording or replaying",
            "{keys}"
        );
    }
}

#[test]
fn recorded_macro_leaves_out_s_with_its_count_register_and_ctrl_o() {
    for (typed, recorded) in [
        ("s", ""),
        ("x12s", "x"),
        ("\"a2sl", "l"),
        ("i<C-o>sZ<Esc>", "i<C-o><Esc>Z<Esc>"),
        ("i<C-o>2sZ<Esc>", "i<C-o><Esc>Z<Esc>"),
    ] {
        let mut editor = editor_with("abcdef\n");

        feed(&mut editor, &format!("qa{typed}q"));

        let keys = editor.macros.get_macro('a').cloned().unwrap_or_default();
        let expected = parse_key_sequence(recorded).unwrap_or_default();
        assert_eq!(keys, expected, "{typed}");
    }
}

#[test]
fn replaying_a_macro_recorded_across_ctrl_o_s_gives_the_recorded_text() {
    let mut editor = editor_with("\n");
    feed(&mut editor, "qaiQ<C-o>sZ<Esc>q");
    let recorded = editor.buffer().content();

    editor.replace_buffer_content("\n");
    feed(&mut editor, "gg0@a");

    assert_eq!(editor.buffer().content(), recorded);
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn macro_playback_refuses_every_entry_point() {
    for keys in ["s", "<Space>j", ":Jump<CR>"] {
        let mut editor = editor_with("abc\n");
        editor
            .macros
            .set_macro('a', parse_key_sequence(keys).unwrap());

        feed(&mut editor, "@a");

        assert!(editor.labeled_jump.is_none(), "{keys}");
        assert_eq!(
            status(&editor),
            "Jump is off while recording or replaying",
            "{keys}"
        );
    }
}

#[test]
fn dot_playback_refuses_the_jump() {
    let mut editor = editor_with("abc\nxyz\n");

    feed(&mut editor, "iQ<C-o>syz");
    jump_to(&mut editor, 1, 1);
    feed(&mut editor, "<Esc>.");

    assert!(editor.labeled_jump.is_none());
}

#[test]
fn search_is_case_sensitive_whatever_the_search_settings_say() {
    let mut editor = editor_with("Foo foo FOO\n");
    editor.settings.editor.ignore_case = true;
    editor.settings.editor.smart_case = true;

    feed(&mut editor, "sfoo");

    assert_eq!(positions(&editor), vec![(0, 4)]);
}

#[test]
fn query_takes_spaces_unicode_and_any_length() {
    let mut editor = editor_with("x\nsay 你好 world, say 你好 again\n");

    feed(&mut editor, "ssay 你好 ag");

    assert_eq!(query(&editor), "say 你好 ag");
    assert_eq!(positions(&editor), vec![(1, 14)]);
}

#[test]
fn matches_before_the_cursor_are_reachable_and_the_jump_is_recorded() {
    let mut editor = editor_with("target\nb\nc\n");
    feed(&mut editor, "G");

    feed(&mut editor, "star");
    jump_to(&mut editor, 0, 0);
    assert_eq!(cursor(&editor), (0, 0));
    feed(&mut editor, "<C-o>");

    assert_eq!(cursor(&editor), (2, 0));
}

#[test]
fn jump_resets_the_column_vertical_motion_remembers() {
    let mut editor = editor_with("abcdefgh\nab target\nabcdefgh\n");
    feed(&mut editor, "$j");

    feed(&mut editor, "star");
    jump_to(&mut editor, 1, 3);
    feed(&mut editor, "j");

    assert_eq!(cursor(&editor), (2, 3));
}

#[test]
fn keys_that_are_not_labels_extend_the_query_even_without_matches() {
    let mut editor = editor_with("x\nfoo bar\n");

    feed(&mut editor, "sfoz");
    assert_eq!(query(&editor), "foz");
    assert!(targets(&editor).is_empty());
    assert_eq!(
        status(&editor),
        "Jump: no matches for `foz`, Backspace to edit"
    );

    feed(&mut editor, "<BS>");
    assert_eq!(query(&editor), "fo");
    assert_eq!(positions(&editor), vec![(1, 0)]);
    assert_eq!(cursor(&editor), (0, 0), "a single match does not auto jump");
}

#[test]
fn labels_survive_narrowing_and_a_typo() {
    let mut editor = editor_with("xx\nfa fo\nfo\n");

    feed(&mut editor, "sf");
    let (second, third) = (label_at(&editor, 1, 3), label_at(&editor, 2, 0));
    feed(&mut editor, "o");
    assert_eq!(
        (label_at(&editor, 1, 3), label_at(&editor, 2, 0)),
        (second, third)
    );
    feed(&mut editor, "%<BS>");

    assert_eq!(
        (label_at(&editor, 1, 3), label_at(&editor, 2, 0)),
        (second, third)
    );
}

#[test]
fn backspace_on_an_empty_query_leaves_the_jump() {
    let mut editor = editor_with("abc\n");

    feed(&mut editor, "sa<BS>");
    assert_eq!(query(&editor), "");
    assert!(targets(&editor).is_empty());
    feed(&mut editor, "<BS>");

    assert!(editor.labeled_jump.is_none());
    assert_eq!(status(&editor), "Jump cancelled");
}

#[test]
fn cancel_keys_leave_the_cursor_where_it_was() {
    for cancel in ["<Esc>", "<C-[>", "<C-c>"] {
        let mut editor = editor_with("abc abc\n");
        feed(&mut editor, "l");

        feed(&mut editor, &format!("sab{cancel}"));

        assert!(editor.labeled_jump.is_none(), "{cancel}");
        assert_eq!(cursor(&editor), (0, 1), "{cancel}");
        assert_eq!(editor.mode, Mode::Normal, "{cancel}");
    }
}

#[test]
fn enter_and_other_keys_are_ignored_while_jumping() {
    let mut editor = editor_with("abc\nabc\n");
    feed(&mut editor, "sab");
    let before = editor.labeled_jump.clone();

    feed(
        &mut editor,
        "<CR><Tab><Down><Right><PageDown><C-d><C-w><C-\\><Del>",
    );

    assert_eq!(editor.labeled_jump, before);
    assert_eq!(cursor(&editor), (0, 0));
    assert!(!editor.floating_terminal.is_visible());
}

#[test]
fn wrapped_rows_below_and_above_the_window_get_no_labels() {
    let mut settings = no_gutter_settings();
    settings.editor.wrap = true;
    settings.editor.wrap_width = WrapWidth::Columns(10);
    settings.editor.scroll_off = 0;
    let text = "z1........z2........z3........\nz4\nz5........z6........\n";
    let mut editor = sized(settings, 40, 7, text);

    feed(&mut editor, "sz");
    assert_eq!(
        positions(&editor),
        vec![(0, 0), (0, 10), (0, 20), (1, 0), (2, 0)]
    );
    feed(&mut editor, "<Esc>");

    editor.h_offset = 2;
    feed(&mut editor, "sz");
    assert_eq!(positions(&editor), vec![(0, 20), (1, 0), (2, 0), (2, 10)]);
}

#[test]
fn unwrapped_matches_outside_the_horizontal_view_get_no_labels() {
    let mut settings = no_gutter_settings();
    settings.editor.wrap = false;
    let mut editor = sized(settings, 20, 12, "q.........q........q.........q\n");
    feed(&mut editor, "$");
    assert_eq!(editor.h_offset, 10);

    feed(&mut editor, "sq");

    assert_eq!(positions(&editor), vec![(0, 10), (0, 19), (0, 29)]);
    feed(&mut editor, "<Esc>0sq");
    assert_eq!(positions(&editor), vec![(0, 0), (0, 10), (0, 19)]);
}

#[test]
fn wide_character_cut_off_at_the_right_edge_gets_no_label() {
    let mut settings = no_gutter_settings();
    settings.editor.wrap = false;
    let mut editor = sized(settings, 10, 12, ".........中\n........中\n");

    feed(&mut editor, "s中");

    assert_eq!(positions(&editor), vec![(1, 8)]);
}

#[test]
fn only_the_active_window_is_searched() {
    let mut editor = editor_with("needle\n");
    feed(&mut editor, ":vsplit<CR>");

    feed(&mut editor, "snee");

    assert_eq!(positions(&editor), vec![(0, 0)]);
}

#[test]
fn resizing_the_window_recomputes_the_matches() {
    let mut editor = editor_with("x1\nx2\nx3\nx4\n");
    feed(&mut editor, "sx");
    assert_eq!(targets(&editor).len(), 4);

    editor.set_size(80, 4);

    assert_eq!(positions(&editor), vec![(0, 0), (1, 0)]);
}

#[test]
fn jumping_clears_search_highlights_and_cancelling_keeps_them() {
    let mut editor = editor_with("ab cd\nab cd\n");
    feed(&mut editor, "/cd<CR>");
    let matches = editor.search_matches.clone();
    assert!(!matches.is_empty());

    feed(&mut editor, "sab<Esc>");
    assert_eq!(editor.search_matches, matches);

    feed(&mut editor, "sab");
    jump_to(&mut editor, 1, 0);
    assert!(editor.search_matches.is_empty());
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell {
    ch: char,
    fg: Color,
    bg: Color,
}

fn screen(editor: &Editor) -> Vec<Vec<Cell>> {
    let rendered = render_editor_to_string(editor);
    let blank = Cell {
        ch: ' ',
        fg: Color::Reset,
        bg: Color::Reset,
    };
    let mut cells =
        vec![vec![blank; usize::from(editor.term_width)]; usize::from(editor.term_height)];
    let (mut row, mut col) = (0usize, 0usize);
    let (mut fg, mut bg) = (Color::Reset, Color::Reset);
    let mut chars = rendered.chars();

    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.next() != Some('[') {
                continue;
            }
            let mut body = String::new();
            let mut end = ' ';
            for next in chars.by_ref() {
                if ('@'..='~').contains(&next) {
                    end = next;
                    break;
                }
                body.push(next);
            }
            let params: Vec<u8> = body
                .split(';')
                .map(|part| part.parse().unwrap_or(0))
                .collect();
            match (end, params.as_slice()) {
                ('H', [y, x]) => {
                    row = usize::from(y.saturating_sub(1));
                    col = usize::from(x.saturating_sub(1));
                }
                ('m', [0]) => (fg, bg) = (Color::Reset, Color::Reset),
                ('m', &[38, 2, r, g, b]) => fg = Color::Rgb { r, g, b },
                ('m', &[48, 2, r, g, b]) => bg = Color::Rgb { r, g, b },
                ('m', [49]) => bg = Color::Reset,
                _ => {}
            }
            continue;
        }
        if let Some(cell) = cells.get_mut(row).and_then(|cells| cells.get_mut(col)) {
            *cell = Cell { ch, fg, bg };
        }
        col += unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
    }
    cells
}

fn plain_editor(text: &str) -> Editor {
    let mut settings = no_gutter_settings();
    settings.editor.cursor_line = false;
    settings.theme.transparent = false;
    sized(settings, 40, 8, text)
}

fn dimmed(editor: &Editor, color: Color) -> Color {
    fade_toward(color, editor.theme().ui.background, 0.40)
}

#[test]
fn dimmed_text_keeps_its_syntax_color() {
    let mut editor = plain_editor("fn\n");
    let syntax = Color::Rgb {
        r: 200,
        g: 10,
        b: 90,
    };
    let highlights = [HighlightSpan {
        start_col: 0,
        end_col: 2,
        fg: syntax,
        style: SyntaxStyle::new(syntax),
    }];
    feed(&mut editor, "s");

    let factory = RenderLineContextFactory::new(&editor, None, 4);
    let context = factory.context(0, 0, 0, &highlights, false, Some(&[]), &[]);

    assert_eq!(context.style_for_source_col(0).fg, dimmed(&editor, syntax));
}

#[test]
fn text_dims_as_soon_as_the_jump_starts_and_recovers_when_it_ends() {
    for wrap in [false, true] {
        let mut editor = plain_editor("alpha\n");
        editor.settings.editor.wrap = wrap;
        let normal = screen(&editor)[0][0];

        feed(&mut editor, "s");
        let jumping = screen(&editor)[0][0];
        assert_eq!(jumping.fg, dimmed(&editor, normal.fg), "wrap={wrap}");
        assert_eq!(jumping.bg, normal.bg, "wrap={wrap}");

        feed(&mut editor, "<Esc>");
        assert_eq!(screen(&editor)[0][0], normal, "wrap={wrap}");
    }
}

#[test]
fn label_covers_the_first_character_and_the_rest_uses_search_colors() {
    for wrap in [false, true] {
        let mut editor = plain_editor("..\nfoo bar\n");
        editor.settings.editor.wrap = wrap;

        feed(&mut editor, "sfoo");
        let label = label_at(&editor, 1, 0);
        let cells = screen(&editor);
        let theme = editor.theme();

        assert_eq!(cells[1][0].ch, label);
        assert_eq!(cells[1][0].bg, theme.ui.finder_match);
        for cell in &cells[1][1..3] {
            assert_eq!(cell.bg, theme.ui.search_match_bg, "wrap={wrap}");
            assert_eq!(cell.fg, theme.ui.search_match_fg, "wrap={wrap}");
        }
        assert_eq!(cells[1][4].bg, theme.ui.background);
        assert_eq!(cells[1][4].fg, dimmed(&editor, theme.ui.foreground));
    }
}

#[test]
fn match_at_the_cursor_is_highlighted_without_a_label() {
    let mut editor = plain_editor("foo foo\n");

    feed(&mut editor, "sfoo");
    let cells = screen(&editor);

    assert_eq!(targets(&editor)[0].label, None);
    assert_eq!(cells[0][0].ch, 'f');
    assert_eq!(cells[0][0].bg, editor.theme().ui.search_match_bg);
}

#[test]
fn labels_over_wide_characters_and_tabs_do_not_shift_the_row() {
    for wrap in [false, true] {
        for (line, needle) in [("中x", "中"), ("\tx", "")] {
            let mut editor = plain_editor(&format!("..\n{line}\n"));
            editor.settings.editor.wrap = wrap;
            let width = editor.tab_width_for_buffer(0);
            let x_col = if needle.is_empty() { width } else { 2 };
            assert_eq!(screen(&editor)[1][x_col].ch, 'x');

            if needle.is_empty() {
                feed(&mut editor, "s");
                editor.push_labeled_jump_query_char('\t');
            } else {
                feed(&mut editor, &format!("s{needle}"));
            }
            let label = label_at(&editor, 1, 0);
            let cells = screen(&editor);

            assert_eq!(cells[1][0].ch, label, "{line:?} wrap={wrap}");
            assert_eq!(cells[1][1].ch, ' ', "{line:?} wrap={wrap}");
            assert_eq!(cells[1][x_col].ch, 'x', "{line:?} wrap={wrap}");
        }
    }
}

#[test]
fn line_numbers_and_other_windows_are_not_dimmed() {
    let mut editor = sized(Settings::default(), 60, 8, "alpha\n");
    feed(&mut editor, ":vsplit<CR>");
    let before = screen(&editor);

    feed(&mut editor, "s");
    let after = screen(&editor);

    let gutter = editor.gutter_width(0);
    let active = usize::from(editor.panes()[editor.active_pane_idx()].rect.x);
    let other = usize::from(editor.panes()[1 - editor.active_pane_idx()].rect.x);
    assert_eq!(
        after[0][active..active + gutter],
        before[0][active..active + gutter]
    );
    assert_eq!(
        after[0][other..other + gutter + 5],
        before[0][other..other + gutter + 5]
    );
    assert_ne!(after[0][active + gutter].fg, before[0][active + gutter].fg);
}

#[test]
fn search_highlights_are_hidden_while_jumping() {
    let mut editor = plain_editor("ab cd\n");
    feed(&mut editor, "/cd<CR>");
    let highlighted = screen(&editor)[0][3];
    assert_ne!(highlighted.bg, editor.theme().ui.background);

    feed(&mut editor, "s");
    assert_eq!(screen(&editor)[0][3].bg, editor.theme().ui.background);

    feed(&mut editor, "<Esc>");
    assert_eq!(screen(&editor)[0][3], highlighted);
}

#[test]
fn starting_changing_and_ending_the_jump_repaint_everything() {
    let mut editor = editor_with("alpha\n");

    for keys in ["s", "a", "<BS>", "<Esc>"] {
        editor.render_damage.clear_after_full_render();
        feed(&mut editor, keys);
        assert_eq!(Terminal::partial_render_kind(&editor), None, "{keys}");
    }

    execute_command(&mut editor, Command::Jump);
    editor.render_damage.clear_after_full_render();
    editor.render_damage.mark_editor_row(0);
    assert_ne!(
        Terminal::partial_render_kind(&editor),
        Some(PartialRenderKind::EditorRows(vec![0]))
    );
}
