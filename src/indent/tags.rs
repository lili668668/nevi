//! What the syntax tree knows that brackets do not show: JSX and HTML tags,
//! and the text between them.

use std::collections::HashMap;
use std::ops::Range;

use tree_sitter::{Node, Tree};

use super::lex::{Bracket, Kind, Start};

/// A part of a line the lexer does not read, standing for `kind` if any.
#[derive(Clone, Copy)]
pub(super) struct Span {
    from: usize,
    pub(super) to: usize,
    pub(super) kind: Option<Kind<'static>>,
}

#[derive(Default)]
pub(super) struct LineHints {
    pub(super) start: Option<Start>,
    spans: Vec<Span>,
    code: Vec<Range<usize>>,
}

impl LineHints {
    pub(super) fn span_at(&self, at: usize) -> Option<Span> {
        let after = self.spans.partition_point(|span| span.from <= at);
        self.spans[..after]
            .last()
            .filter(|span| at < span.to)
            .copied()
    }

    pub(super) fn has_code_at(&self, at: usize) -> bool {
        self.code.iter().any(|range| range.contains(&at))
    }
}

pub(crate) struct TagHints {
    /// HTML: only what `<script>` and `<style>` hold is read as code.
    pub(super) markup_only: bool,
    lines: HashMap<usize, LineHints>,
}

impl TagHints {
    pub(crate) fn collect(tree: &Tree, source: &str, markup_only: bool) -> Self {
        let mut hints = Self {
            markup_only,
            lines: HashMap::new(),
        };
        let mut cursor = tree.walk();
        loop {
            hints.node(cursor.node(), source);
            if cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    for line in hints.lines.values_mut() {
                        line.spans.sort_by_key(|span| span.from);
                    }
                    return hints;
                }
            }
        }
    }

    pub(super) fn line(&self, number: usize) -> Option<&LineHints> {
        self.lines.get(&number)
    }

    fn line_mut(&mut self, number: usize) -> &mut LineHints {
        self.lines.entry(number).or_default()
    }

    fn node(&mut self, node: Node, source: &str) {
        match node.kind() {
            "jsx_element" => {
                let open = node.child_by_field_name("open_tag");
                let close = node.child_by_field_name("close_tag");
                if let (Some(open), Some(close)) = (open, close) {
                    self.tag(node, Bracket::Tag, open, Some(close));
                }
            }
            "jsx_self_closing_element" => self.tag(node, Bracket::Tag, node, None),
            "element" | "script_element" | "style_element" => {
                let bracket = if node.kind() == "element" {
                    Bracket::Tag
                } else {
                    Bracket::CodeTag
                };
                let mut cursor = node.walk();
                let mut open = None;
                let mut close = None;
                for child in node.children(&mut cursor) {
                    match child.kind() {
                        "start_tag" | "self_closing_tag" => open = Some(child),
                        "end_tag" => close = Some(child),
                        _ => {}
                    }
                }
                if let Some(open) = open {
                    self.tag(node, bracket, open, close);
                    if keeps_blanks(open, source) {
                        self.keep_lines_after_the_first(node);
                    }
                }
            }
            "jsx_text" | "text" | "entity" => self.skip(node),
            "raw_text" => {
                for (row, range) in rows(node) {
                    self.line_mut(row).code.push(range);
                }
            }
            "comment" if self.markup_only => {
                let first = node.start_position().row;
                for (row, _) in rows(node).skip(1) {
                    self.line_mut(row).start = Some(Start::Comment(first));
                }
                self.skip(node);
            }
            "quoted_attribute_value" => {
                self.keep_lines_after_the_first(node);
                self.skip(node);
            }
            "string"
                if node
                    .parent()
                    .is_some_and(|parent| parent.kind() == "jsx_attribute") =>
            {
                self.keep_lines_after_the_first(node);
                self.skip(node);
            }
            _ => {}
        }
    }

    /// The tag from `open` to `close`, or a tag that holds nothing.
    fn tag(&mut self, element: Node, bracket: Bracket, open: Node, close: Option<Node>) {
        let start = element.start_position();
        self.emit(start.row, start.column, 1, Kind::Open(bracket));
        let end = open.end_position();
        match close {
            Some(close) => {
                self.emit(end.row, end.column.saturating_sub(1), 1, Kind::TagEnd);
                let closing = close.start_position();
                self.emit(closing.row, closing.column, 2, Kind::Close(bracket));
                let after = close.end_position();
                self.cover(
                    after.row,
                    after.column.saturating_sub(1)..after.column,
                    None,
                );
            }
            None => {
                let text_end = if open.kind() == "start_tag" { 1 } else { 2 };
                self.emit(
                    end.row,
                    end.column.saturating_sub(text_end),
                    text_end,
                    Kind::Close(bracket),
                );
            }
        }
    }

    fn emit(&mut self, row: usize, column: usize, length: usize, kind: Kind<'static>) {
        self.cover(row, column..column + length, Some(kind));
    }

    fn cover(&mut self, row: usize, range: Range<usize>, kind: Option<Kind<'static>>) {
        self.line_mut(row).spans.push(Span {
            from: range.start,
            to: range.end,
            kind,
        });
    }

    fn skip(&mut self, node: Node) {
        for (row, range) in rows(node) {
            self.cover(row, range, None);
        }
    }

    fn keep_lines_after_the_first(&mut self, node: Node) {
        for (row, _) in rows(node).skip(1) {
            self.line_mut(row).start = Some(Start::Literal);
        }
    }
}

/// The byte columns `node` covers on each of its rows.
fn rows(node: Node) -> impl Iterator<Item = (usize, Range<usize>)> {
    let start = node.start_position();
    let end = node.end_position();
    (start.row..=end.row).map(move |row| {
        let from = if row == start.row { start.column } else { 0 };
        let to = if row == end.row {
            end.column
        } else {
            usize::MAX
        };
        (row, from..to)
    })
}

fn keeps_blanks(start_tag: Node, source: &str) -> bool {
    start_tag
        .named_child(0)
        .filter(|name| name.kind() == "tag_name")
        .and_then(|name| source.get(name.byte_range()))
        .is_some_and(|name| matches!(name.to_ascii_lowercase().as_str(), "pre" | "textarea"))
}
