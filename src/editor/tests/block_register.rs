use crate::editor::{Editor, RegisterContent};
use crate::shada::{RegisterEntry, ShadaState};

fn block(text: &str, width: usize) -> RegisterContent {
    RegisterContent::Block {
        text: text.to_string(),
        width,
    }
}

#[test]
fn a_block_register_survives_the_state_file() {
    let mut editor = Editor::default();
    editor.registers.set(Some('a'), block("ab\nc", 3));
    editor.registers.set(None, block("x\ny", 1));
    editor
        .registers
        .set(Some('b'), RegisterContent::Chars("plain".to_string()));

    let written = serde_json::to_string(&editor.export_shada()).unwrap();
    let state: ShadaState = serde_json::from_str(&written).unwrap();
    let mut restored = Editor::default();
    restored.apply_shada(state);

    assert_eq!(restored.registers.get(Some('a')), Some(&block("ab\nc", 3)));
    assert_eq!(restored.registers.get(None), Some(&block("x\ny", 1)));
    assert_eq!(
        restored.registers.get(Some('b')),
        Some(&RegisterContent::Chars("plain".to_string()))
    );
}

#[test]
fn only_a_block_adds_a_field_to_the_state_file() {
    let entry = block("ab\nc", 3).to_shada_entry();
    assert_eq!(
        serde_json::to_value(&entry).unwrap(),
        serde_json::json!({ "text": "ab\nc", "linewise": false, "block_width": 3 })
    );

    let plain = RegisterContent::Lines("ab\n".to_string()).to_shada_entry();
    assert_eq!(
        serde_json::to_value(&plain).unwrap(),
        serde_json::json!({ "text": "ab\n", "linewise": true })
    );
}

#[test]
fn a_register_entry_from_an_older_state_file_still_loads() {
    let entry: RegisterEntry =
        serde_json::from_str(r#"{ "text": "ab\nc", "linewise": false }"#).unwrap();

    assert_eq!(
        RegisterContent::from_shada_entry(entry),
        RegisterContent::Chars("ab\nc".to_string())
    );
}
