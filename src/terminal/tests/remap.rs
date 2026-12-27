//! User mappings whose `to` contains their own `from`, or another mapped key.

use super::handle_key;
use crate::config::{KeymapEntry, LeaderMapping, Settings};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crate::terminal::execute_timed_out_leader_action;

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn entry(from: &str, to: &str) -> KeymapEntry {
    KeymapEntry {
        from: from.to_string(),
        to: to.to_string(),
    }
}

fn leader(key: &str, action: &str) -> LeaderMapping {
    LeaderMapping {
        key: key.to_string(),
        action: action.to_string(),
        desc: None,
    }
}

fn editor_with(settings: Settings, text: &str) -> Editor {
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    editor.replace_buffer_content(text);
    editor
}

#[test]
fn normal_mapping_that_starts_with_its_own_key_runs_the_builtin() {
    // `n` -> `nzz` is one of the most common vimrc lines. It used to call
    // itself until the stack overflowed.
    let mut settings = Settings::default();
    settings.keymap.normal.push(entry("n", "nzz"));
    let mut editor = editor_with(settings, "foo\nbar\nfoo\nbar\nfoo\n");

    feed(&mut editor, "/foo<CR>");
    assert_eq!(editor.cursor.line, 2);
    feed(&mut editor, "n");

    assert_eq!(editor.cursor.line, 4);
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn normal_mapping_with_its_own_key_later_in_the_sequence_runs_the_builtin() {
    let mut settings = Settings::default();
    settings.keymap.normal.push(entry("x", "\"_x"));
    let mut editor = editor_with(settings, "abc\n");

    feed(&mut editor, "x");

    assert_eq!(editor.buffer().content(), "bc\n");
}

#[test]
fn visual_mapping_that_starts_with_its_own_key_runs_the_builtin() {
    let mut settings = Settings::default();
    settings.keymap.visual.push(entry(">", ">gv"));
    let mut editor = editor_with(settings, "one\ntwo\n");

    feed(&mut editor, "V>");

    assert_eq!(editor.buffer().content(), "    one\ntwo\n");
    assert_eq!(editor.mode, Mode::VisualLine);
}

#[test]
fn mapped_keys_are_not_mapped_again() {
    // `a` runs the built-in `b` (back a word), not the mapping on `b`.
    let mut settings = Settings::default();
    settings.keymap.normal.push(entry("a", "b"));
    settings.keymap.normal.push(entry("b", "x"));
    let mut editor = editor_with(settings, "one two\n");

    feed(&mut editor, "$a");

    assert_eq!(editor.buffer().content(), "one two\n");
    assert_eq!(editor.cursor.col, 4);
}

#[test]
fn a_mapping_can_still_reach_a_leader_mapping() {
    let mut settings = Settings::default();
    settings.keymap.normal.push(entry("Q", "<Space>z"));
    settings.keymap.leader_mappings.push(leader("z", "x"));
    let mut editor = editor_with(settings, "abc\n");

    feed(&mut editor, "Q");

    assert_eq!(editor.buffer().content(), "bc\n");
}

#[test]
fn leader_mapping_that_runs_itself_stops_without_running_its_other_keys() {
    let mut settings = Settings::default();
    settings
        .keymap
        .leader_mappings
        .push(leader("z", "<Space>zx"));
    let mut editor = editor_with(settings, "abcdefghijklmnop\n");

    feed(&mut editor, "<Space>z");

    assert!(!editor.should_quit);
    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(editor.buffer().content(), "abcdefghijklmnop\n");
    assert!(editor.leader_sequence.is_none());
    assert!(!editor.input_state.has_pending_sequence());
    assert!(
        editor
            .status_message
            .as_deref()
            .is_some_and(|msg| msg.contains("Recursive mapping stopped")),
        "status was {:?}",
        editor.status_message
    );

    // The guard resets, so mappings work again afterwards.
    feed(&mut editor, "x");
    assert_eq!(editor.buffer().content(), "bcdefghijklmnop\n");
}

#[test]
fn shift_arrow_mappings_win_over_the_page_scroll_default() {
    let mut settings = Settings::default();
    settings.keymap.normal.push(entry("<S-Down>", "x"));
    settings.keymap.visual.push(entry("<S-Down>", "l"));
    let mut editor = editor_with(settings, "abcdef\nghi\n");

    feed(&mut editor, "<S-Down>");

    assert_eq!(editor.buffer().content(), "bcdef\nghi\n");
    assert_eq!(editor.cursor.line, 0);

    feed(&mut editor, "v<S-Down>");

    assert_eq!((editor.cursor.line, editor.cursor.col), (0, 1));
    assert_eq!(editor.mode, Mode::Visual);
}

#[test]
fn keys_after_a_macro_in_a_mapping_run_after_the_macro() {
    let mut settings = Settings::default();
    settings.keymap.normal.push(entry("Q", "@a~"));
    let mut editor = editor_with(settings, "abc\n");
    editor
        .macros
        .set_macro('a', parse_key_sequence("x").unwrap());
    editor
        .macros
        .set_macro('b', parse_key_sequence("Qx").unwrap());

    feed(&mut editor, "Q");
    assert_eq!(editor.buffer().content(), "Bc\n");

    editor.replace_buffer_content("abc\n");
    feed(&mut editor, "0@b");
    assert_eq!(editor.buffer().content(), "B\n");
}

#[test]
fn a_failing_command_drops_the_rest_of_a_mapping() {
    let mut settings = Settings::default();
    settings.keymap.normal.push(entry("Q", "fzx"));
    settings.keymap.normal.push(entry("R", "@ax"));
    let mut editor = editor_with(settings, "abc\n");
    editor
        .macros
        .set_macro('a', parse_key_sequence("fz").unwrap());
    editor
        .macros
        .set_macro('b', parse_key_sequence("Qx").unwrap());

    feed(&mut editor, "Q");
    feed(&mut editor, "R");
    feed(&mut editor, "@b");

    assert_eq!(editor.buffer().content(), "abc\n");
}

fn normal_mapping(from: &str, to: &str, text: &str) -> Editor {
    let mut settings = Settings::default();
    settings.keymap.normal.push(entry(from, to));
    editor_with(settings, text)
}

fn register_text(editor: &Editor, register: char) -> String {
    editor
        .registers
        .get(Some(register))
        .map(|content| content.as_str().to_string())
        .unwrap_or_default()
}

#[test]
fn mapped_keys_type_in_whatever_mode_they_bring_about() {
    let text = "one two alpha\nthree four\n";
    let normal = [
        ("iX<Esc>", "Xone two alpha\nthree four\n"),
        ("ihello", "helloone two alpha\nthree four\n"),
        ("cwnew<Esc>w", "new two alpha\nthree four\n"),
        ("RYY<Esc>", "YYe two alpha\nthree four\n"),
        ("oabc<CR>def<Esc>", "one two alpha\nabc\ndef\nthree four\n"),
        ("ved", " two alpha\nthree four\n"),
        ("vey$p", "one two alphaone\nthree four\n"),
    ];
    for (to, expected) in normal {
        let mut editor = normal_mapping("H", to, text);

        feed(&mut editor, "H");

        assert_eq!(editor.buffer().content(), expected, "H -> {to}");
    }

    let visual = [
        ("cQQ<Esc>", "QQ two alpha\nthree four\n"),
        ("y$p", "one two alphaone\nthree four\n"),
        ("<Esc>x", "on two alpha\nthree four\n"),
    ];
    for (to, expected) in visual {
        let mut settings = Settings::default();
        settings.keymap.visual.push(entry("s", to));
        let mut editor = editor_with(settings, text);

        feed(&mut editor, "ves");

        assert_eq!(editor.buffer().content(), expected, "s -> {to}");
        assert_eq!(editor.mode, Mode::Normal, "s -> {to}");
    }
}

#[test]
fn a_leader_mapping_types_text() {
    let mut settings = Settings::default();
    settings
        .keymap
        .leader_mappings
        .push(leader("zq", "Oleader<Esc>"));
    let mut editor = editor_with(settings, "one\n");

    feed(&mut editor, "<Space>zq");

    assert_eq!(editor.buffer().content(), "leader\none\n");
    assert_eq!(editor.mode, Mode::Normal);
}

#[test]
fn a_timed_out_leader_mapping_types_text_and_is_one_undo_step() {
    let mut settings = Settings::default();
    settings
        .keymap
        .leader_mappings
        .push(leader("a", "xiX<Esc>"));
    settings.keymap.leader_mappings.push(leader("ab", "x"));
    let mut editor = editor_with(settings, "one\n");

    feed(&mut editor, "<Space>a");
    let action = editor.leader_pending_action.take().unwrap();
    editor.leader_sequence = None;
    execute_timed_out_leader_action(&mut editor, &action);

    assert_eq!(editor.buffer().content(), "Xne\n");
    feed(&mut editor, "u");
    assert_eq!(editor.buffer().content(), "one\n");
}

#[test]
fn a_leader_mapping_that_runs_itself_stops_in_any_mode_as_one_undo_step() {
    let mut settings = Settings::default();
    settings
        .keymap
        .leader_mappings
        .push(leader("z", "iq<Esc><Space>z"));
    let mut editor = editor_with(settings, "abc\n");

    feed(&mut editor, "<Space>z");

    assert_eq!(editor.buffer().content().matches('q').count(), 8);
    assert_eq!(editor.mode, Mode::Normal);
    assert!(
        editor
            .status_message
            .as_deref()
            .is_some_and(|msg| msg.contains("Recursive mapping stopped")),
        "status was {:?}",
        editor.status_message
    );
    feed(&mut editor, "u");
    assert_eq!(editor.buffer().content(), "abc\n");
}

#[test]
fn only_the_typed_keys_of_a_mapping_are_recorded() {
    let mut settings = Settings::default();
    settings.keymap.normal.push(entry("H", "iX<Esc>"));
    settings
        .keymap
        .leader_mappings
        .push(leader("z", "i<C-r>=1+2<CR><Esc>"));
    let mut editor = editor_with(settings, "abc\n");

    feed(&mut editor, "qaH<Space>zq");

    assert_eq!(register_text(&editor, 'a'), "H z");
}

#[test]
fn a_leader_q_ends_a_recording_without_its_own_keys() {
    let mut settings = Settings::default();
    settings.keymap.leader_mappings.push(leader("zz", "q"));
    let mut editor = editor_with(settings, "abc\n");

    feed(&mut editor, "qax<Space>zz");

    assert!(!editor.macros.is_recording());
    assert_eq!(register_text(&editor, 'a'), "x");
}

#[test]
fn insert_mappings_do_not_apply_to_mapped_keys_even_when_dot_types_them_again() {
    let mut settings = Settings::default();
    settings.keymap.insert.push(entry("a", "b"));
    settings.keymap.normal.push(entry("H", "ia<Esc>"));
    let mut editor = editor_with(settings, "\n");

    feed(&mut editor, "H.");
    assert_eq!(editor.buffer().content(), "aa\n");

    editor.replace_buffer_content("\n");
    feed(&mut editor, "ia<Esc>.");
    assert_eq!(editor.buffer().content(), "bb\n");
}

#[test]
fn mapped_keys_get_auto_pairs_as_the_keys_of_a_macro_do() {
    let mut editor = normal_mapping("H", "ifoo(bar)<Esc>", "\n");
    editor
        .macros
        .set_macro('a', parse_key_sequence("ifoo(bar)<Esc>").unwrap());

    feed(&mut editor, "H");
    let mapped = editor.buffer().content();
    editor.replace_buffer_content("\n");
    feed(&mut editor, "0@a");

    assert_eq!(mapped, editor.buffer().content());
    assert_eq!(mapped, "foo(bar)\n");
}

#[test]
fn ctrl_c_stops_the_macro_a_mapping_plays_and_drops_the_rest() {
    let mut editor = normal_mapping("H", "@qix<Esc>", "one\ntwo\n");
    editor
        .macros
        .set_macro('q', parse_key_sequence("jk@q").unwrap());
    editor.replay.limit_replayed_keys(50);

    feed(&mut editor, "H");

    assert_eq!(editor.buffer().content(), "one\ntwo\n");
    assert_eq!(editor.mode, Mode::Normal);
    assert_eq!(editor.status_message.as_deref(), Some("Interrupted"));
}

#[test]
fn the_whole_screen_is_redrawn_after_a_mapping_or_a_macro() {
    let mut editor = normal_mapping("H", "xjj", "one\ntwo\nthree\n");
    editor
        .macros
        .set_macro('a', parse_key_sequence("xkk").unwrap());

    for keys in ["H", "@a"] {
        editor.render_damage.clear_after_full_render();
        feed(&mut editor, keys);
        assert!(editor.render_damage.requires_full_render(), "{keys}");
    }
}

#[test]
fn leader_mappings_that_recurse_through_a_macro_stop_without_overflowing() {
    let mut settings = Settings::default();
    settings.keymap.leader_mappings.push(leader("z", "@ax"));
    let mut editor = editor_with(settings, "abc\n");
    editor
        .macros
        .set_macro('a', parse_key_sequence("<Space>z").unwrap());

    feed(&mut editor, "<Space>z");

    assert_eq!(editor.buffer().content(), "abc\n");
    assert_eq!(editor.mode, Mode::Normal);
}
