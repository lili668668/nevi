use super::*;
use crate::editor::RegisterContent;
use serde_json::{Value, json};

fn snapshot(editor: &Editor) -> Value {
    json!({
        "text": editor.buffer().content(),
        "mode": match editor.mode { Mode::Normal => "n", Mode::Insert => "i", Mode::Replace => "R", Mode::Visual => "v", _ => "other" },
        "cursor": [editor.cursor.line, editor.cursor.col],
        "anchor": if editor.mode.is_visual() { json!([editor.visual.anchor_line, editor.visual.anchor_col]) } else { Value::Null },
    })
}

fn register(editor: &Editor) -> Value {
    match editor.registers.get(None) {
        Some(RegisterContent::Chars(text)) => json!([text, "v"]),
        Some(RegisterContent::Lines(text)) => json!([text, "V"]),
        Some(RegisterContent::Block { text, width }) => json!([text, format!("\u{16}{width}")]),
        _ => json!(["", "v"]),
    }
}

#[test]
#[ignore = "Requires Neovim; run with NEVI_VIM_ORACLE=1"]
fn vim_oracle_smoke_mouse_selection_matches_neovim() {
    if std::env::var("NEVI_VIM_ORACLE").as_deref() != Ok("1") {
        return;
    }
    let mut cases = Vec::new();
    for entry in ["", "i", "R", "i<C-o>"] {
        for op in ["y", "d", "c", "<Esc>"] {
            let mut actions = Vec::new();
            if !entry.is_empty() {
                actions.push(json!(["key", entry]));
            }
            actions.extend([
                json!(["mouse", "press", 1, 0]),
                json!(["mouse", "drag", 8, 0]),
                json!(["mouse", "release", 4, 0]),
                json!(["key", op]),
            ]);
            cases.push(json!({"name": format!("entry={entry}, operator={op}"), "text": "alpha beta gamma\nsecond line\n", "actions": actions}));
        }
    }
    for (name, text, actions) in [
        (
            "stationary",
            "alpha\n",
            json!([
                ["mouse", "press", 1, 0],
                ["mouse", "drag", 1, 0],
                ["mouse", "release", 1, 0]
            ]),
        ),
        (
            "release without drag",
            "alpha\n",
            json!([
                ["mouse", "press", 1, 0],
                ["mouse", "release", 4, 0],
                ["key", "y"]
            ]),
        ),
        (
            "reverse multiline",
            "alpha\nsecond line\n",
            json!([
                ["mouse", "press", 3, 1],
                ["mouse", "drag", 1, 0],
                ["mouse", "release", 1, 0],
                ["key", "d"]
            ]),
        ),
        (
            "wide characters",
            "日本語abc\n",
            json!([
                ["mouse", "press", 2, 0],
                ["mouse", "drag", 6, 0],
                ["mouse", "release", 6, 0],
                ["key", "y"]
            ]),
        ),
        (
            "line break",
            "alpha\nbeta\n",
            json!([
                ["mouse", "press", 1, 0],
                ["mouse", "drag", 70, 0],
                ["mouse", "release", 70, 0],
                ["key", "d"],
                ["key", "u"]
            ]),
        ),
        (
            "end of file",
            "alpha\nbeta\n",
            json!([
                ["mouse", "press", 1, 0],
                ["mouse", "drag", 70, 1],
                ["mouse", "release", 70, 1],
                ["key", "d"],
                ["key", "u"]
            ]),
        ),
    ] {
        cases.push(json!({"name": name, "text": text, "actions": actions}));
    }
    cases.push(json!({"name": "wrapped rows", "text": "abcdefghijklmnopqrst\nnext\n", "width": 12, "wrap": true,
        "actions": [["mouse", "press", 1, 0], ["mouse", "drag", 2, 1], ["mouse", "release", 2, 1], ["key", "d"]]}));

    for (name, entry, end_row) in [
        ("counted Insert", "3iX", 0),
        ("block Insert", "<C-v>jIX", 1),
        ("counted Replace", "3RX", 0),
    ] {
        cases.push(json!({"name": name, "text": "alpha beta gamma\nsecond line\n",
            "actions": [["key", entry], ["mouse", "press", 2, 0], ["mouse", "drag", 5, end_row], ["mouse", "release", 5, end_row], ["key", "d"]]}));
    }
    cases.push(json!({"name": "Escape past EOL", "text": "alpha\nbeta\n",
        "actions": [["mouse", "press", 1, 0], ["mouse", "drag", 70, 0], ["mouse", "release", 70, 0], ["key", "<Esc>x"]]}));
    cases.push(json!({"name": "stationary past EOL", "text": "alpha\n",
        "actions": [["mouse", "press", 70, 0], ["mouse", "drag", 70, 0], ["mouse", "release", 70, 0]]}));

    assert_matches_neovim(&cases);
}

#[test]
#[ignore = "Requires Neovim; run with NEVI_VIM_ORACLE=1"]
fn vim_oracle_smoke_click_during_a_command_matches_neovim() {
    if std::env::var("NEVI_VIM_ORACLE").as_deref() != Ok("1") {
        return;
    }
    let text = "alpha one\n  beta two\ngamma (three) x\n\ndelta four\n  epsilon five\n";
    let cases: Vec<Value> = [
        // name, keys before the click, keys half typed, column, row, keys after
        ("delete forward", "2Gw", "d", 3, 4, ""),
        ("delete backward", "5Gw", "d", 3, 0, ""),
        ("delete with a count", "2Gw", "3d", 3, 4, ""),
        ("delete into a register", "2Gw", "\"ad", 3, 4, "\"aP"),
        ("delete and undo", "2Gw", "d", 3, 4, "u"),
        ("change forward", "2Gw", "c", 3, 4, "Z<Esc>"),
        ("change backward past EOL", "3G3l", "c", 30, 1, "Z<Esc>"),
        ("change linewise", "2G", "c", 0, 4, "Z<Esc>"),
        ("change nothing", "2Gw", "c", 2, 1, "Z<Esc>"),
        ("yank forward", "2Gw", "y", 3, 4, ""),
        ("yank backward", "5Gw", "y", 3, 0, ""),
        ("yank linewise", "5G", "y", 0, 1, ""),
        ("indent", "2Gw", ">", 3, 4, ""),
        ("indent up to column 1", "2l", ">", 0, 3, ""),
        ("dedent", "2Gw", "<lt>", 3, 2, ""),
        ("lowercase", "2Gw", "gu", 3, 4, ""),
        ("uppercase", "2Gw", "gU", 3, 4, ""),
        ("toggle case backward", "5Gw", "g~", 3, 0, ""),
        ("uppercase nothing in column 1", "2G", "gU", 0, 1, ""),
        ("uppercase nothing on the first line", "", "gU", 0, 0, ""),
        ("column 1 in the indent", "2Gw", "d", 0, 4, ""),
        ("column 1 mid line", "3l", "d", 0, 2, ""),
        ("column 1 after an empty line", "3l", "d", 0, 4, ""),
        ("linewise through an empty line", "", "d", 0, 4, ""),
        ("past EOL is inclusive", "4l", "d", 30, 0, ""),
        ("backward past EOL", "5G2l", "d", 30, 1, ""),
        ("empty line past EOL", "2l", "d", 30, 3, ""),
        ("empty line first column", "2l", "d", 0, 3, ""),
        ("below the last line", "2l", "d", 3, 12, ""),
        ("only blanks around", "", "d", 30, 2, ""),
        ("only blanks around an empty line", "", "d", 30, 3, ""),
        ("yank through an empty line past EOL", "", "y", 30, 3, ""),
        ("toggle case nothing in column 1", "3G", "g~", 0, 2, ""),
        ("reflow forward", "2Gw", "gq", 3, 4, ""),
        ("reflow backward and undo", "5Gw", "gq", 3, 0, "u"),
        ("reflow keeping the cursor", "2Gw", "gw", 3, 4, ""),
        ("operator then g", "2Gw", "dg", 3, 4, ""),
        ("replace swallows", "2Gw", "r", 3, 4, "x"),
        ("find swallows", "2Gw", "f", 3, 4, "x"),
        ("operator find swallows", "2Gw", "df", 3, 4, "x"),
        ("text object swallows", "2Gw", "di", 3, 4, "wx"),
        ("register name swallows", "2Gw", "\"", 3, 4, "x"),
        ("mark swallows", "2Gw", "m", 3, 4, "x"),
        ("window command swallows", "2Gw", "<C-w>", 3, 4, "x"),
        ("visual replace swallows", "2Gwve", "r", 3, 4, "d"),
        ("visual text object swallows", "2Gwv", "i", 3, 4, "d"),
        ("visual find swallows", "2Gwv", "f", 3, 4, "d"),
        ("count is dropped", "2Gw", "3", 3, 4, "x"),
        ("register is dropped", "2Gw", "\"a", 3, 4, "x"),
        ("visual count is dropped", "2Gwv", "3", 3, 4, "x"),
        ("bracket is dropped", "2Gw", "]", 3, 4, "x"),
        ("visual bracket is dropped", "2Gwv", "[", 3, 4, "x"),
    ]
    .into_iter()
    .map(|(name, setup, pending, col, row, after)| {
        json!({"name": name, "text": text, "register": true, "actions": [
            ["send", setup], ["send", pending], ["click", col, row], ["key", ""], ["key", after]]})
    })
    .collect();
    assert_matches_neovim(&cases);
}

#[test]
#[ignore = "Requires Neovim; run with NEVI_VIM_ORACLE=1"]
fn vim_oracle_smoke_mouse_on_closed_folds_matches_neovim() {
    if std::env::var("NEVI_VIM_ORACLE").as_deref() != Ok("1") {
        return;
    }
    let text = "alpha one\n  beta two\ngamma (three) x\ndelta four\nepsilon five\nzeta six\n";
    let folded = ":2,4fold<CR>gg";
    let mut cases: Vec<Value> = Vec::new();
    for (name, setup, col, row, after) in [
        ("click on a fold", "", 5, 1, ""),
        ("click past the fold text", "", 70, 1, ""),
        ("click in column 1 of a fold", "", 0, 1, ""),
        ("click below a fold", "", 4, 2, ""),
        ("click on a fold then down", "", 5, 1, "j"),
        ("click on a fold then up", "", 5, 1, "k"),
        ("click on a fold then delete its line", "", 5, 1, "dd"),
        ("click on a fold then open it", "", 5, 1, "zo"),
        ("click on a fold while typing", "i", 5, 1, "X<Esc>"),
        ("delete up to a click on a fold", "d", 5, 1, ""),
        ("delete down from a fold by a click", "jd", 3, 2, ""),
        ("yank up to a click past a fold", "y", 3, 2, ""),
        ("change up to a click on a fold", "c", 0, 1, "Z<Esc>"),
    ] {
        cases.push(
            json!({"name": name, "text": text, "register": true, "actions": [
            ["send", folded], ["send", setup], ["click", col, row], ["key", ""], ["key", after]]}),
        );
    }
    for (name, from, to, op) in [
        ("drag onto a fold", (2, 0), (5, 1), "y"),
        ("drag from a fold down", (5, 1), (3, 2), "d"),
        ("drag from below up onto a fold", (3, 2), (5, 1), "d"),
        ("drag along a fold", (1, 1), (8, 1), "y"),
        ("drag across a fold", (2, 0), (3, 2), "d"),
        ("drag from a fold to above", (6, 1), (2, 0), "y"),
    ] {
        cases.push(
            json!({"name": name, "text": text, "register": true, "actions": [
            ["send", folded],
            ["mouse", "press", from.0, from.1],
            ["mouse", "drag", to.0, to.1],
            ["mouse", "release", to.0, to.1],
            ["key", op]]}),
        );
    }
    cases.push(json!({"name": "wrapped rows around a fold", "text": "abcdefghijklmnopqrst\nbb\ncc\nnext line that wraps\n",
        "width": 12, "wrap": true, "register": true, "actions": [
            ["send", ":2,3fold<CR>gg"], ["click", 3, 3], ["key", ""], ["click", 3, 4], ["key", ""], ["click", 3, 2], ["key", ""]]}));

    assert_matches_neovim(&cases);
}

#[test]
#[ignore = "Requires Neovim; run with NEVI_VIM_ORACLE=1"]
fn vim_oracle_smoke_click_after_a_forced_kind_matches_neovim() {
    if std::env::var("NEVI_VIM_ORACLE").as_deref() != Ok("1") {
        return;
    }
    let text = "alpha one\n  beta two\ngamma (three) x\n\ndelta four\n  epsilon five\n";
    let cases: Vec<Value> = [
        // name, keys before the click, keys half typed, column, row, keys after
        ("characterwise forward", "2Gw", "dv", 3, 4, ""),
        ("characterwise backward", "5Gw", "dv", 3, 0, ""),
        ("characterwise past EOL", "4l", "dv", 30, 0, ""),
        ("characterwise in column 1", "2Gw", "dv", 0, 4, ""),
        ("linewise delete", "2Gw", "dV", 3, 4, ""),
        ("linewise change", "2Gw", "cV", 3, 4, "Z<Esc>"),
        ("linewise yank", "2Gw", "yV", 3, 4, ""),
        ("linewise indent", "2Gw", ">V", 3, 4, ""),
        ("block delete", "2Gw", "d<C-v>", 3, 4, ""),
        ("block yank", "2Gw", "y<C-v>", 3, 4, ""),
        ("block case", "2Gw", "gU<C-v>", 3, 4, ""),
        ("block change", "2Gw", "c<C-v>", 3, 4, "Z<Esc>"),
        ("block delete and undo", "2Gw", "d<C-v>", 3, 4, "u"),
    ]
    .into_iter()
    .map(|(name, setup, pending, col, row, after)| {
        json!({"name": name, "text": text, "register": true, "actions": [
            ["send", setup], ["send", pending], ["click", col, row], ["key", ""], ["key", after]]})
    })
    .collect();
    assert_matches_neovim(&cases);
}

fn assert_matches_neovim(cases: &[Value]) {
    let script =
        include_str!("oracle.lua").replace("__CASES__", &serde_json::to_string(&cases).unwrap());
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "nevi-mouse-oracle-{}-{unique}.lua",
        std::process::id()
    ));
    std::fs::write(&path, script).unwrap();
    let output = crate::vim_oracle::run_neovim(
        std::process::Command::new("nvim")
            .args(["--clean", "--headless", "-n", "-i", "NONE", "-l"])
            .arg(&path),
    );
    let _ = std::fs::remove_file(path);
    let output = output.expect("run Neovim mouse oracle");
    assert!(
        output.status.success(),
        "Neovim oracle: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected: Vec<Vec<Value>> =
        serde_json::from_slice(&output.stdout).expect("Neovim snapshots");
    assert_eq!(expected.len(), cases.len());
    for (case, snapshots) in cases.iter().zip(expected) {
        let mut editor = editor(case["text"].as_str().unwrap());
        editor.set_size(case["width"].as_u64().unwrap_or(80) as u16, 24);
        editor.settings.editor.wrap = case["wrap"].as_bool().unwrap_or(false);
        editor.settings.editor.wrap_width = crate::config::WrapWidth::Window;
        let actions = case["actions"].as_array().unwrap();
        let mut snapshots = snapshots.into_iter();
        for action in actions {
            if action[0] == "key" || action[0] == "send" {
                for key in
                    crate::input::key_notation::parse_key_sequence(action[1].as_str().unwrap())
                        .unwrap()
                {
                    handle_key(&mut editor, key);
                }
                if action[0] == "send" {
                    continue;
                }
            } else if action[0] == "click" {
                let col = action[1].as_u64().unwrap() as u16;
                let row = action[2].as_u64().unwrap() as u16;
                press(&mut editor, col, row);
                release(&mut editor, col, row);
                continue;
            } else {
                let kind = match action[1].as_str().unwrap() {
                    "press" => MouseEventKind::Down(MouseButton::Left),
                    "drag" => MouseEventKind::Drag(MouseButton::Left),
                    "release" => MouseEventKind::Up(MouseButton::Left),
                    _ => unreachable!(),
                };
                mouse(
                    &mut editor,
                    kind,
                    action[2].as_u64().unwrap() as u16,
                    action[3].as_u64().unwrap() as u16,
                );
            }
            let expected = snapshots.next().expect("a snapshot per checked action");
            let mut actual = snapshot(&editor);
            if case["register"] == true {
                actual["register"] = register(&editor);
            }
            assert_eq!(actual, expected, "{} after {action}", case["name"]);
        }
        assert_eq!(snapshots.next(), None, "{}", case["name"]);
    }
}
