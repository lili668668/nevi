//! The popups listing what can follow `g` and the leader key: which keys they
//! list, how they are laid out, and that nothing of them stays on screen.

use std::collections::BTreeSet;

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::{Config as AlacrittyConfig, Term as AlacrittyTerm};
use alacritty_terminal::vte::ansi::Processor as VteProcessor;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{ReplayDimensions, SharedOutput, Terminal, handle_key};
use crate::config::{Settings, UiStyle};
use crate::editor::{Editor, Mode};
use crate::input::key_notation::parse_key_sequence;
use crate::input::{InputState, KeyAction};

const TEXT: &str =
    "fn alpha() {}\n    let one = Value + 1;\n    let Two = other + 2;  \nfn omega() {}\n";

fn feed(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).unwrap() {
        handle_key(editor, key);
    }
}

fn editor_sized(width: u16, height: u16) -> Editor {
    let mut editor = Editor::new(Settings::default());
    editor.set_size(width, height);
    editor.replace_buffer_content(TEXT);
    editor.set_buffer_path(std::env::temp_dir().join("nevi_key_popup").join("main.rs"));
    editor
}

fn g_keys(editor: &Editor) -> BTreeSet<String> {
    editor
        .g_popup_items()
        .iter()
        .map(|hint| hint.key.clone())
        .collect()
}

/// What a terminal shows after the frames drawn so far.
struct Screen {
    terminal: Terminal,
    output: SharedOutput,
    replay: AlacrittyTerm<VoidListener>,
    processor: VteProcessor,
    replayed: usize,
    size: ReplayDimensions,
}

impl Screen {
    fn new(editor: &Editor) -> Self {
        crossterm::style::force_color_output(true);
        let size = ReplayDimensions {
            rows: usize::from(editor.term_height),
            cols: usize::from(editor.term_width),
        };
        let output = SharedOutput::default();
        Self {
            terminal: Terminal::new_for_test(Box::new(output.clone())),
            output,
            replay: AlacrittyTerm::new(AlacrittyConfig::default(), &size, VoidListener),
            processor: VteProcessor::new(),
            replayed: 0,
            size,
        }
    }

    fn frame(&mut self, editor: &mut Editor) {
        editor.sync_active_pane_view();
        self.terminal.render(editor).expect("render should succeed");
        editor.render_damage.clear_after_full_render();
        let state = self.output.0.borrow();
        self.processor
            .advance(&mut self.replay, &state.bytes[self.replayed..]);
        self.replayed = state.bytes.len();
    }

    fn cells(&self) -> Vec<String> {
        (0..self.size.rows)
            .map(|row| {
                (0..self.size.cols)
                    .map(|col| {
                        let cell = &self.replay.grid()[Line(row as i32)][Column(col)];
                        format!("{}{:?}{:?};", cell.c, cell.fg, cell.bg)
                    })
                    .collect()
            })
            .collect()
    }

    fn rows(&self) -> Vec<String> {
        (0..self.size.rows)
            .map(|row| {
                (0..self.size.cols)
                    .map(|col| self.replay.grid()[Line(row as i32)][Column(col)].c)
                    .collect::<String>()
                    .trim_end()
                    .to_string()
            })
            .collect()
    }

    fn text(&self) -> String {
        self.rows().join("\n")
    }
}

fn screen_of(editor: &mut Editor) -> Screen {
    let mut screen = Screen::new(editor);
    editor.render_damage.mark_full();
    screen.frame(editor);
    screen
}

fn popup_rows(screen: &Screen) -> Vec<String> {
    let rows = screen.rows();
    let top = rows.iter().position(|row| row.starts_with('╭'));
    let bottom = rows.iter().position(|row| row.starts_with('╰'));
    match (top, bottom) {
        (Some(top), Some(bottom)) => rows[top..=bottom].to_vec(),
        _ => Vec::new(),
    }
}

/// The keys a popup's rows show, read as the first word of each column.
fn listed_keys(screen: &Screen, expected: &BTreeSet<String>) -> BTreeSet<String> {
    let rows = popup_rows(screen);
    expected
        .iter()
        .filter(|key| {
            rows.iter()
                .any(|row| row.contains(&format!("  {key} ")) || row.contains(&format!("│ {key} ")))
        })
        .cloned()
        .collect()
}

#[test]
fn g_popup_shows_at_once_with_the_keys_of_the_mode() {
    let mut editor = editor_sized(160, 45);
    feed(&mut editor, "g");
    let normal = g_keys(&editor);
    let screen = screen_of(&mut editor);

    assert!(screen.text().contains("Esc:cancel"), "{}", screen.text());
    assert!(screen.text().contains("Go to definition"));
    assert!(normal.contains("d") && !normal.contains("y"), "{normal:?}");

    for enter in ["v", "V", "<C-v>"] {
        let mut editor = editor_sized(160, 45);
        feed(&mut editor, enter);
        feed(&mut editor, "g");
        let visual = g_keys(&editor);
        let screen = screen_of(&mut editor);

        assert!(screen.text().contains("AI"), "{enter}: {}", screen.text());
        assert!(visual.contains("y") && !visual.contains("d"), "{visual:?}");
    }
}

#[test]
fn g_popup_appears_on_the_frame_after_g() {
    for keys in ["", "v", "j", "jj$"] {
        let mut editor = editor_sized(80, 24);
        let mut screen = screen_of(&mut editor);
        feed(&mut editor, keys);
        screen.frame(&mut editor);

        feed(&mut editor, "g");
        screen.frame(&mut editor);

        assert!(screen.text().contains("Esc:cancel"), "{keys}");
    }
}

#[test]
fn g_popup_also_follows_a_count_or_a_register() {
    for keys in ["3g", "\"ag", "v3g", "v\"ag"] {
        let mut editor = editor_sized(80, 24);

        feed(&mut editor, keys);

        assert!(!editor.g_popup_items().is_empty(), "{keys}");
    }
}

#[test]
fn g_popup_stays_away_after_an_operator_and_other_prefixes() {
    for keys in [
        "dg", "cg", "yg", "gug", "gcg", "<C-w>", "<C-w>g", "z", "[", "]", "Z", "ghg", "gHg", "vzg",
        "v<C-w>g", "rg", "fg", "ig", "<C-v>Ig",
    ] {
        let mut editor = editor_sized(80, 24);

        feed(&mut editor, keys);

        assert!(editor.g_popup_items().is_empty(), "{keys}");
    }
}

#[test]
fn g_popup_stays_away_while_something_else_has_the_screen() {
    let owners: [(&str, fn(&mut Editor)); 5] = [
        ("floating terminal", |editor| {
            editor.floating_terminal.show_without_shell_for_test()
        }),
        ("theme picker", |editor| editor.open_theme_picker()),
        ("references picker", |editor| {
            editor.show_references_picker(Vec::new())
        }),
        ("code actions picker", |editor| {
            editor.show_code_actions_picker(Vec::new())
        }),
        ("finder", |editor| editor.mode = Mode::Finder),
    ];
    for (owner, take_over) in owners {
        let mut editor = editor_sized(80, 24);
        let mut screen = screen_of(&mut editor);
        feed(&mut editor, "g");
        screen.frame(&mut editor);
        assert!(!editor.g_popup_items().is_empty(), "{owner}");

        take_over(&mut editor);
        editor.render_damage.mark_full();
        screen.frame(&mut editor);

        assert!(editor.g_popup_items().is_empty(), "{owner}");
        assert!(!screen.text().contains("Go to definition"), "{owner}");
    }
}

#[test]
fn g_popup_has_its_own_option() {
    let mut settings = Settings::default();
    settings.keymap.show_leader_popup = false;
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    feed(&mut editor, "g");
    assert!(!editor.g_popup_items().is_empty());

    let mut settings = Settings::default();
    settings.keymap.show_g_popup = false;
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    feed(&mut editor, "g");
    assert!(editor.g_popup_items().is_empty());
    feed(&mut editor, "<Esc> ");
    assert!(!editor.leader_popup_items().is_empty());
}

#[test]
fn escape_cancels_only_the_g_and_keeps_the_selection() {
    let mut editor = editor_sized(80, 24);
    feed(&mut editor, "vjg<Esc>");

    assert_eq!(editor.mode, Mode::Visual);
    assert_eq!(editor.visual.anchor_line, 0);
    assert_eq!(editor.cursor.line, 1);
    assert!(editor.g_popup_items().is_empty());
}

/// Every key that can be typed after `g`, apart from the ones that cancel it
/// and `CTRL-\`, which opens the floating terminal from anywhere.
fn candidate_keys() -> Vec<(String, KeyEvent)> {
    let mut keys = Vec::new();
    for ch in ' '..='~' {
        let name = match ch {
            ' ' => "<Space>".to_string(),
            _ => ch.to_string(),
        };
        if ch.is_ascii_uppercase() {
            keys.push((name, KeyEvent::new(KeyCode::Char(ch), KeyModifiers::SHIFT)));
        } else {
            keys.push((
                name.clone(),
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
            ));
            if !ch.is_ascii_alphanumeric() && ch != ' ' {
                keys.push((name, KeyEvent::new(KeyCode::Char(ch), KeyModifiers::SHIFT)));
            }
        }
    }
    for ch in ('a'..='z').chain([']', '^', '_']) {
        if ch != 'c' {
            keys.push((
                format!("<C-{ch}>"),
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::CONTROL),
            ));
        }
    }
    for (name, code) in [
        ("<BS>", KeyCode::Backspace),
        ("<CR>", KeyCode::Enter),
        ("<Tab>", KeyCode::Tab),
        ("<Del>", KeyCode::Delete),
        ("<Insert>", KeyCode::Insert),
        ("<Up>", KeyCode::Up),
        ("<Down>", KeyCode::Down),
        ("<Left>", KeyCode::Left),
        ("<Right>", KeyCode::Right),
        ("<Home>", KeyCode::Home),
        ("<End>", KeyCode::End),
        ("<PageUp>", KeyCode::PageUp),
        ("<PageDown>", KeyCode::PageDown),
    ] {
        keys.push((name.to_string(), KeyEvent::new(code, KeyModifiers::NONE)));
    }
    keys
}

#[test]
fn g_popup_lists_exactly_the_keys_normal_mode_takes() {
    let accepted: BTreeSet<String> = candidate_keys()
        .into_iter()
        .filter(|(_, key)| {
            let mut input = InputState::new();
            input.process_normal_key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE));
            match input.process_normal_key(*key) {
                KeyAction::Unknown => false,
                KeyAction::Pending => input.pending_operator.is_some(),
                _ => true,
            }
        })
        .map(|(name, _)| name)
        .collect();
    let mut editor = editor_sized(80, 24);
    feed(&mut editor, "g");

    assert_eq!(g_keys(&editor), accepted);
}

/// A selection every Visual mode `g` command has something to do with: a
/// previous selection, a search pattern and a yanked line are all there.
fn visual_editor_for_grammar() -> Editor {
    let mut editor = editor_sized(80, 24);
    feed(&mut editor, "yyGvl<Esc>/let<CR>2G9|vj");
    assert_eq!(editor.mode, Mode::Visual);
    editor
}

fn effect(editor: &mut Editor) -> impl PartialEq + std::fmt::Debug + use<> {
    (
        editor.mode,
        editor.is_select_mode(),
        (editor.cursor.line, editor.cursor.col),
        (editor.visual.anchor_line, editor.visual.anchor_col),
        editor.buffer().content(),
        editor
            .registers
            .get_clipboard()
            .map(|content| content.as_str().to_string()),
    )
}

#[test]
fn g_popup_lists_exactly_the_keys_visual_mode_takes() {
    let mut untouched = None;
    let accepted: BTreeSet<String> = candidate_keys()
        .into_iter()
        .filter(|(_, key)| {
            let mut editor = untouched.take().unwrap_or_else(visual_editor_for_grammar);
            feed(&mut editor, "g");
            let before = effect(&mut editor);
            handle_key(&mut editor, *key);
            let changed = effect(&mut editor) != before;
            if !changed {
                untouched = Some(editor);
            }
            changed
        })
        .map(|(name, _)| name)
        .collect();
    let mut editor = visual_editor_for_grammar();
    feed(&mut editor, "g");

    assert_eq!(g_keys(&editor), accepted);
}

#[test]
fn g_popup_has_one_row_for_each_next_key() {
    for keys in ["g", "vg"] {
        let mut editor = editor_sized(80, 24);
        feed(&mut editor, keys);
        let hints = editor.g_popup_items();

        assert_eq!(g_keys(&editor).len(), hints.len(), "{keys}");
        assert!(hints.iter().all(|hint| !hint.description.is_empty()));
    }

    let mut editor = editor_sized(80, 24);
    feed(&mut editor, "g");
    let lowercase = editor
        .g_popup_items()
        .iter()
        .find(|hint| hint.key == "u")
        .unwrap();
    assert_eq!(lowercase.description, "Convert to lowercase with motion");
}

#[test]
fn g_popup_lists_every_key_in_columns_at_common_sizes() {
    for (width, height) in [(80, 24), (160, 45)] {
        for keys in ["g", "vg"] {
            let mut editor = editor_sized(width, height);
            feed(&mut editor, keys);
            let expected = g_keys(&editor);
            let screen = screen_of(&mut editor);
            let rows = popup_rows(&screen);

            assert_eq!(
                listed_keys(&screen, &expected),
                expected,
                "{}",
                screen.text()
            );
            assert!(rows.len() < expected.len(), "{}", screen.text());
            let hidden =
                (1..expected.len()).any(|count| screen.text().contains(&format!("+{count} more")));
            assert!(!hidden, "{}", screen.text());
        }
    }
}

#[test]
fn g_popup_counts_what_does_not_fit() {
    let mut editor = editor_sized(40, 10);
    feed(&mut editor, "g");
    let total = editor.g_popup_items().len();
    let expected = g_keys(&editor);
    let screen = screen_of(&mut editor);

    let shown = listed_keys(&screen, &expected).len();
    assert!(
        screen.text().contains(&format!("+{} more", total - shown)),
        "{total} {shown}\n{}",
        screen.text()
    );
}

#[test]
fn key_popups_stay_above_the_status_line_in_any_window() {
    for keys in ["g", "vg", " "] {
        for minimal in [false, true] {
            let mut editor = editor_sized(80, 24);
            if minimal {
                editor.settings.ui.style = Some(UiStyle::Minimal);
            }
            feed(&mut editor, keys);

            for width in [1, 5, 11, 12, 13, 20, 33, 80] {
                for height in [1, 2, 3, 4, 5, 6, 8, 12] {
                    editor.set_size(width, height);
                    let screen = screen_of(&mut editor);

                    let status_row = usize::from(editor.term_height.saturating_sub(2));
                    for (row, line) in screen.rows().iter().enumerate() {
                        if line.contains("Esc:cancel") || line.starts_with(['╭', '│', '╰']) {
                            assert!(
                                row < status_row,
                                "{keys:?} {minimal} {width}x{height}\n{}",
                                screen.text()
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn leader_popup_lists_every_entry() {
    for (width, height) in [(80, 24), (160, 45)] {
        for minimal in [false, true] {
            let mut editor = editor_sized(width, height);
            if minimal {
                editor.settings.ui.style = Some(UiStyle::Minimal);
            }
            feed(&mut editor, " ");
            let items = editor.leader_popup_items();
            assert!(items.len() > 8);
            let screen = screen_of(&mut editor);
            let text = screen.text();

            for item in &items {
                let key = if item.has_children {
                    format!("{} +", item.key)
                } else {
                    item.key.clone()
                };
                assert!(
                    screen
                        .rows()
                        .iter()
                        .any(|row| row.contains(&format!("  {key} "))
                            || row.contains(&format!("│ {key} "))),
                    "{key} missing\n{text}"
                );
            }
            assert!(text.contains("more..."), "{text}");
            assert!(text.contains("<leader>") && text.contains("Esc:cancel"));
            assert_eq!(text.contains("[LEADER"), minimal, "{text}");
        }
    }
}

#[test]
fn leader_popup_keeps_wide_descriptions_inside_its_border() {
    let mut settings = Settings::default();
    for mapping in &mut settings.keymap.leader_mappings {
        mapping.desc = Some("開啟檔案搜尋器並顯示預覽畫面以及更多說明文字".to_string());
    }
    let mut editor = Editor::new(settings);
    editor.set_size(80, 24);
    feed(&mut editor, " ");
    let screen = screen_of(&mut editor);

    for row in popup_rows(&screen).iter().skip(1) {
        assert!(row.ends_with(['│', '╯']), "{}", screen.text());
    }
}

const LAYOUTS: [&str; 7] = [
    "plain",
    "wrapped",
    "long file",
    "bufferline and explorer",
    "splits",
    "dashboard",
    "small",
];

fn layout(name: &str) -> Editor {
    let (width, height) = match name {
        "bufferline and explorer" | "splits" => (100, 30),
        "small" => (30, 8),
        _ => (80, 24),
    };
    if name == "dashboard" {
        let mut editor = Editor::new(Settings::default());
        editor.set_size(width, height);
        return editor;
    }
    let mut editor = editor_sized(width, height);
    match name {
        "plain" | "small" => editor.settings.editor.wrap = false,
        "long file" => {
            let lines: String = (1..100)
                .map(|line| format!("let line_{line} = 1;\n"))
                .collect();
            editor.replace_buffer_content(&lines);
            editor.settings.editor.wrap = false;
            feed(&mut editor, "20j");
        }
        "bufferline and explorer" => {
            editor.settings.editor.bufferline = true;
            editor.explorer.visible = true;
            editor.set_size(width, height);
        }
        "splits" => {
            editor.vsplit(None).unwrap();
            editor.hsplit(None).unwrap();
        }
        _ => {}
    }
    editor
}

fn assert_nothing_left_after(name: &str, enter: &str, follower: &str) {
    let mut editor = layout(name);
    feed(&mut editor, "jl");
    feed(&mut editor, enter);
    let mut screen = screen_of(&mut editor);
    feed(&mut editor, "g");
    screen.frame(&mut editor);

    feed(&mut editor, follower);
    screen.frame(&mut editor);
    let after = screen.cells();
    let text = screen.text();
    let fresh = screen_of(&mut editor);

    assert!(
        after == fresh.cells(),
        "{name}: {enter}g{follower}\n{text}\n--- fresh ---\n{}",
        fresh.text()
    );
}

#[test]
fn g_popup_leaves_nothing_behind_whatever_key_follows() {
    let followers = [
        "j", "k", "g", "e", "E", "0", "$", "_", "c", "u", "U", "<Esc>", "<C-[>", "<C-c>", "v", "h",
        "n", "I", "i", "z", "<C-g>", "p", "J", "q", "y", "o", "M", "&", ";",
    ];
    for enter in ["", "v"] {
        for follower in followers {
            assert_nothing_left_after("long file", enter, follower);
        }
    }
}

#[test]
fn g_popup_leaves_nothing_behind_in_any_layout() {
    for name in LAYOUTS {
        for (enter, follower) in [
            ("", "j"),
            ("", "g"),
            ("", "c"),
            ("", "<Esc>"),
            ("v", "j"),
            ("V", "e"),
            ("<C-v>", "<Esc>"),
            ("d", "g"),
        ] {
            assert_nothing_left_after(name, enter, follower);
        }
    }
}

#[test]
fn leader_popup_leaves_nothing_behind_as_it_narrows() {
    for follower in ["f", "h", "<Esc>", "j"] {
        for name in LAYOUTS {
            let mut editor = layout(name);
            let mut screen = screen_of(&mut editor);
            feed(&mut editor, " ");
            screen.frame(&mut editor);

            feed(&mut editor, follower);
            screen.frame(&mut editor);
            let after = screen.cells();
            let text = screen.text();
            let fresh = screen_of(&mut editor);

            assert!(
                after == fresh.cells(),
                "{name}: <leader>{follower}\n{text}\n--- fresh ---\n{}",
                fresh.text()
            );
        }
    }
}

#[test]
fn closed_popup_is_cleared_when_only_part_of_the_screen_is_damaged() {
    let damages: [(&str, fn(&mut Editor)); 3] = [
        ("status line", |editor| {
            editor.render_damage.mark_statusline()
        }),
        ("one text row", |editor| {
            editor.render_damage.mark_editor_row(1)
        }),
        ("text row and status line", |editor| {
            editor.render_damage.mark_editor_row(1);
            editor.render_damage.mark_statusline();
        }),
    ];
    for (damaged, damage) in damages {
        let mut editor = layout("long file");
        let mut screen = screen_of(&mut editor);
        feed(&mut editor, "g");
        damage(&mut editor);
        screen.frame(&mut editor);
        assert!(screen.text().contains("Esc:cancel"), "{damaged}");

        editor.input_state.reset();
        editor.render_damage.clear_after_full_render();
        damage(&mut editor);
        screen.frame(&mut editor);
        let after = screen.cells();
        let text = screen.text();
        let fresh = screen_of(&mut editor);

        assert!(after == fresh.cells(), "{damaged}\n{text}");
    }
}
