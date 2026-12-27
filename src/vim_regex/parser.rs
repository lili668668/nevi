//! Vim's pattern syntax (`:help pattern`) read into a small tree.

use super::PatternError;

/// Characters whose meaning changes when a backslash is put before them.
const META: &str = "%&()*+.123456789<=>?@ACDFHIKLMOPSUVWXZ[_acdfhiklmnopsuvwxz{|~";

const MAX_GROUPS: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Magic {
    VeryNo,
    No,
    Yes,
    Very,
}

/// A character class atom such as `\s` or `\k`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    Ident,
    IdentNoDigit,
    Keyword,
    KeywordNoDigit,
    FileName,
    FileNameNoDigit,
    Printable,
    PrintableNoDigit,
    Space,
    Digit,
    Hex,
    Octal,
    Word,
    Head,
    Alpha,
    Lower,
    Upper,
}

/// A `[:name:]` class inside a collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Posix {
    Alnum,
    Alpha,
    Blank,
    Cntrl,
    Digit,
    Graph,
    Lower,
    Print,
    Punct,
    Space,
    Upper,
    XDigit,
    Return,
    Tab,
    Escape,
    Backspace,
    Ident,
    Keyword,
    FileName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Item {
    Char(char),
    Range(char, char),
    Posix(Posix),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Collection {
    pub negated: bool,
    pub newline: bool,
    pub items: Vec<Item>,
}

/// Where a `\%23l` style atom has to be, relative to the number given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Relation {
    Before,
    At,
    After,
}

/// The number of a `\%23l`, `\%23c` or `\%23v` atom. `None` is the cursor's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Position {
    Line(Relation, Option<usize>),
    Column(Relation, Option<usize>),
    ScreenColumn(Relation, Option<usize>),
    Mark(Relation, char),
    Cursor,
    Visual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    Ahead,
    NotAhead,
    Behind,
    NotBehind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Node {
    Literal(char),
    AnyChar {
        newline: bool,
    },
    Class {
        class: Class,
        negated: bool,
        newline: bool,
    },
    Collection(Collection),
    LineStart,
    LineEnd,
    FileStart,
    FileEnd,
    WordStart,
    WordEnd,
    MatchStart,
    MatchEnd,
    Newline,
    Group {
        index: Option<usize>,
        body: Box<Alternatives>,
    },
    /// `\%[abc]`: as many of the atoms as match, in order.
    Optional(Vec<Node>),
    BackRef(usize),
    Repeat {
        node: Box<Node>,
        min: u32,
        max: Option<u32>,
        greedy: bool,
    },
    Look {
        node: Box<Node>,
        look: Look,
        limit: Option<usize>,
    },
    Atomic(Box<Node>),
    Position(Position),
    Composing,
}

/// The branches separated by `\|`; each is the concats joined by `\&`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Alternatives(pub Vec<Vec<Vec<Node>>>);

#[derive(Debug)]
pub(super) struct Parsed {
    pub tree: Alternatives,
    /// `\c` or `\C` anywhere in the pattern.
    pub forced_case: Option<bool>,
    /// `\Z` anywhere in the pattern.
    pub ignore_composing: bool,
}

#[derive(Debug, Clone, Copy)]
struct Token {
    ch: char,
    magic: bool,
    len: usize,
}

impl Token {
    fn is(self, ch: char) -> bool {
        self.magic && self.ch == ch
    }
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    magic: Magic,
    /// At the start of a branch, where `*` is literal and `^` an anchor.
    at_start: bool,
    /// Just after `\n`, where `^` is an anchor again but `*` still repeats.
    after_break: bool,
    groups: usize,
    closed: [bool; MAX_GROUPS + 1],
    forced_case: Option<bool>,
    ignore_composing: bool,
    last_substitute: Option<&'a str>,
}

fn error(message: impl Into<String>) -> PatternError {
    PatternError::new(message)
}

/// Read `pattern`. `last_substitute` is what `~` stands for.
pub(super) fn parse(pattern: &str, last_substitute: Option<&str>) -> Result<Parsed, PatternError> {
    let mut parser = Parser {
        chars: pattern.chars().collect(),
        pos: 0,
        magic: Magic::Yes,
        at_start: true,
        after_break: false,
        groups: 0,
        closed: [false; MAX_GROUPS + 1],
        forced_case: None,
        ignore_composing: false,
        last_substitute,
    };
    if pattern.starts_with("\\%#=") {
        if !matches!(parser.chars.get(4), Some('0'..='2')) {
            return Err(error("E864: \\%#= can only be followed by 0, 1, or 2"));
        }
        parser.pos = 5;
    }
    let tree = parser.alternatives()?;
    if parser.peek().is_some() {
        let very = parser.magic == Magic::Very;
        return Err(error(if very {
            "E55: Unmatched )"
        } else {
            "E55: Unmatched \\)"
        }));
    }
    Ok(Parsed {
        tree,
        forced_case: parser.forced_case,
        ignore_composing: parser.ignore_composing,
    })
}

impl Parser<'_> {
    fn peek(&self) -> Option<Token> {
        let ch = *self.chars.get(self.pos)?;
        if ch != '\\' {
            return Some(Token {
                ch,
                magic: self.is_magic(ch, self.pos, false),
                len: 1,
            });
        }
        let Some(&next) = self.chars.get(self.pos + 1) else {
            return Some(Token {
                ch: '\\',
                magic: false,
                len: 1,
            });
        };
        let (ch, magic) = if META.contains(next) {
            (next, !self.is_magic(next, self.pos + 1, true))
        } else {
            match next {
                'e' => ('\u{1b}', false),
                't' => ('\t', false),
                'r' => ('\r', false),
                'b' => ('\u{8}', false),
                '$' | '^' => (next, self.magic == Magic::VeryNo),
                _ => (next, false),
            }
        };
        Some(Token { ch, magic, len: 2 })
    }

    /// Whether `ch` standing alone has its special meaning here.
    fn is_magic(&self, ch: char, at: usize, escaped: bool) -> bool {
        match ch {
            '.' | '[' | '~' => self.magic >= Magic::Yes,
            '(' | ')' | '{' | '%' | '+' | '=' | '?' | '@' | '!' | '&' | '|' | '<' | '>' => {
                self.magic == Magic::Very
            }
            '*' => self.magic >= Magic::Yes && (escaped || !self.at_start || self.after_break),
            '^' => self.magic >= Magic::No && (self.at_start || self.magic == Magic::Very),
            '$' => {
                self.magic >= Magic::No && (self.magic == Magic::Very || self.ends_branch(at + 1))
            }
            _ => false,
        }
    }

    /// Whether only the end of a branch follows `from`, so that `$` anchors.
    fn ends_branch(&self, mut from: usize) -> bool {
        let mut very = false;
        while self.chars.get(from) == Some(&'\\') {
            match self.chars.get(from + 1) {
                Some('v') => very = true,
                Some('m' | 'M' | 'V') => very = false,
                Some('c' | 'C' | 'Z') => {}
                _ => break,
            }
            from += 2;
        }
        match self.chars.get(from) {
            None => true,
            Some('\\') => matches!(self.chars.get(from + 1), Some('|' | '&' | ')' | 'n')),
            Some('|' | '&' | ')') => very,
            _ => false,
        }
    }

    fn bump(&mut self, token: Token) {
        self.pos += token.len;
        self.at_start = false;
        self.after_break = false;
    }

    fn take(&mut self) -> Option<Token> {
        let token = self.peek()?;
        self.bump(token);
        Some(token)
    }

    /// The next plain character, whatever its magic.
    fn take_char(&mut self) -> Option<char> {
        self.take().map(|token| token.ch)
    }

    fn alternatives(&mut self) -> Result<Alternatives, PatternError> {
        let mut branches = Vec::new();
        loop {
            let mut concats = vec![self.concat()?];
            while let Some(token) = self.peek().filter(|token| token.is('&')) {
                self.bump(token);
                self.at_start = true;
                concats.push(self.concat()?);
            }
            branches.push(concats);
            let Some(token) = self.peek().filter(|token| token.is('|')) else {
                return Ok(Alternatives(branches));
            };
            self.bump(token);
            self.at_start = true;
        }
    }

    fn concat(&mut self) -> Result<Vec<Node>, PatternError> {
        let mut nodes = Vec::new();
        while let Some(token) = self.peek() {
            if token.magic {
                match token.ch {
                    '|' | '&' | ')' => break,
                    'c' | 'C' => {
                        if self.forced_case != Some(true) {
                            self.forced_case = Some(token.ch == 'c');
                        }
                        self.pos += token.len;
                        continue;
                    }
                    'm' | 'M' | 'v' | 'V' => {
                        self.magic = match token.ch {
                            'm' => Magic::Yes,
                            'M' => Magic::No,
                            'v' => Magic::Very,
                            _ => Magic::VeryNo,
                        };
                        self.pos += token.len;
                        continue;
                    }
                    'Z' => {
                        self.ignore_composing = true;
                        self.pos += token.len;
                        continue;
                    }
                    _ => {}
                }
            }
            self.piece(&mut nodes)?;
        }
        Ok(nodes)
    }

    /// One atom and the multi after it.
    fn piece(&mut self, nodes: &mut Vec<Node>) -> Result<(), PatternError> {
        let mut atom = Vec::new();
        self.atom(&mut atom)?;
        let Some(token) = self.peek().filter(|token| is_multi(*token)) else {
            nodes.append(&mut atom);
            return Ok(());
        };
        if atom.is_empty() {
            return Err(error(format!("E866: (NFA regexp) Misplaced {}", token.ch)));
        }
        let Some(node) = atom.pop() else {
            return Ok(());
        };
        nodes.append(&mut atom);
        self.bump(token);
        if matches!(node, Node::MatchStart | Node::MatchEnd) {
            let which = if node == Node::MatchStart { "zs" } else { "ze" };
            return Err(error(format!("E888: (NFA regexp) cannot repeat \\{which}")));
        }
        let node = Box::new(node);
        let repeat = |min, max, greedy, node| Node::Repeat {
            node,
            min,
            max,
            greedy,
        };
        let piece = match token.ch {
            '*' => repeat(0, None, true, node),
            '+' => repeat(1, None, true, node),
            '=' | '?' => repeat(0, Some(1), true, node),
            '{' => {
                let (min, max, greedy) = self.limits()?;
                repeat(min, max, greedy, node)
            }
            _ => self.look(node)?,
        };
        nodes.push(piece);
        if self.peek().is_some_and(is_multi) {
            return Err(error(
                "E871: (NFA regexp) Can't have a multi follow a multi",
            ));
        }
        Ok(())
    }

    fn number(&mut self) -> Option<u32> {
        let mut value: Option<u32> = None;
        while let Some(digit) = self.chars.get(self.pos).and_then(|ch| ch.to_digit(10)) {
            value = Some(value.unwrap_or(0).saturating_mul(10).saturating_add(digit));
            self.pos += 1;
        }
        value
    }

    /// The rest of `\{n,m}`: the bounds, and whether it takes as many as it can.
    fn limits(&mut self) -> Result<(u32, Option<u32>, bool), PatternError> {
        let lazy = self.chars.get(self.pos) == Some(&'-');
        self.pos += usize::from(lazy);
        let first = self.number();
        let (mut min, mut max) = (first.unwrap_or(0), first);
        if self.chars.get(self.pos) == Some(&',') {
            self.pos += 1;
            max = self.number();
        }
        self.pos += usize::from(self.chars.get(self.pos) == Some(&'\\'));
        if self.chars.get(self.pos) != Some(&'}') {
            return Err(error("E870: (NFA regexp) Error reading repetition limits"));
        }
        self.pos += 1;
        if let Some(high) = max
            && high < min
        {
            max = Some(min);
            min = high;
        }
        Ok((min, max, !lazy))
    }

    /// The rest of `\@=` and the like, applied to `node`.
    fn look(&mut self, node: Box<Node>) -> Result<Node, PatternError> {
        let limit = self.number().map(|value| value as usize);
        let look = |look, node| Node::Look { node, look, limit };
        Ok(match self.take_char() {
            Some('=') => look(Look::Ahead, node),
            Some('!') => look(Look::NotAhead, node),
            Some('>') => Node::Atomic(node),
            Some('<') => match self.take_char() {
                Some('=') => look(Look::Behind, node),
                Some('!') => look(Look::NotBehind, node),
                _ => return Err(error("E869: (NFA) Unknown operator '\\@<'")),
            },
            other => {
                let other = other.map(String::from).unwrap_or_default();
                return Err(error(format!("E869: (NFA) Unknown operator '\\@{other}'")));
            }
        })
    }

    fn atom(&mut self, nodes: &mut Vec<Node>) -> Result<(), PatternError> {
        let Some(token) = self.take() else {
            return Ok(());
        };
        if !token.magic {
            nodes.push(literal(token.ch));
            return Ok(());
        }
        if let Some((class, negated)) = class_of(token.ch) {
            nodes.push(Node::Class {
                class,
                negated,
                newline: false,
            });
            return Ok(());
        }
        let node = match token.ch {
            '^' => {
                self.at_start = true;
                Node::LineStart
            }
            '$' => Node::LineEnd,
            '<' => Node::WordStart,
            '>' => Node::WordEnd,
            '.' => Node::AnyChar { newline: false },
            'n' => {
                self.at_start = true;
                self.after_break = true;
                Node::Newline
            }
            '_' => self.underscore()?,
            '(' => {
                if self.groups == MAX_GROUPS {
                    return Err(error("E872: (NFA regexp) Too many '('"));
                }
                self.groups += 1;
                let index = self.groups;
                let body = self.group_body("E54: Unmatched ", "(")?;
                self.closed[index] = true;
                Node::Group {
                    index: Some(index),
                    body,
                }
            }
            '[' => match self.collection(false)? {
                Some(node) => node,
                None => Node::Literal('['),
            },
            '~' => {
                let text = self
                    .last_substitute
                    .ok_or_else(|| error("E33: No previous substitute regular expression"))?;
                nodes.extend(text.chars().map(literal));
                return Ok(());
            }
            '1'..='9' => {
                let index = token.ch as usize - '0' as usize;
                if !self.closed[index] {
                    return Err(error("E65: Illegal back reference"));
                }
                Node::BackRef(index)
            }
            'z' => match self.take_char() {
                Some('s') => Node::MatchStart,
                Some('e') => Node::MatchEnd,
                Some('(') => return Err(error("E66: \\z( not allowed here")),
                Some('1'..='9') => return Err(error("E67: \\z1 - \\z9 not allowed here")),
                other => {
                    let other = other.map(String::from).unwrap_or_default();
                    return Err(error(format!("E867: (NFA) Unknown operator '\\z{other}'")));
                }
            },
            '%' => self.percent()?,
            '*' | '+' | '=' | '?' | '{' | '@' => {
                return Err(error(format!("E866: (NFA regexp) Misplaced {}", token.ch)));
            }
            other => Node::Literal(other),
        };
        nodes.push(node);
        Ok(())
    }

    fn group_body(&mut self, message: &str, open: &str) -> Result<Box<Alternatives>, PatternError> {
        let very = self.magic == Magic::Very;
        self.at_start = true;
        let body = self.alternatives()?;
        match self.peek().filter(|token| token.is(')')) {
            Some(token) => self.bump(token),
            None => {
                let slash = if very { "" } else { "\\" };
                return Err(error(format!("{message}{slash}{open}")));
            }
        }
        Ok(Box::new(body))
    }

    fn underscore(&mut self) -> Result<Node, PatternError> {
        let Some(ch) = self.take_char() else {
            return Err(error("E865: (NFA) Regexp end encountered prematurely"));
        };
        if let Some((class, negated)) = class_of(ch) {
            return Ok(Node::Class {
                class,
                negated,
                newline: true,
            });
        }
        Ok(match ch {
            '^' => {
                self.at_start = true;
                Node::LineStart
            }
            '$' => Node::LineEnd,
            '.' => Node::AnyChar { newline: true },
            '[' => match self.collection(true)? {
                Some(node) => node,
                None => Node::Literal('['),
            },
            other => {
                return Err(error(format!(
                    "E877: (NFA regexp) Invalid character class: {}",
                    other as u32
                )));
            }
        })
    }

    /// What follows `\%`.
    fn percent(&mut self) -> Result<Node, PatternError> {
        let very = self.magic == Magic::Very;
        let Some(ch) = self.chars.get(self.pos).copied() else {
            return Err(error("E867: (NFA) Unknown operator '\\%'"));
        };
        if ch.is_ascii_digit() || matches!(ch, '<' | '>' | '.' | '\'') {
            return self.position();
        }
        let Some(token) = self.take() else {
            return Err(error("E867: (NFA) Unknown operator '\\%'"));
        };
        Ok(match token.ch {
            '(' => Node::Group {
                index: None,
                body: self.group_body("E53: Unmatched ", "%(")?,
            },
            '[' => self.optional(very)?,
            '^' => Node::FileStart,
            '$' => Node::FileEnd,
            'V' => Node::Position(Position::Visual),
            '#' => Node::Position(Position::Cursor),
            'C' => Node::Composing,
            'd' => self.code_point(10, usize::MAX)?,
            'o' => self.code_point(8, 4)?,
            'x' => self.code_point(16, 2)?,
            'u' => self.code_point(16, 4)?,
            'U' => self.code_point(16, 8)?,
            other => return Err(error(format!("E867: (NFA) Unknown operator '\\%{other}'"))),
        })
    }

    fn digits(&mut self, radix: u32, max: usize) -> Option<char> {
        let mut value: u32 = 0;
        let mut length = 0;
        while length < max
            && let Some(digit) = self.chars.get(self.pos).and_then(|ch| ch.to_digit(radix))
        {
            value = value.saturating_mul(radix).saturating_add(digit);
            self.pos += 1;
            length += 1;
        }
        if length == 0 {
            return None;
        }
        char::from_u32(value)
    }

    fn code_point(&mut self, radix: u32, max: usize) -> Result<Node, PatternError> {
        self.digits(radix, max)
            .map(literal)
            .ok_or_else(|| error("E678: Invalid character after \\%[dxouU]"))
    }

    fn position(&mut self) -> Result<Node, PatternError> {
        let relation = match self.chars.get(self.pos) {
            Some('<') => Relation::Before,
            Some('>') => Relation::After,
            _ => Relation::At,
        };
        self.pos += usize::from(relation != Relation::At);
        let unknown = || error("E867: (NFA) Unknown operator '\\%'");
        if self.chars.get(self.pos) == Some(&'\'') {
            let mark = *self.chars.get(self.pos + 1).ok_or_else(unknown)?;
            self.pos += 2;
            return Ok(Node::Position(Position::Mark(relation, mark)));
        }
        let current = self.chars.get(self.pos) == Some(&'.');
        self.pos += usize::from(current);
        let number = if current {
            None
        } else {
            Some(self.number().ok_or_else(unknown)? as usize)
        };
        let kind = self.chars.get(self.pos).copied();
        self.pos += 1;
        Ok(Node::Position(match kind {
            Some('l') => Position::Line(relation, number),
            Some('c') => Position::Column(relation, number),
            Some('v') => Position::ScreenColumn(relation, number),
            _ => return Err(unknown()),
        }))
    }

    fn optional(&mut self, very: bool) -> Result<Node, PatternError> {
        let slash = if very { "" } else { "\\" };
        let mut atoms = Vec::new();
        loop {
            let Some(token) = self.peek() else {
                return Err(error(format!("E69: Missing ] after {slash}%[")));
            };
            if token.ch == ']' && !token.magic {
                self.bump(token);
                break;
            }
            if is_multi(token) {
                return Err(error(format!("E866: (NFA regexp) Misplaced {}", token.ch)));
            }
            self.atom(&mut atoms)?;
        }
        if atoms.is_empty() {
            return Err(error(format!("E70: Empty {slash}%[]")));
        }
        Ok(Node::Optional(atoms))
    }

    /// The collection after `[`, or `None` when it is never closed.
    fn collection(&mut self, newline: bool) -> Result<Option<Node>, PatternError> {
        let start = self.pos;
        let end = skip_collection(&self.chars, start);
        if self.chars.get(end) != Some(&']') {
            return Ok(None);
        }
        let mut at = start;
        let negated = self.chars[at] == '^';
        at += usize::from(negated);
        let mut newline = newline;
        let mut items = Vec::new();
        let mut first = true;
        while at < end {
            if self.chars[at] == '['
                && let Some((item, length)) = bracket_item(&self.chars[at..end])
            {
                items.push(item);
                at += length;
                first = false;
                continue;
            }
            // A `-` that is neither first nor last makes a range.
            if self.chars[at] == '-' && !first && at + 1 < end {
                let low = match items.last() {
                    Some(Item::Char(low)) => Some(*low),
                    _ => None,
                };
                if let Some(low) = low {
                    let (high, length) = collection_char(&self.chars[at + 1..end]);
                    let high = high.unwrap_or('\n');
                    if high < low {
                        return Err(error("E944: Reverse range in character class"));
                    }
                    items.pop();
                    items.push(Item::Range(low, high));
                    at += 1 + length;
                    continue;
                }
            }
            let (ch, length) = collection_char(&self.chars[at..end]);
            match ch {
                Some(ch) => items.push(Item::Char(ch)),
                None => newline = true,
            }
            at += length;
            first = false;
        }
        self.pos = end + 1;
        Ok(Some(Node::Collection(Collection {
            negated,
            newline,
            items,
        })))
    }
}

fn is_multi(token: Token) -> bool {
    token.magic && matches!(token.ch, '*' | '+' | '=' | '?' | '@' | '{')
}

/// A literal line break is the same as `\n`.
fn literal(ch: char) -> Node {
    if ch == '\n' {
        Node::Newline
    } else {
        Node::Literal(ch)
    }
}

fn class_of(ch: char) -> Option<(Class, bool)> {
    Some(match ch {
        'i' => (Class::Ident, false),
        'I' => (Class::IdentNoDigit, false),
        'k' => (Class::Keyword, false),
        'K' => (Class::KeywordNoDigit, false),
        'f' => (Class::FileName, false),
        'F' => (Class::FileNameNoDigit, false),
        'p' => (Class::Printable, false),
        'P' => (Class::PrintableNoDigit, false),
        's' => (Class::Space, false),
        'S' => (Class::Space, true),
        'd' => (Class::Digit, false),
        'D' => (Class::Digit, true),
        'x' => (Class::Hex, false),
        'X' => (Class::Hex, true),
        'o' => (Class::Octal, false),
        'O' => (Class::Octal, true),
        'w' => (Class::Word, false),
        'W' => (Class::Word, true),
        'h' => (Class::Head, false),
        'H' => (Class::Head, true),
        'a' => (Class::Alpha, false),
        'A' => (Class::Alpha, true),
        'l' => (Class::Lower, false),
        'L' => (Class::Lower, true),
        'u' => (Class::Upper, false),
        'U' => (Class::Upper, true),
        _ => return None,
    })
}

/// Where the collection starting after `[` ends: at its `]`, or at the end of
/// the pattern when it is not one.
pub(super) fn skip_collection(chars: &[char], mut at: usize) -> usize {
    at += usize::from(chars.get(at) == Some(&'^'));
    at += usize::from(matches!(chars.get(at), Some(']' | '-')));
    while let Some(&ch) = chars.get(at) {
        match ch {
            ']' => break,
            '-' => {
                at += 1;
                if !matches!(chars.get(at), Some(']') | None) {
                    at += 1;
                }
            }
            '\\' if chars
                .get(at + 1)
                .is_some_and(|next| "]^-n\\rtebdoxuU".contains(*next)) =>
            {
                at += 2;
            }
            '[' => match bracket_item(&chars[at..]) {
                Some((_, length)) => at += length,
                None => at += 1,
            },
            _ => at += 1,
        }
    }
    at.min(chars.len())
}

/// `[:alpha:]`, `[=a=]` or `[.a.]` at the start of `chars`, and its length.
fn bracket_item(chars: &[char]) -> Option<(Item, usize)> {
    let marker = *chars.get(1)?;
    match marker {
        '=' | '.' => (chars.get(3) == Some(&marker) && chars.get(4) == Some(&']'))
            .then(|| (Item::Char(chars[2]), 5)),
        ':' => {
            let close = chars.iter().skip(2).position(|ch| *ch == ':')? + 2;
            if chars.get(close + 1) != Some(&']') {
                return None;
            }
            let name: String = chars[2..close].iter().collect();
            let posix = match name.as_str() {
                "alnum" => Posix::Alnum,
                "alpha" => Posix::Alpha,
                "blank" => Posix::Blank,
                "cntrl" => Posix::Cntrl,
                "digit" => Posix::Digit,
                "graph" => Posix::Graph,
                "lower" => Posix::Lower,
                "print" => Posix::Print,
                "punct" => Posix::Punct,
                "space" => Posix::Space,
                "upper" => Posix::Upper,
                "xdigit" => Posix::XDigit,
                "return" => Posix::Return,
                "tab" => Posix::Tab,
                "escape" => Posix::Escape,
                "backspace" => Posix::Backspace,
                "ident" => Posix::Ident,
                "keyword" => Posix::Keyword,
                "fname" => Posix::FileName,
                _ => return None,
            };
            Some((Item::Posix(posix), close + 2))
        }
        _ => None,
    }
}

/// The character at the start of a collection and how much of it was read.
/// `None` is `\n`.
fn collection_char(chars: &[char]) -> (Option<char>, usize) {
    if chars[0] != '\\' {
        return (Some(chars[0]), 1);
    }
    let code = |radix: u32, max: usize| {
        let digits: String = chars
            .iter()
            .skip(2)
            .take(max)
            .take_while(|ch| ch.is_digit(radix))
            .collect();
        u32::from_str_radix(&digits, radix)
            .ok()
            .and_then(char::from_u32)
            .map(|ch| (Some(ch), 2 + digits.len()))
    };
    let decoded = match chars.get(1) {
        Some(&next @ (']' | '^' | '-' | '\\')) => Some((Some(next), 2)),
        Some('n') => Some((None, 2)),
        Some('r') => Some((Some('\r'), 2)),
        Some('t') => Some((Some('\t'), 2)),
        Some('e') => Some((Some('\u{1b}'), 2)),
        Some('b') => Some((Some('\u{8}'), 2)),
        Some('d') => code(10, 10),
        Some('o') => code(8, 4),
        Some('x') => code(16, 2),
        Some('u') => code(16, 4),
        Some('U') => code(16, 8),
        _ => None,
    };
    decoded.unwrap_or((Some('\\'), 1))
}
