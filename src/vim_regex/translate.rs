//! The tree of a Vim pattern written out in `fancy-regex` syntax.

use super::parser::{Alternatives, Class, Collection, Item, Look, Node, Position, Posix, Relation};
use super::{MatchContext, PatternError, VisualKind, composing};
use crate::screen_column::{cells, column_after};

/// The characters `\k`, `\<` and `\>` take as part of a word, as
/// `Editor::is_word_char` does.
const KEYWORD: &str = "\\p{Alphabetic}\\p{N}_";

const PRINTABLE: &str = "\\x{0}-\\x{1F}\\x{7F}-\\x{9F}\\x{300}-\\x{36F}\\x{200B}-\\x{200F}\
\\x{2028}-\\x{202E}\\x{2060}-\\x{206F}\\x{FEFF}\\x{FFF9}-\\x{FFFF}";

/// The longest line a position atom is checked on.
const MAX_POSITIONAL_LINE: usize = 20_000;

/// The line the pattern is being written for, for `\%l` and the like.
pub(super) struct Line<'a> {
    pub index: usize,
    pub count: usize,
    pub text: &'a str,
}

#[derive(Debug)]
pub(super) struct Translation {
    pub source: String,
    /// Groups that stand where `\zs` was.
    pub starts: Vec<usize>,
    /// Groups that stand where `\ze` was.
    pub ends: Vec<usize>,
    /// The group that each of `\(` `\)` 1 to 9 became.
    pub groups: [Option<usize>; 10],
}

pub(super) struct Translator<'a> {
    ignore_case: bool,
    /// The text searched is all lines joined, not a single one.
    multiline: bool,
    /// The text searched may hold characters of several code points.
    combined: bool,
    /// `\Z`: combining characters are not compared.
    ignore_composing: bool,
    context: &'a MatchContext,
    line: Option<Line<'a>>,
    next_group: usize,
    result: Translation,
}

/// The fewest and most bytes a node can match, and line breaks.
#[derive(Debug, Clone, Copy, Default)]
struct Extent {
    min: usize,
    max: Option<usize>,
    min_breaks: usize,
    max_breaks: Option<usize>,
}

impl Extent {
    const EMPTY: Extent = Extent {
        min: 0,
        max: Some(0),
        min_breaks: 0,
        max_breaks: Some(0),
    };

    fn one(bytes: usize, most: usize) -> Self {
        Extent {
            min: bytes,
            max: Some(most),
            ..Self::EMPTY
        }
    }

    fn then(self, next: Extent) -> Self {
        let add = |a: Option<usize>, b: Option<usize>| Some(a?.saturating_add(b?));
        Extent {
            min: self.min.saturating_add(next.min),
            max: add(self.max, next.max),
            min_breaks: self.min_breaks.saturating_add(next.min_breaks),
            max_breaks: add(self.max_breaks, next.max_breaks),
        }
    }

    fn or(self, other: Extent) -> Self {
        let most = |a: Option<usize>, b: Option<usize>| Some(a?.max(b?));
        Extent {
            min: self.min.min(other.min),
            max: most(self.max, other.max),
            min_breaks: self.min_breaks.min(other.min_breaks),
            max_breaks: most(self.max_breaks, other.max_breaks),
        }
    }

    fn times(self, min: u32, max: Option<u32>) -> Self {
        let most = |one: Option<usize>| match (one, max) {
            (Some(0), _) => Some(0),
            (one, max) => Some(one?.saturating_mul(max? as usize)),
        };
        Extent {
            min: self.min.saturating_mul(min as usize),
            max: most(self.max),
            min_breaks: self.min_breaks.saturating_mul(min as usize),
            max_breaks: most(self.max_breaks),
        }
    }
}

fn sequence(nodes: &[Node]) -> Extent {
    nodes
        .iter()
        .fold(Extent::EMPTY, |total, node| total.then(extent(node)))
}

fn alternatives_extent(alternatives: &Alternatives) -> Extent {
    alternatives
        .0
        .iter()
        .map(|concats| {
            concats
                .last()
                .map_or(Extent::EMPTY, |nodes| sequence(nodes))
        })
        .reduce(Extent::or)
        .unwrap_or(Extent::EMPTY)
}

fn extent(node: &Node) -> Extent {
    let with_break = |newline: bool| Extent {
        max_breaks: Some(usize::from(newline)),
        ..Extent::one(1, 4)
    };
    match node {
        Node::Literal(ch) => Extent::one(ch.len_utf8(), ch.len_utf8()),
        Node::AnyChar { newline } => with_break(*newline),
        Node::Class {
            negated, newline, ..
        } => with_break(*newline || (*negated && *newline)),
        Node::Collection(collection) => with_break(collection.newline),
        Node::Newline => Extent {
            min_breaks: 1,
            max_breaks: Some(1),
            ..Extent::one(1, 1)
        },
        Node::Group { body, .. } => alternatives_extent(body),
        Node::Optional(nodes) => sequence(nodes).times(0, Some(1)),
        Node::BackRef(_) | Node::Composing => Extent {
            max: None,
            ..Extent::EMPTY
        },
        Node::Repeat { node, min, max, .. } => extent(node).times(*min, *max),
        Node::Atomic(node) => extent(node),
        _ => Extent::EMPTY,
    }
}

/// Whether a match of `alternatives` can hold a line break.
pub(super) fn spans_lines(alternatives: &Alternatives) -> bool {
    any_node(alternatives, &|node| match node {
        Node::Newline => true,
        Node::AnyChar { newline } | Node::Class { newline, .. } => *newline,
        Node::Collection(collection) => collection.newline,
        _ => false,
    })
}

/// The most line breaks a match and its lookarounds can cover. `None` when
/// that has no bound or the pattern depends on where in the buffer it is.
pub(super) fn max_line_breaks(alternatives: &Alternatives) -> Option<usize> {
    let mut most = 0;
    for branch in &alternatives.0 {
        let mut total: usize = 0;
        for node in branch.iter().flatten() {
            total = total.checked_add(node_line_breaks(node)?)?;
        }
        most = most.max(total);
    }
    Some(most)
}

fn node_line_breaks(node: &Node) -> Option<usize> {
    match node {
        Node::Newline => Some(1),
        Node::AnyChar { newline } | Node::Class { newline, .. } => Some(usize::from(*newline)),
        Node::Collection(collection) => Some(usize::from(collection.newline)),
        Node::Group { body, .. } => max_line_breaks(body),
        Node::Optional(nodes) => nodes.iter().try_fold(0usize, |total, node| {
            total.checked_add(node_line_breaks(node)?)
        }),
        Node::Repeat { node, max, .. } => match node_line_breaks(node)? {
            0 => Some(0),
            each => each.checked_mul((*max)? as usize),
        },
        Node::Look { node, .. } | Node::Atomic(node) => node_line_breaks(node),
        Node::BackRef(_) | Node::FileStart | Node::FileEnd | Node::Position(_) => None,
        _ => Some(0),
    }
}

/// Whether the pattern depends on where in the buffer it is tried.
pub(super) fn is_positional(alternatives: &Alternatives) -> bool {
    any_node(alternatives, &|node| {
        matches!(node, Node::Position(_) | Node::FileStart | Node::FileEnd)
    })
}

fn any_node(alternatives: &Alternatives, test: &dyn Fn(&Node) -> bool) -> bool {
    alternatives
        .0
        .iter()
        .flatten()
        .flatten()
        .any(|node| node_any(node, test))
}

fn node_any(node: &Node, test: &dyn Fn(&Node) -> bool) -> bool {
    test(node)
        || match node {
            Node::Group { body, .. } => any_node(body, test),
            Node::Optional(nodes) => nodes.iter().any(|node| node_any(node, test)),
            Node::Repeat { node, .. } | Node::Look { node, .. } | Node::Atomic(node) => {
                node_any(node, test)
            }
            _ => false,
        }
}

fn is_assertion(node: &Node) -> bool {
    matches!(
        node,
        Node::LineStart
            | Node::LineEnd
            | Node::FileStart
            | Node::FileEnd
            | Node::WordStart
            | Node::WordEnd
            | Node::Look { .. }
            | Node::Position(_)
    )
}

/// `ch` as a literal outside brackets.
pub(super) fn push_literal(out: &mut String, ch: char) {
    if ch.is_control() {
        push_code(out, ch);
        return;
    }
    if "\\.+*?()|[]{}^$#&-~".contains(ch) {
        out.push('\\');
    }
    out.push(ch);
}

fn push_code(out: &mut String, ch: char) {
    out.push_str(&format!("\\x{{{:X}}}", ch as u32));
}

fn class_set(class: Class) -> (String, bool) {
    let without_digits = |set: &str| (format!("[{set}]--[0-9]"), true);
    let plain = |set: &str| (set.to_string(), false);
    let ident = "0-9A-Za-z_\\x{B5}\\x{C0}-\\x{FF}";
    let file_name = "0-9A-Za-z\\x{A0}-\\x{10FFFF}/\\.\\-_\\+,\\#\\$%\\~=";
    match class {
        Class::Ident => plain(ident),
        Class::IdentNoDigit => without_digits(ident),
        Class::Keyword => plain(KEYWORD),
        Class::KeywordNoDigit => without_digits(KEYWORD),
        Class::FileName => plain(file_name),
        Class::FileNameNoDigit => without_digits(file_name),
        Class::Printable => (format!("[^{PRINTABLE}]"), true),
        Class::PrintableNoDigit => (format!("[^{PRINTABLE}0-9]"), true),
        Class::Space => plain(" \\x{9}"),
        Class::Digit => plain("0-9"),
        Class::Hex => plain("0-9A-Fa-f"),
        Class::Octal => plain("0-7"),
        Class::Word => plain("0-9A-Za-z_"),
        Class::Head => plain("A-Za-z_"),
        Class::Alpha => plain("A-Za-z"),
        Class::Lower => plain("a-z"),
        Class::Upper => plain("A-Z"),
    }
}

fn push_posix(out: &mut String, posix: Posix) {
    match posix {
        Posix::Alnum => out.push_str("0-9A-Za-z"),
        Posix::Alpha => out.push_str("A-Za-z"),
        Posix::Blank => out.push_str(" \\x{9}"),
        Posix::Cntrl => out.push_str("\\x{0}-\\x{1F}\\x{7F}"),
        Posix::Digit => out.push_str("0-9"),
        Posix::Graph => out.push_str("\\x{21}-\\x{7E}"),
        Posix::Lower => out.push_str("\\p{Changes_When_Uppercased}\\x{DF}"),
        Posix::Print => out.push_str(&format!("[^{PRINTABLE}]")),
        Posix::Punct => {
            out.push_str("\\x{21}-\\x{2F}\\x{3A}-\\x{40}\\x{5B}-\\x{60}\\x{7B}-\\x{7E}")
        }
        Posix::Space => out.push_str("\\x{9}-\\x{D}\\x{20}"),
        Posix::Upper => out.push_str("\\p{Changes_When_Lowercased}"),
        Posix::XDigit => out.push_str("0-9A-Fa-f"),
        Posix::Return => out.push_str("\\x{D}"),
        Posix::Tab => out.push_str("\\x{9}"),
        Posix::Escape => out.push_str("\\x{1B}"),
        Posix::Backspace => out.push_str("\\x{8}"),
        Posix::Ident => out.push_str(&class_set(Class::Ident).0),
        Posix::Keyword => out.push_str(KEYWORD),
        Posix::FileName => out.push_str(&class_set(Class::FileName).0),
    }
}

impl<'a> Translator<'a> {
    pub(super) fn new(
        ignore_case: bool,
        multiline: bool,
        combined: bool,
        ignore_composing: bool,
        context: &'a MatchContext,
        line: Option<Line<'a>>,
    ) -> Self {
        Translator {
            ignore_case,
            multiline,
            combined,
            ignore_composing,
            context,
            line,
            next_group: 0,
            result: Translation {
                source: String::new(),
                starts: Vec::new(),
                ends: Vec::new(),
                groups: [None; 10],
            },
        }
    }

    pub(super) fn translate(mut self, tree: &Alternatives) -> Result<Translation, PatternError> {
        let mut out = String::new();
        if self.combined {
            out.push_str(composing::MATCH_START);
            out.push_str("(?:");
            self.alternatives(&mut out, tree)?;
            out.push(')');
            if !self.ignore_composing {
                out.push_str(&format!("(?![{}])", composing::MARKS));
            }
        } else {
            self.alternatives(&mut out, tree)?;
        }
        self.result.source = out;
        Ok(self.result)
    }

    fn alternatives(
        &mut self,
        out: &mut String,
        alternatives: &Alternatives,
    ) -> Result<(), PatternError> {
        for (index, concats) in alternatives.0.iter().enumerate() {
            if index > 0 {
                out.push('|');
            }
            for (position, nodes) in concats.iter().enumerate() {
                let required = position + 1 < concats.len();
                if required {
                    out.push_str("(?=");
                }
                let leads = |node: &Node| match node {
                    Node::Literal(ch) => composing::is_mark(*ch),
                    _ => false,
                };
                if self.combined && nodes.first().is_some_and(leads) {
                    out.push_str(&format!(
                        "[^{}\\n][{}]*?",
                        composing::MARKS,
                        composing::MARKS
                    ));
                }
                for node in nodes {
                    self.node(out, node)?;
                }
                if required {
                    out.push(')');
                }
            }
        }
        Ok(())
    }

    fn marker(&mut self, out: &mut String) -> usize {
        out.push_str("()");
        self.next_group += 1;
        self.next_group
    }

    fn node(&mut self, out: &mut String, node: &Node) -> Result<(), PatternError> {
        match node {
            Node::Literal(ch) => self.literal(out, *ch),
            Node::AnyChar { newline } => {
                let any = if *newline { "(?s:.)" } else { "[^\\n]" };
                self.character(out, any);
            }
            Node::Class {
                class,
                negated,
                newline,
            } => {
                let (set, nested) = class_set(*class);
                let brackets = if *negated {
                    let excluded = if *newline { "" } else { "\\n" };
                    format!("[^{set}{excluded}]")
                } else if nested && *newline {
                    format!("[[{set}]\\n]")
                } else {
                    let added = if *newline { "\\n" } else { "" };
                    format!("[{set}{added}]")
                };
                self.character(out, &brackets);
            }
            Node::Collection(collection) => {
                let mut set = String::new();
                self.collection(&mut set, collection);
                self.character(out, &set);
            }
            Node::LineStart => out.push_str(if self.multiline { "(?m:^)" } else { "\\A" }),
            Node::LineEnd => out.push_str(if self.multiline { "(?m:$)" } else { "\\z" }),
            Node::FileStart => match &self.line {
                Some(line) if line.index != 0 => out.push_str("(?!)"),
                _ => out.push_str("\\A"),
            },
            Node::FileEnd => match &self.line {
                Some(line) if line.index + 1 != line.count => out.push_str("(?!)"),
                Some(_) => out.push_str("\\z"),
                None => out.push_str("(?=\\n?\\z)"),
            },
            Node::WordStart if self.combined => out.push_str(&composing::word_start(KEYWORD)),
            Node::WordStart => {
                out.push_str(&format!("(?<![{KEYWORD}])(?=[{KEYWORD}])"));
            }
            Node::WordEnd if self.combined => out.push_str(&composing::word_end(KEYWORD)),
            Node::WordEnd => {
                out.push_str(&format!("(?<=[{KEYWORD}])(?![{KEYWORD}])"));
            }
            Node::MatchStart => {
                let group = self.marker(out);
                self.result.starts.push(group);
            }
            Node::MatchEnd => {
                let group = self.marker(out);
                self.result.ends.push(group);
            }
            Node::Newline => out.push_str("\\n"),
            Node::Group { index, body } => {
                match index {
                    Some(index) => {
                        self.next_group += 1;
                        self.result.groups[*index] = Some(self.next_group);
                        out.push('(');
                    }
                    None => out.push_str("(?:"),
                }
                self.alternatives(out, body)?;
                out.push(')');
            }
            Node::Optional(nodes) => {
                for node in nodes {
                    out.push_str("(?:");
                    self.node(out, node)?;
                }
                for _ in nodes {
                    out.push_str(")?");
                }
            }
            Node::BackRef(index) => {
                if let Some(group) = self.result.groups[*index] {
                    let folding = if self.ignore_case { "i" } else { "" };
                    out.push_str(&format!("(?({group})(?{folding}:\\{group}))"));
                }
            }
            Node::Repeat {
                node,
                min,
                max,
                greedy,
            } => {
                if is_assertion(node) {
                    if *min > 0 {
                        self.node(out, node)?;
                    }
                    return Ok(());
                }
                out.push_str("(?:");
                self.node(out, node)?;
                out.push(')');
                match (*min, *max) {
                    (0, None) => out.push('*'),
                    (1, None) => out.push('+'),
                    (0, Some(1)) => out.push('?'),
                    (min, None) => out.push_str(&format!("{{{min},}}")),
                    (min, Some(max)) => out.push_str(&format!("{{{min},{max}}}")),
                }
                if !*greedy {
                    out.push('?');
                }
            }
            Node::Look { node, look, limit } => self.look(out, node, *look, *limit)?,
            Node::Atomic(node) => {
                out.push_str("(?>");
                self.node(out, node)?;
                out.push(')');
            }
            Node::Position(position) => self.position(out, *position)?,
            Node::Composing => out.push_str("\\p{M}*"),
        }
        Ok(())
    }

    /// An atom that takes any one of many characters.
    fn character(&self, out: &mut String, atom: &str) {
        if self.combined {
            out.push_str(&composing::whole_character(atom));
        } else {
            out.push_str(atom);
        }
    }

    fn literal(&self, out: &mut String, ch: char) {
        if self.combined && composing::is_mark(ch) {
            let marks = composing::MARKS;
            out.push_str(&format!("(?:[{marks}]*?"));
            push_literal(out, ch);
            out.push_str(&format!("[{marks}]*)"));
            return;
        }
        self.plain_literal(out, ch);
        if self.combined && self.ignore_composing {
            out.push_str(composing::REST);
        }
    }

    fn plain_literal(&self, out: &mut String, ch: char) {
        let folds = self.ignore_case && (ch.to_lowercase().ne([ch]) || ch.to_uppercase().ne([ch]));
        if folds {
            out.push_str("(?i:");
            push_literal(out, ch);
            out.push(')');
        } else {
            push_literal(out, ch);
        }
    }

    fn collection(&self, out: &mut String, collection: &Collection) {
        let mut set = String::new();
        let mut breaks = false;
        let mut case_classes = false;
        for item in &collection.items {
            match *item {
                Item::Char(ch) => push_code(&mut set, ch),
                Item::Range(low, high) => {
                    breaks |= (low..=high).contains(&'\n');
                    push_code(&mut set, low);
                    set.push('-');
                    push_code(&mut set, high);
                }
                Item::Posix(posix) => {
                    breaks |= matches!(posix, Posix::Space | Posix::Cntrl);
                    case_classes |= matches!(posix, Posix::Lower | Posix::Upper);
                    push_posix(&mut set, posix);
                }
            }
        }
        let folds = self.ignore_case && !case_classes;
        if folds {
            out.push_str("(?i:");
        }
        if collection.negated {
            let excluded = if collection.newline { "" } else { "\\n" };
            if set.is_empty() && excluded.is_empty() {
                out.push_str("(?s:.)");
            } else {
                out.push_str(&format!("[^{set}{excluded}]"));
            }
        } else {
            let added = if collection.newline { "\\n" } else { "" };
            if set.is_empty() && added.is_empty() {
                out.push_str("(?!)");
            } else if breaks && !collection.newline {
                out.push_str(&format!("[[{set}]&&[^\\n]]"));
            } else {
                out.push_str(&format!("[{set}{added}]"));
            }
        }
        if folds {
            out.push(')');
        }
    }

    fn look(
        &mut self,
        out: &mut String,
        node: &Node,
        look: Look,
        limit: Option<usize>,
    ) -> Result<(), PatternError> {
        let behind = matches!(look, Look::Behind | Look::NotBehind);
        if behind {
            let size = extent(node);
            // Vim looks back no further than the line before, or the number
            // of bytes given.
            if size.min_breaks > 1 || limit.is_some_and(|limit| limit > 0 && size.min > limit) {
                if look == Look::Behind {
                    out.push_str("(?!)");
                }
                return Ok(());
            }
            if size.max_breaks.is_none_or(|breaks| breaks > 1) {
                return Err(PatternError::unsupported(
                    "\\@<= and \\@<! over more than one line break",
                ));
            }
            if let Some(limit) = limit.filter(|limit| *limit > 0)
                && size.max.is_none_or(|most| most > limit)
                && node_any(node, &|node| matches!(node, Node::Repeat { .. }))
            {
                return Err(PatternError::unsupported(
                    "a byte count on \\@<= or \\@<! that cuts the match short",
                ));
            }
        }
        out.push_str(match look {
            Look::Ahead => "(?=",
            Look::NotAhead => "(?!",
            Look::Behind => "(?<=",
            Look::NotBehind => "(?<!",
        });
        self.node(out, node)?;
        out.push(')');
        Ok(())
    }

    /// Require the position to be between `low` and `high` characters into
    /// the line.
    fn require_offset(out: &mut String, text: &str, low: usize, high: usize) {
        let total = text.chars().count();
        if low > high || low > total {
            out.push_str("(?!)");
            return;
        }
        let high = high.min(total);
        if low == 0 && high == total {
            return;
        }
        let any = if text.is_ascii() {
            "[\\x{0}-\\x{7F}]"
        } else {
            "(?s:.)"
        };
        let (fewest, most) = (total - high, total - low);
        if high == total {
            out.push_str(&format!("(?={any}{{0,{most}}}\\z)"));
        } else if low == 0 {
            out.push_str(&format!("(?={any}{{{fewest}}})"));
        } else {
            out.push_str(&format!("(?={any}{{{fewest},{most}}}\\z)"));
        }
    }

    fn position(&mut self, out: &mut String, position: Position) -> Result<(), PatternError> {
        let Some(line) = &self.line else {
            return Err(PatternError::unsupported(
                "a position atom (\\%l, \\%c, \\%v, \\%V, \\%#, \\%'m) in a pattern that spans lines",
            ));
        };
        if line.text.len() > MAX_POSITIONAL_LINE {
            return Err(PatternError::unsupported(
                "a position atom on a line this long",
            ));
        }
        let (index, text) = (line.index, line.text);
        let context = self.context;
        let total = text.chars().count();
        let nothing = (1, 0);
        let all = (0, total);
        let (low, high) = match position {
            Position::Line(relation, number) => {
                let number = number.unwrap_or(context.cursor.0 + 1);
                let holds = match relation {
                    Relation::Before => index + 1 < number,
                    Relation::At => index + 1 == number,
                    Relation::After => index + 1 > number,
                };
                if holds { all } else { nothing }
            }
            Position::Column(relation, number) => {
                let number = number.unwrap_or_else(|| {
                    let cursor_line = context.cursor_line.as_str();
                    byte_of(cursor_line, context.cursor.1) + 1
                });
                let before = text
                    .char_indices()
                    .take_while(|(byte, _)| byte + 1 < number)
                    .count();
                let starts_there = byte_of(text, before) + 1 == number;
                match relation {
                    Relation::At if starts_there => (before, before),
                    Relation::At => nothing,
                    Relation::Before => match before {
                        0 => nothing,
                        before => (0, before - 1),
                    },
                    Relation::After => (before + usize::from(starts_there), total),
                }
            }
            Position::ScreenColumn(relation, number) => {
                let number = number.unwrap_or_else(|| {
                    let cursor = context.cursor_line.chars().take(context.cursor.1);
                    column_after(0, cursor, context.tab_width) + 1
                });
                let (mut column, mut before, mut starts_there) = (0, 0, false);
                for cell in cells(text.chars().chain([' ']), 0, context.tab_width) {
                    if cell.starts && column + 1 >= number {
                        starts_there = column + 1 == number;
                        break;
                    }
                    column += cell.width;
                    before += 1;
                }
                match relation {
                    Relation::At if starts_there => (before, before),
                    Relation::At => nothing,
                    Relation::Before => match before {
                        0 => nothing,
                        before => (0, before - 1),
                    },
                    Relation::After => (before + usize::from(starts_there), total),
                }
            }
            Position::Cursor => {
                if index == context.cursor.0 {
                    (context.cursor.1, context.cursor.1)
                } else {
                    nothing
                }
            }
            Position::Mark(relation, mark) => match context.marks.get(&mark) {
                None => nothing,
                Some(&(mark_line, col)) => match relation {
                    Relation::At if index == mark_line => (col, col),
                    Relation::At => nothing,
                    Relation::Before if index < mark_line => all,
                    Relation::Before if index == mark_line && col > 0 => (0, col - 1),
                    Relation::Before => nothing,
                    Relation::After if index > mark_line => all,
                    Relation::After if index == mark_line => (col + 1, total),
                    Relation::After => nothing,
                },
            },
            Position::Visual => match &context.visual {
                Some(area) if (area.first_line..=area.last_line).contains(&index) => {
                    match area.kind {
                        VisualKind::Lines => all,
                        VisualKind::Chars { start, end } => (
                            if index == area.first_line { start } else { 0 },
                            if index == area.last_line { end } else { total },
                        ),
                        VisualKind::Block { left, right } => {
                            let (mut column, mut low, mut high) = (0, None, 0);
                            let mut inside = false;
                            for (offset, cell) in
                                cells(text.chars(), 0, context.tab_width).enumerate()
                            {
                                if cell.starts {
                                    let next = column + cell.width;
                                    inside = next > left && column <= right;
                                    column = next;
                                }
                                if inside {
                                    low.get_or_insert(offset);
                                    high = offset;
                                }
                            }
                            low.map_or(nothing, |low| (low, high))
                        }
                    }
                }
                _ => nothing,
            },
        };
        Self::require_offset(out, text, low, high);
        Ok(())
    }
}

fn byte_of(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map_or(text.len(), |(byte, _)| byte)
}
