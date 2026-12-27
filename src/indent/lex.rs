//! Splits the lines of a buffer into the tokens `=` looks at, knowing where
//! strings and comments are.

use super::dialect::Dialect;
use super::tags::TagHints;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bracket {
    Paren,
    Square,
    Brace,
    /// Type arguments spread over lines.
    Angle,
    /// A tag and what it holds.
    Tag,
    /// `<script>` or `<style>`, which hold code.
    CodeTag,
    /// PHP's `if (a):` up to `endif`.
    Alternative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind<'a> {
    Open(Bracket),
    Close(Bracket),
    /// The `>` that ends an opening tag.
    TagEnd,
    Word(&'a str),
    Punct(char),
    /// A string, character or regular expression.
    Literal,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Token<'a> {
    pub(super) kind: Kind<'a>,
    /// Byte offset in the line.
    pub(super) at: usize,
}

/// What the first character of a line belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Start {
    Code,
    /// A string, heredoc or other text whose blanks count.
    Literal,
    /// A block comment opened on an earlier line.
    Comment(usize),
}

pub(super) struct Lexed<'a> {
    pub(super) start: Start,
    pub(super) tokens: Vec<Token<'a>>,
    /// The line has a comment.
    pub(super) commented: bool,
}

enum State {
    Code,
    Comment {
        opened_on: usize,
        depth: usize,
    },
    Quoted {
        end: String,
        escapes: bool,
    },
    Template,
    Heredoc(String),
    /// Outside `<?php ... ?>`.
    Markup,
}

pub(super) struct Lexer {
    /// `None` when no language is known.
    dialect: Option<Dialect>,
    state: State,
    /// The braces open inside each `${` of a template string.
    interpolations: Vec<usize>,
    /// The last line with `*/`, needed where a lone `/*` may be plain text.
    last_comment_end: Option<usize>,
    /// Whether a `/` met next would start a regular expression.
    expression_expected: bool,
}

struct Line<'a> {
    number: usize,
    text: &'a str,
    at: usize,
    lexed: Lexed<'a>,
}

impl<'a> Line<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn push(&mut self, kind: Kind<'a>) {
        self.lexed.tokens.push(Token { kind, at: self.at });
    }

    fn skip_char(&mut self) {
        self.at += self.rest().chars().next().map_or(1, char::len_utf8);
    }
}

/// The bytes up to and past `end`, skipping what a backslash escapes.
fn past_end(text: &str, end: &str, escapes: bool) -> Option<usize> {
    let mut chars = text.char_indices();
    while let Some((at, ch)) = chars.next() {
        if escapes && ch == '\\' {
            chars.next();
        } else if text[at..].starts_with(end) {
            return Some(at + end.len());
        }
    }
    None
}

fn is_word(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || ch == '$'
}

impl Lexer {
    pub(super) fn new(dialect: Option<Dialect>, lines: &[String]) -> Self {
        let outside_php =
            dialect == Some(Dialect::Php) && lines.iter().any(|line| line.contains("<?"));
        Self {
            dialect,
            state: if outside_php {
                State::Markup
            } else {
                State::Code
            },
            interpolations: Vec::new(),
            last_comment_end: lines.iter().rposition(|line| line.contains("*/")),
            expression_expected: true,
        }
    }

    pub(super) fn lex<'a>(
        &mut self,
        number: usize,
        text: &'a str,
        hints: Option<&TagHints>,
    ) -> Lexed<'a> {
        let start = match self.state {
            State::Code => Start::Code,
            State::Comment { opened_on, .. } => Start::Comment(opened_on),
            State::Quoted { .. } | State::Template | State::Heredoc(_) | State::Markup => {
                Start::Literal
            }
        };
        let mut line = Line {
            number,
            text,
            at: 0,
            lexed: Lexed {
                start,
                tokens: Vec::new(),
                commented: false,
            },
        };
        let hints = hints.map(|hints| (hints, hints.line(number)));
        if let Some(start) = hints.and_then(|(_, line)| line.and_then(|line| line.start)) {
            line.lexed.start = start;
        }
        let markup_only = hints.is_some_and(|(hints, _)| hints.markup_only);
        let spans = hints.and_then(|(_, line)| line);

        while line.at < text.len() {
            if let Some(span) = spans.and_then(|spans| spans.span_at(line.at)) {
                if let Some(kind) = span.kind {
                    line.push(kind);
                    self.expression_expected = false;
                }
                line.at = span.to;
                continue;
            }
            if markup_only && !spans.is_some_and(|spans| spans.has_code_at(line.at)) {
                line.skip_char();
                continue;
            }
            match &self.state {
                State::Code => self.code(&mut line),
                State::Comment { .. } => self.comment(&mut line),
                State::Quoted { end, escapes } => {
                    line.lexed.commented = false;
                    match past_end(line.rest(), end, *escapes) {
                        Some(length) => {
                            line.at += length;
                            self.state = State::Code;
                        }
                        None => line.at = text.len(),
                    }
                }
                State::Template => self.template(&mut line),
                State::Heredoc(terminator) => {
                    let body = text.trim_start();
                    let closes = body
                        .strip_prefix(terminator.as_str())
                        .is_some_and(|after| !after.starts_with(is_word));
                    if closes {
                        line.at = text.len() - body.len() + terminator.len();
                        self.state = State::Code;
                    } else {
                        line.at = text.len();
                    }
                }
                State::Markup => match line.rest().find("<?") {
                    Some(open) => {
                        line.at += open + 2;
                        for tag in ["php", "="] {
                            if line.rest().starts_with(tag) {
                                line.at += tag.len();
                            }
                        }
                        self.state = State::Code;
                    }
                    None => line.at = text.len(),
                },
            }
        }
        if self.dialect == Some(Dialect::Php) {
            open_alternative_blocks(&mut line.lexed.tokens);
        }
        line.lexed
    }

    fn comment(&mut self, line: &mut Line) {
        line.lexed.commented = true;
        let State::Comment { depth, .. } = &mut self.state else {
            return;
        };
        let nests = matches!(self.dialect, Some(Dialect::Rust | Dialect::Swift));
        if line.rest().starts_with("*/") {
            line.at += 2;
            *depth -= 1;
            if *depth == 0 {
                self.state = State::Code;
            }
        } else if nests && line.rest().starts_with("/*") {
            line.at += 2;
            *depth += 1;
        } else {
            line.skip_char();
        }
    }

    fn template(&mut self, line: &mut Line) {
        let rest = line.rest();
        if rest.starts_with('\\') {
            line.at += 1;
            line.skip_char();
        } else if rest.starts_with('`') {
            line.at += 1;
            self.state = State::Code;
            self.expression_expected = false;
        } else if rest.starts_with("${") {
            line.at += 2;
            self.interpolations.push(0);
            self.state = State::Code;
            self.expression_expected = true;
        } else {
            line.skip_char();
        }
    }

    fn code<'a>(&mut self, line: &mut Line<'a>) {
        let rest = line.rest();
        let Some(ch) = rest.chars().next() else {
            return;
        };
        if ch.is_whitespace() {
            line.skip_char();
        } else if self.starts_line_comment(rest) {
            line.lexed.commented = true;
            line.at = line.text.len();
        } else if rest.starts_with("/*") && self.opens_block_comment(line.number, rest) {
            line.lexed.commented = true;
            line.at += 2;
            self.state = State::Comment {
                opened_on: line.number,
                depth: 1,
            };
        } else if self.dialect == Some(Dialect::Php) && rest.starts_with("?>") {
            line.push(Kind::Punct(';'));
            line.at += 2;
            self.state = State::Markup;
        } else if self.string(line, ch) {
            self.expression_expected = false;
        } else if is_word(ch) {
            self.word(line);
        } else {
            self.punctuation(line, ch);
        }
    }

    fn starts_line_comment(&self, rest: &str) -> bool {
        match self.dialect {
            Some(Dialect::Css) => false,
            Some(Dialect::Toml) => rest.starts_with('#'),
            Some(Dialect::Php) => {
                rest.starts_with("//") || (rest.starts_with('#') && !rest.starts_with("#["))
            }
            _ => rest.starts_with("//"),
        }
    }

    fn opens_block_comment(&self, number: usize, rest: &str) -> bool {
        match self.dialect {
            Some(Dialect::Toml) => false,
            Some(_) => true,
            None => {
                rest[2..].contains("*/") || self.last_comment_end.is_some_and(|last| last > number)
            }
        }
    }

    /// Lex a string or character literal starting here, if one does.
    fn string(&mut self, line: &mut Line, ch: char) -> bool {
        let rest = line.rest();
        let dialect = self.dialect;
        if ch == '`' {
            match dialect {
                Some(Dialect::JavaScript | Dialect::TypeScript | Dialect::Tsx | Dialect::Html) => {
                    line.push(Kind::Literal);
                    line.at += 1;
                    self.state = State::Template;
                    return true;
                }
                Some(Dialect::Go) => {
                    self.quoted(line, 1, "`".into(), false);
                    return true;
                }
                _ => return false,
            }
        }
        let triple = match ch {
            '"' => {
                matches!(dialect, Some(Dialect::Swift | Dialect::Toml | Dialect::C))
                    && rest.starts_with("\"\"\"")
            }
            '\'' => dialect == Some(Dialect::Toml) && rest.starts_with("'''"),
            _ => false,
        };
        if triple {
            self.quoted(line, 3, rest[..3].into(), ch == '"');
            return true;
        }
        if dialect == Some(Dialect::Php) && rest.starts_with("<<<") {
            let name = rest[3..].trim_start().trim_start_matches(['"', '\'']);
            let terminator: String = name.chars().take_while(|ch| is_word(*ch)).collect();
            if !terminator.is_empty() {
                line.push(Kind::Literal);
                line.at = line.text.len();
                self.state = State::Heredoc(terminator);
                return true;
            }
        }
        if dialect == Some(Dialect::Swift) && rest.starts_with('#') {
            let hashes = rest.len() - rest.trim_start_matches('#').len();
            let quotes = if rest[hashes..].starts_with("\"\"\"") {
                3
            } else {
                1
            };
            if rest[hashes..].starts_with('"') {
                let end = "\"".repeat(quotes) + &rest[..hashes];
                self.quoted(line, hashes + quotes, end, false);
                return true;
            }
        }
        if ch != '"' && ch != '\'' {
            return false;
        }
        if ch == '\'' && dialect == Some(Dialect::Rust) && !is_character_literal(rest) {
            return false;
        }
        let spans_lines = match dialect {
            Some(Dialect::Rust) => ch == '"',
            Some(Dialect::Php) => true,
            _ => false,
        };
        let escapes = !(ch == '\'' && dialect == Some(Dialect::Toml));
        let end = ch.to_string();
        let closed = past_end(&rest[1..], &end, escapes).is_some();
        if closed || spans_lines || (dialect.is_some() && rest.ends_with('\\')) {
            self.quoted(line, 1, end, escapes);
            return true;
        }
        false
    }

    /// A literal that opens with `opening` bytes and ends at `end`.
    fn quoted(&mut self, line: &mut Line, opening: usize, end: String, escapes: bool) {
        line.push(Kind::Literal);
        line.at += opening;
        match past_end(line.rest(), &end, escapes) {
            Some(length) => line.at += length,
            None => {
                line.at = line.text.len();
                self.state = State::Quoted { end, escapes };
            }
        }
    }

    fn word<'a>(&mut self, line: &mut Line<'a>) {
        let rest = line.rest();
        let number = rest.starts_with(|ch: char| ch.is_ascii_digit());
        let mut length = rest.len();
        for (at, ch) in rest.char_indices() {
            let separator = number
                && ch == '\''
                && rest[at + 1..].starts_with(|ch: char| ch.is_ascii_alphanumeric());
            if !is_word(ch) && !separator {
                length = at;
                break;
            }
        }
        let word = &rest[..length];
        let after = &rest[length..];
        if self.dialect == Some(Dialect::Rust)
            && matches!(word, "r" | "br" | "cr")
            && after.trim_start_matches('#').starts_with('"')
        {
            let hashes = after.len() - after.trim_start_matches('#').len();
            let end = "\"".to_string() + &after[..hashes];
            self.quoted(line, length + hashes + 1, end, false);
            self.expression_expected = false;
            return;
        }
        if self.dialect == Some(Dialect::C)
            && matches!(word, "R" | "u8R" | "uR" | "UR" | "LR")
            && after.starts_with('"')
        {
            if let Some(open) = after.find('(') {
                let end = ")".to_string() + &after[1..open] + "\"";
                self.quoted(line, length + open + 1, end, false);
                self.expression_expected = false;
                return;
            }
        }
        line.push(Kind::Word(word));
        line.at += length;
        self.expression_expected = matches!(
            word,
            "return" | "typeof" | "case" | "delete" | "throw" | "in" | "of" | "yield" | "await"
        );
    }

    fn punctuation(&mut self, line: &mut Line, ch: char) {
        let rest = line.rest();
        if ch == '/'
            && self.expression_expected
            && matches!(
                self.dialect,
                Some(Dialect::JavaScript | Dialect::TypeScript | Dialect::Tsx | Dialect::Html)
            )
        {
            if let Some(length) = regular_expression_length(rest) {
                line.push(Kind::Literal);
                line.at += length;
                self.expression_expected = false;
                return;
            }
        }
        let type_arguments = self.dialect.is_some_and(Dialect::has_type_arguments);
        let kind = match ch {
            '(' => Kind::Open(Bracket::Paren),
            '[' => Kind::Open(Bracket::Square),
            '{' => {
                if let Some(depth) = self.interpolations.last_mut() {
                    *depth += 1;
                }
                Kind::Open(Bracket::Brace)
            }
            ')' => Kind::Close(Bracket::Paren),
            ']' => Kind::Close(Bracket::Square),
            '}' => match self.interpolations.last_mut() {
                Some(0) => {
                    self.interpolations.pop();
                    self.state = State::Template;
                    line.at += 1;
                    return;
                }
                Some(depth) => {
                    *depth -= 1;
                    Kind::Close(Bracket::Brace)
                }
                None => Kind::Close(Bracket::Brace),
            },
            '<' if type_arguments && opens_type_arguments(line.text, line.at) => {
                Kind::Open(Bracket::Angle)
            }
            '>' if type_arguments && line.lexed.tokens.is_empty() => Kind::Close(Bracket::Angle),
            _ => Kind::Punct(ch),
        };
        self.expression_expected = !matches!(kind, Kind::Close(_));
        line.push(kind);
        line.skip_char();
    }
}

/// Whether the `'` starting `rest` opens a character, not a lifetime.
fn is_character_literal(rest: &str) -> bool {
    let mut chars = rest.chars().skip(1);
    matches!(chars.next(), Some('\\')) || chars.next() == Some('\'')
}

/// `name<` with nothing but blanks or a comment behind it.
fn opens_type_arguments(text: &str, at: usize) -> bool {
    let after = text[at + 1..].trim_start();
    (after.is_empty() || after.starts_with("//"))
        && text[..at].ends_with(|ch: char| is_word(ch) || ch == ':')
}

/// The length of the regular expression starting `rest`, if it ends there.
fn regular_expression_length(rest: &str) -> Option<usize> {
    let mut class = false;
    let mut chars = rest.char_indices().skip(1);
    while let Some((at, ch)) = chars.next() {
        match ch {
            '\\' => {
                chars.next();
            }
            '[' => class = true,
            ']' => class = false,
            '/' if !class => return Some(at + 1),
            _ => {}
        }
    }
    None
}

/// Mark `if (a):`, `else:` and `endif` as the brackets they are.
fn open_alternative_blocks(tokens: &mut Vec<Token>) {
    let word = |token: &Token| match token.kind {
        Kind::Word(word) => Some(word.to_ascii_lowercase()),
        _ => None,
    };
    let Some(first) = tokens.first().and_then(word) else {
        return;
    };
    let ends_block = matches!(
        first.as_str(),
        "endif" | "endforeach" | "endwhile" | "endfor" | "endswitch" | "else" | "elseif"
    );
    let opens_block = matches!(
        first.as_str(),
        "if" | "foreach" | "while" | "for" | "switch" | "else" | "elseif"
    );
    let colon = tokens
        .iter()
        .rposition(|token| token.kind == Kind::Punct(':'))
        .filter(|at| {
            tokens[at + 1..]
                .iter()
                .all(|token| token.kind == Kind::Punct(';'))
        });
    if ends_block && (colon.is_some() || first.starts_with("end")) {
        let at = tokens[0].at;
        tokens.insert(
            0,
            Token {
                kind: Kind::Close(Bracket::Alternative),
                at,
            },
        );
    }
    if opens_block && colon.is_some() {
        if let Some(last) = tokens.last_mut() {
            last.kind = Kind::Open(Bracket::Alternative);
        }
    }
}
