use crate::editor::Editor;
use crate::input::key_notation::parse_key_sequence;
use crate::terminal::handle_key;

fn editor_in_insert_at_line_end(content: &str, line: usize) -> Editor {
    let mut editor = Editor::default();
    editor.replace_buffer_content(content);
    editor.cursor.line = line;
    editor.enter_insert_mode_end();
    editor
}

#[test]
fn closing_brace_after_tabs_removes_one_level_and_undo_restores_the_tabs() {
    let mut editor = editor_in_insert_at_line_end("\t\t\t\t\n", 0);

    editor.insert_char('}');

    assert_eq!(editor.buffer().content(), "\t\t\t}\n");
    assert_eq!(editor.cursor.col, 4);
    editor.enter_normal_mode();
    editor.undo();
    assert_eq!(editor.buffer().content(), "\t\t\t\t\n");
}

#[test]
fn closing_brace_counts_a_tab_as_one_level() {
    let mut editor = editor_in_insert_at_line_end("{\n\t\n", 1);

    editor.insert_char('}');

    assert_eq!(editor.buffer().content(), "{\n}\n");
}

#[test]
fn linewise_changes_leave_no_indent_without_auto_indent() {
    for keys in ["ccX<Esc>", "VcX<Esc>", "SX<Esc>", "cjX<Esc>"] {
        let mut editor = Editor::default();
        editor.settings.editor.auto_indent = false;
        editor.replace_buffer_content("\tabc\n\tdef\n");

        for key in parse_key_sequence(keys).expect("parse keys") {
            handle_key(&mut editor, key);
        }

        let expected = if keys == "cjX<Esc>" {
            "X\n"
        } else {
            "X\n\tdef\n"
        };
        assert_eq!(editor.buffer().content(), expected, "{keys}");
    }
}

fn press(editor: &mut Editor, keys: &str) {
    for key in parse_key_sequence(keys).expect("parse keys") {
        handle_key(editor, key);
    }
}

fn editor_for(name: &str, content: &str) -> Editor {
    let mut editor = Editor::default();
    editor.replace_buffer_content(content);
    if !name.is_empty() {
        editor.set_buffer_path(std::env::temp_dir().join(name));
    }
    editor
}

/// `gg=G` over `content`, checking that a second time changes nothing.
fn equals(name: &str, content: &str) -> String {
    let mut editor = editor_for(name, content);
    press(&mut editor, "gg=G");
    let once = editor.buffer().content();
    press(&mut editor, "gg=G");
    assert_eq!(editor.buffer().content(), once, "{name}: a second =");
    once
}

fn assert_left_alone(name: &str, content: &str) {
    assert_eq!(equals(name, content), content, "{name}");
}

/// The text with every line's indent removed.
fn flattened(content: &str) -> String {
    content
        .split_inclusive('\n')
        .map(|line| line.trim_start_matches([' ', '\t']))
        .collect()
}

/// `=` leaves `content` as it is and builds it again from flat lines.
fn assert_rebuilt(name: &str, content: &str) {
    assert_left_alone(name, content);
    assert_eq!(equals(name, &flattened(content)), content, "{name}, flat");
}

#[test]
fn equals_leaves_languages_without_a_rule_untouched() {
    for (name, content) in [
        (
            "a.py",
            "def f(x):\n    if x:\n        return [\n  1,\n        ]\n",
        ),
        ("a.yaml", "a:\n  b: 1\n  c:\n    - d\n    - e: [f,\n g]\n"),
        (
            "a.rb",
            "class A\n  def f\n    g(\n      1\n    )\n  end\nend\n",
        ),
        ("a.sh", "if x; then\n    y() {\n  z\n    }\nfi\n"),
        (
            "a.md",
            "# t\n\n- a\n  - b\n    - (c\n d)\n\n1. x\n   more\n",
        ),
        (
            "a.lua",
            "local M = {\n  f = function()\n    g()\n  end,\n}\n",
        ),
        ("a.typ", "- a\n  - b\n"),
        ("Makefile", "a:\n\tb $(c)\n  d\n"),
    ] {
        assert_left_alone(name, content);
    }
}

#[test]
fn equals_keeps_the_indent_of_plain_text_outside_brackets() {
    for name in ["", "a.txt"] {
        assert_left_alone(
            name,
            "Title\n    quoted\n  less\n\nit isn't (done\n    yet)\n",
        );
        assert_eq!(
            equals(name, "  note {\nbody\n      more\n}\n    after\n"),
            "  note {\n      body\n      more\n  }\n    after\n"
        );
    }
}

#[test]
fn equals_places_rust_match_arms_after_a_block_arm() {
    assert_rebuilt(
        "a.rs",
        "fn a(x: i32) -> i32 {\n    match x {\n        1 => {\n            y\n        }\n        _ => 0,\n    }\n}\n",
    );
}

#[test]
fn equals_keeps_rust_lines_that_carry_on_a_statement() {
    assert_left_alone(
        "a.rs",
        concat!(
            "impl<T> A for B<T>\nwhere\n    T: C,\n{\n",
            "    fn f(&self) -> bool {\n",
            "        let x = self\n            .items\n            .map(|x| {\n                x\n            })\n            .count();\n",
            "        let y = matches!(\n            x,\n            A { .. }\n                | B {\n                    ..\n                }\n        );\n",
            "        if x > 1\n            && y\n        {\n            return false;\n        }\n",
            "        match x {\n            n\n                if n > 2 =>\n            {\n                true\n            }\n            _ => Default {\n                ..Default::default()\n            },\n        }\n    }\n}\n",
        ),
    );
}

#[test]
fn equals_indents_c_case_labels_and_bodies_without_braces() {
    assert_rebuilt(
        "a.c",
        concat!(
            "int main()\n{\n",
            "    switch (x) {\n        case 1:\n        case 2:\n            y();\n            break;\n        case 3: {\n            z();\n        }\n            break;\n        default:\n            break;\n    }\n",
            "    if (x)\n        y();\n    else if (z)\n        w();\n    else\n        v();\n",
            "    for (;;)\n        while (x)\n            if (y)\n                a();\n            else\n                b();\n",
            "    if (x)\n        // why\n        y();\n    after();\n",
            "    if (x)\n        if (y) {\n            z();\n        }\n        else\n            w();\n",
            "    do\n        x++;\n    while (x);\n",
            "    do {\n        x++;\n    } while (x);\n",
            "    if (x)\n    {\n        y();\n    }\n",
            "    return 0;\n}\n",
        ),
    );
}

#[test]
fn equals_keeps_case_and_access_labels_already_in_the_column_of_their_block() {
    assert_left_alone(
        "a.cpp",
        "class A {\npublic:\n    A();\n\nprivate:\n    int x;\n};\nvoid f() {\n    switch (x) {\n    case 1:\n    case 2:\n        g();\n        break;\n    default:\n        break;\n    }\n}\n",
    );
}

#[test]
fn equals_places_go_case_labels_with_their_switch() {
    assert_rebuilt(
        "a.go",
        "func f() {\n    switch x {\n    case 1:\n        g()\n    default:\n        h()\n    }\n}\n",
    );
}

#[test]
fn equals_follows_tags_in_jsx_and_html() {
    assert_rebuilt(
        "a.tsx",
        "function A() {\n    return (\n        <div>\n            <h1>It's {n}</h1>\n            {list.map((x) => (\n                <B key={x} />\n            ))}\n            <input\n                disabled\n            />\n        </div>\n    );\n}\n",
    );
    assert_rebuilt(
        "a.html",
        "<html>\n    <body>\n        <p>one (two\n            three</p>\n        <br>\n        <script>\n            if (x) {\n                y(\"</p>\");\n            }\n        </script>\n    </body>\n</html>\n",
    );
    assert_left_alone("a.html", "<div>\n    <pre>\n  a\n      b\n</pre>\n</div>\n");
}

#[test]
fn equals_never_moves_lines_inside_strings() {
    for (name, content) in [
        (
            "a.rs",
            "fn f() {\n    let a = \"x {\n  y\n\";\n    let b = r#\"\n )\n\"#;\n    let c = '{';\n}\n",
        ),
        (
            "a.ts",
            "function f() {\n    const a = `x {\n  ${y(\"}\")}\n      z`;\n    const b = /[({]/;\n}\n",
        ),
        ("a.go", "func f() {\n    a := `{\n  b\n`\n}\n"),
        (
            "a.php",
            "<?php\nfunction f() {\n    $a = <<<EOT\n  {\nEOT;\n    $b = '\n (';\n}\n",
        ),
        (
            "a.swift",
            "func f() {\n    let a = \"\"\"\n  {\n      \"\"\"\n}\n",
        ),
        ("a.toml", "a = \"\"\"\n  {\n\"\"\"\nb = 1\n"),
        ("a.c", "int f() {\n    char *a = \"x\\\n  {\";\n}\n"),
    ] {
        assert_left_alone(name, content);
    }
}

#[test]
fn equals_shifts_a_block_comment_as_a_whole() {
    assert_eq!(
        equals("a.c", "void f() {\n/* a {\n     b\n */\nc();\n}\n"),
        "void f() {\n    /* a {\n         b\n     */\n    c();\n}\n"
    );
}

#[test]
fn equals_leaves_a_line_with_the_right_width_in_tabs() {
    let tabs = "func f() {\n\tif x {\n\t\tg()\n\t}\n}\n";
    assert_left_alone("a.go", tabs);
    assert_eq!(
        equals("a.go", "func f() {\n\tif x {\n\tg()\n\t}\n}\n"),
        "func f() {\n\tif x {\n\t    g()\n\t}\n}\n"
    );
}

#[test]
fn equals_of_one_line_goes_by_the_lines_above_as_they_are() {
    let mut editor = editor_for("a.c", "  if (x)\ny();\n");

    press(&mut editor, "j==");

    assert_eq!(editor.buffer().content(), "  if (x)\n      y();\n");
    press(&mut editor, "u");
    assert_eq!(editor.buffer().content(), "  if (x)\ny();\n");
}

#[test]
fn equals_keeps_java_arguments_two_levels_in_and_wrapped_case_labels() {
    assert_left_alone(
        "A.java",
        "class A {\n    Map<String, Integer> m = Map.of(\n            \"a\", 1,\n            \"b\", 2);\n}\n",
    );
    assert_left_alone(
        "a.go",
        "func f() {\n    switch {\n    case a &&\n        b:\n        g()\n    }\n}\n",
    );
}

#[test]
fn equals_leaves_html_alone_without_a_syntax_tree() {
    let content = "<div>\n  <p>x</p>\n</div>\n";
    let mut editor = editor_for("a.html", content);
    editor
        .syntax
        .set_parse_budget((std::time::Duration::ZERO, std::time::Duration::ZERO));
    press(&mut editor, "ggO<Esc>ggdd");

    press(&mut editor, "gg=G");

    assert_eq!(editor.buffer().content(), content);
}
