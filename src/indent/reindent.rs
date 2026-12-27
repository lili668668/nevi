//! The indent `=` gives each line. A line inside a bracket stands one level in
//! from the line that opened it, a closing bracket in line with that one, and
//! a line carrying on a statement keeps its distance from where the statement
//! starts.

use super::dialect::{Dialect, Indenting};
use super::indent_width;
use super::lex::{Bracket, Kind, Lexed, Lexer, Start, Token};
use super::tags::TagHints;
use crate::screen_column::advance_column;

#[derive(Debug, Clone, Copy)]
struct Statement {
    /// The line it starts on.
    start: usize,
    /// `if`, `for` and the like, whose block stands by where they start.
    control: bool,
    /// An attribute or annotation, complete at the end of its line.
    annotation: bool,
    /// `extern "C"`, whose block is not indented.
    foreign: bool,
    keeps_commas: bool,
    /// Starts with `case` or `default`.
    case: bool,
    /// Has had `where` on a line of its own, whose bounds stand a level in.
    bounds: bool,
    open: bool,
    /// How far in the last line that carried it on stands.
    carried: Option<usize>,
}

impl Statement {
    fn starting(line: usize, tokens: &[Token]) -> Self {
        let head = tokens
            .iter()
            .map(|token| token.kind)
            .find(|kind| *kind != Kind::Close(Bracket::Brace));
        let word = match head {
            Some(Kind::Word(word)) => word,
            _ => "",
        };
        let control = matches!(
            word,
            "if" | "else" | "while" | "for" | "switch" | "guard" | "foreach" | "elseif"
        );
        Self {
            start: line,
            control,
            annotation: matches!(head, Some(Kind::Punct('#' | '@'))),
            foreign: word == "extern",
            keeps_commas: control || matches!(word, "let" | "var" | "const" | "return" | "case"),
            case: matches!(word, "case" | "default"),
            bounds: false,
            open: true,
            carried: None,
        }
    }
}

/// The lines `if`, `else` and the like without braces start on, innermost last.
type Headers = Vec<usize>;

#[derive(Default)]
struct Frame {
    /// `None` for the text outside every bracket.
    bracket: Option<Bracket>,
    opened_on: usize,
    /// The line the content is indented from.
    base: usize,
    /// The column of what follows the opener on its own line; a byte offset
    /// until that line has been read.
    hanging: Option<usize>,
    statement: Option<Statement>,
    /// In the block of a `switch`.
    switch: bool,
    /// How far in the lines under the last label stand.
    under_label: Option<usize>,
    switch_ahead: bool,
    /// The parentheses of `if`, `for` or `while`.
    condition: bool,
    foreign: bool,
    bodies: Headers,
    /// Each `if` an `else` may still answer, with the headers around it.
    ifs: Vec<(usize, Headers)>,
    dos: Vec<(usize, Headers)>,
}

/// What a line starts with decides how it is placed.
struct Parsed<'a, 'b> {
    line: usize,
    text: &'a str,
    lexed: &'b Lexed<'a>,
}

impl Parsed<'_, '_> {
    fn first(&self) -> Option<Kind<'_>> {
        self.lexed.tokens.first().map(|token| token.kind)
    }

    /// The first token, if no text comes before it on the line.
    fn leading(&self) -> Option<Kind<'_>> {
        let indent = self.text.len() - self.text.trim_start().len();
        self.lexed
            .tokens
            .first()
            .filter(|token| token.at <= indent)
            .map(|token| token.kind)
    }

    /// The word the line starts with, behind a closing brace if it has one.
    fn keyword(&self) -> Option<&str> {
        let mut kinds = self.lexed.tokens.iter().map(|token| token.kind);
        match kinds.next() {
            Some(Kind::Close(Bracket::Brace)) => match kinds.next() {
                Some(Kind::Word(word)) => Some(word),
                _ => None,
            },
            Some(Kind::Word(word)) => Some(word),
            _ => None,
        }
    }

    fn has_punct(&self, punct: char) -> bool {
        self.lexed
            .tokens
            .iter()
            .any(|token| token.kind == Kind::Punct(punct))
    }

    fn is_comment_only(&self) -> bool {
        self.lexed.tokens.is_empty() && self.lexed.commented
    }

    /// Whether the line has an arrow spelled `first` then `>`.
    fn has_arrow(&self, first: char) -> bool {
        self.lexed.tokens.windows(2).any(|pair| {
            pair[0].kind == Kind::Punct(first)
                && pair[1].kind == Kind::Punct('>')
                && pair[0].at + 1 == pair[1].at
        })
    }

    fn leading_operator(&self, semicolons: bool) -> bool {
        let trimmed = self.text.trim_start();
        match self.first() {
            Some(Kind::Punct(punct)) => {
                let doubled = trimmed.chars().nth(1) == Some(punct);
                match punct {
                    '.' => !doubled,
                    '?' => true,
                    '&' | '|' if doubled => true,
                    ':' | '|' | '=' | '&' | '*' | '/' | '<' | '>' | '^' | '%' => !semicolons,
                    '+' | '-' => !semicolons && !doubled,
                    _ => false,
                }
            }
            Some(Kind::Word(word)) => {
                matches!(word, "extends" | "implements" | "throws" | "instanceof")
            }
            _ => false,
        }
    }

    fn is_case_label(&self) -> bool {
        matches!(self.keyword(), Some("case" | "default"))
    }

    /// C++'s `public:` and its kin.
    fn is_access_label(&self) -> bool {
        matches!(
            self.first(),
            Some(Kind::Word("public" | "private" | "protected" | "signals"))
        ) && self.lexed.tokens.last().map(|token| token.kind) == Some(Kind::Punct(':'))
            && self.lexed.tokens.len() <= 3
    }

    /// The target of a C `goto`.
    fn is_jump_label(&self) -> bool {
        matches!(
            self.lexed.tokens.as_slice(),
            [
                Token {
                    kind: Kind::Word(word),
                    ..
                },
                Token {
                    kind: Kind::Punct(':'),
                    ..
                },
            ] if *word != "default"
        )
    }

    /// Whether the last character leaves the statement to the next line.
    fn ends_with_operator(&self) -> bool {
        let tokens = &self.lexed.tokens;
        let Some(Token {
            kind: Kind::Punct(punct),
            at,
        }) = tokens.last().copied()
        else {
            return false;
        };
        let before = tokens.len().checked_sub(2).and_then(|index| {
            let token = tokens[index];
            match token.kind {
                Kind::Punct(before) if token.at + 1 == at => Some(before),
                _ => None,
            }
        });
        match punct {
            '+' | '-' => before != Some(punct),
            '>' => matches!(before, Some('=' | '-')),
            '=' | '*' | '/' | '%' | '&' | '|' | '^' | '.' | '?' | ':' | '<' => true,
            _ => false,
        }
    }
}

/// The byte offset of what follows the name of the tag at `at`.
fn first_attribute(text: &str, at: usize) -> Option<usize> {
    let after_name = at + text[at..].find(char::is_whitespace)?;
    let attribute = after_name + (text[after_name..].len() - text[after_name..].trim_start().len());
    (attribute < text.len()).then_some(attribute)
}

/// The C preprocessor, whose lines stay where they are.
#[derive(Default)]
struct Preprocessor {
    /// A directive ending in `\`.
    continued: bool,
    /// The brackets open at each `#if` still unanswered.
    branches: Vec<Vec<(Option<Bracket>, usize)>>,
}

struct Engine<'a> {
    dialect: Dialect,
    /// The width of one level, and of a tab.
    tab_width: usize,
    lines: &'a [String],
    old: Vec<usize>,
    new: Vec<usize>,
    frames: Vec<Frame>,
    /// The last code line ended an item of a list or opened one.
    after_separator: bool,
    /// The last code line ended with the `}` of a `{` on that line.
    after_inline_brace: bool,
    after_operator: bool,
}

impl Engine<'_> {
    fn top(&self) -> &Frame {
        self.frames.last().expect("the outermost frame stays")
    }

    fn top_mut(&mut self) -> &mut Frame {
        self.frames.last_mut().expect("the outermost frame stays")
    }

    fn frame_of(&self, bracket: Bracket) -> Option<usize> {
        self.frames
            .iter()
            .rposition(|frame| frame.bracket == Some(bracket))
    }

    fn level(&self) -> usize {
        let top = self.top();
        match top.bracket {
            None => 0,
            Some(_) if top.foreign => self.new[top.base],
            Some(_) => self.new[top.base] + self.tab_width,
        }
    }

    /// Whether the line is a `case` of this block or a C++ access label.
    fn is_block_label(&self, parsed: &Parsed) -> bool {
        let top = self.top();
        (top.switch && parsed.is_case_label())
            || (self.dialect == Dialect::C && top.bracket.is_some() && parsed.is_access_label())
    }

    /// The column of a label: one level into its block, unless the block is
    /// already laid out with its labels in the column of the opener.
    fn label_width(&self, line: usize) -> usize {
        let top = self.top();
        let opener = self.old[top.base];
        let flush = self.dialect.case_is_flush_with_switch()
            || (self.old[line] <= opener
                && self.lines[line + 1..]
                    .iter()
                    .map(|text| text.trim_start())
                    .zip(&self.old[line + 1..])
                    .find(|(text, _)| {
                        !text.is_empty()
                            && !["case ", "default", "public", "private", "protected"]
                                .iter()
                                .any(|label| text.starts_with(label))
                    })
                    .is_some_and(|(text, &width)| {
                        !text.starts_with('}') && width > self.old[line]
                    }));
        self.new[top.base] + if flush { 0 } else { self.tab_width }
    }

    fn is_jump_label(&self, parsed: &Parsed) -> bool {
        matches!(self.dialect, Dialect::C | Dialect::Go) && parsed.is_jump_label()
    }

    fn carries_on(&self, parsed: &Parsed) -> bool {
        let top = self.top();
        let Some(statement) = top.statement else {
            return false;
        };
        if matches!(top.bracket, Some(Bracket::Tag)) {
            return false;
        }
        if statement.open {
            return true;
        }
        let offset = self.old[parsed.line].saturating_sub(self.old[statement.start]);
        let guard = parsed.keyword() == Some("if");
        let alternative = parsed.first() == Some(Kind::Punct('|'));
        if self.dialect == Dialect::Rust
            && ((guard && parsed.has_arrow('='))
                || ((guard || alternative) && self.after_inline_brace && offset > 0))
        {
            return true;
        }
        if !self.after_separator
            && self.dialect.operators_lead_lines()
            && parsed.leading_operator(!self.dialect.newline_ends_statements())
        {
            return true;
        }
        offset > 0 && statement.carried.is_some_and(|carried| offset >= carried)
    }

    /// The indent of a line that starts in code.
    fn width(&self, parsed: &Parsed) -> usize {
        let line = parsed.line;
        match parsed.leading() {
            Some(Kind::Close(bracket)) => {
                if let Some(frame) = self.frame_of(bracket) {
                    return self.new[self.frames[frame].base];
                }
            }
            Some(Kind::TagEnd) => {
                if let Some(frame) = self
                    .frame_of(Bracket::Tag)
                    .max(self.frame_of(Bracket::CodeTag))
                {
                    return self.new[self.frames[frame].base];
                }
            }
            _ => {}
        }
        let top = self.top();
        if top.hanging == Some(self.old[line]) && top.opened_on < line {
            return (self.new[top.opened_on] + self.old[line])
                .saturating_sub(self.old[top.opened_on]);
        }
        if top.bracket == Some(Bracket::Tag) {
            return self.level();
        }
        let double = 2 * self.tab_width;
        if self.dialect == Dialect::C
            && top.bracket == Some(Bracket::Paren)
            && self.old[line].saturating_sub(self.old[top.base]) == double
        {
            return self.new[top.base] + double;
        }
        if self.is_block_label(parsed) {
            return self.label_width(line);
        }
        let mut level = self.level();
        if let Some(under) = top.under_label {
            if parsed.is_comment_only() && self.old[line] + self.tab_width == under {
                return self.old[line];
            }
            level = under;
        }
        if self.is_jump_label(parsed) {
            return self.old[line];
        }
        if parsed.keyword() == Some("else") {
            if let Some((header, _)) = top.ifs.last() {
                return self.new[*header];
            }
        }
        if parsed.keyword() == Some("while") {
            if let Some((header, _)) = top.dos.last() {
                return self.new[*header];
            }
        }
        let opens_block = parsed.first() == Some(Kind::Open(Bracket::Brace));
        if self.carries_on(parsed) {
            if let Some(statement) = top.statement {
                let start = self.new[statement.start];
                let kept = self.old[line].saturating_sub(self.old[statement.start]);
                return if opens_block && !self.after_operator {
                    start
                } else if statement.bounds {
                    start + kept.max(self.tab_width)
                } else {
                    start + kept
                };
            }
        }
        if let Some(header) = top.bodies.last() {
            let body = if opens_block { 0 } else { self.tab_width };
            return self.new[*header] + body;
        }
        level
    }

    /// Note what the line starts before reading its brackets.
    fn begin_line(&mut self, parsed: &Parsed) -> bool {
        let line = parsed.line;
        let keyword = parsed.keyword();
        let answers_if = keyword == Some("else") && !self.top().ifs.is_empty();
        let ends_do = keyword == Some("while") && !self.top().dos.is_empty();
        let closes = matches!(parsed.first(), Some(Kind::Close(_) | Kind::TagEnd) | None);
        let carries_on = !answers_if && !ends_do && self.carries_on(parsed);
        let opens_block = parsed.first() == Some(Kind::Open(Bracket::Brace));
        let braceless = self.dialect.has_braceless_bodies();
        let old = self.old[line];
        let start_of = self
            .top()
            .statement
            .map(|statement| self.old[statement.start]);
        let top = self.top_mut();

        if braceless {
            if answers_if {
                if let Some((_, around)) = top.ifs.pop() {
                    top.bodies = around;
                }
            } else if ends_do {
                if let Some((_, around)) = top.dos.pop() {
                    top.bodies = around;
                }
            } else if !carries_on && !closes && !opens_block && keyword != Some("else") {
                let depth = top.bodies.len();
                top.ifs.retain(|(_, around)| around.len() < depth);
            }
        }
        if carries_on {
            let offset = start_of.map(|start| old.saturating_sub(start));
            if let Some(statement) = &mut top.statement {
                statement.carried = offset;
            }
        } else if !closes || matches!(keyword, Some("else" | "catch" | "finally")) {
            top.statement = Some(Statement::starting(line, &parsed.lexed.tokens));
        }
        if braceless {
            let words = parsed.lexed.tokens.iter().map(|token| token.kind);
            let has_if = words
                .skip_while(|kind| *kind == Kind::Close(Bracket::Brace))
                .take(2)
                .enumerate()
                .any(|(index, kind)| {
                    kind == Kind::Word("if") && (index == 0 || keyword == Some("else"))
                });
            if has_if {
                top.ifs.push((line, top.bodies.clone()));
            }
            if keyword == Some("do") {
                top.dos.push((line, top.bodies.clone()));
            }
        }
        if opens_block {
            top.bodies.pop();
        }
        ends_do
    }

    fn open(&mut self, bracket: Bracket, parsed: &Parsed, index: usize, line_base: usize) {
        let line = parsed.line;
        let tokens = &parsed.lexed.tokens;
        let before = index.checked_sub(1).map(|before| tokens[before].kind);
        let follows_clause = matches!(
            parsed.first(),
            Some(Kind::Word("throws" | "implements" | "extends"))
        );
        let in_c = self.dialect == Dialect::C;
        let top = self.top_mut();
        let mut base = line_base;
        let mut switch = false;
        let mut foreign = false;
        if let Some(statement) = &mut top.statement {
            statement.open = true;
            if bracket == Bracket::Brace {
                if statement.control || follows_clause {
                    base = base.min(statement.start);
                }
                foreign = in_c && statement.foreign && before == Some(Kind::Literal);
            }
        }
        if bracket == Bracket::Brace && top.switch_ahead {
            top.switch_ahead = false;
            switch = true;
        }
        let hanging = match bracket {
            Bracket::Paren | Bracket::Square => tokens.get(index + 1).map(|next| next.at),
            Bracket::Tag => first_attribute(parsed.text, tokens[index].at),
            _ => None,
        };
        let statement = tokens
            .get(index + 1)
            .map(|_| Statement::starting(line, &tokens[index + 1..]));
        self.frames.push(Frame {
            bracket: Some(bracket),
            opened_on: line,
            base,
            hanging,
            statement,
            switch,
            foreign,
            condition: bracket == Bracket::Paren
                && matches!(before, Some(Kind::Word("if" | "for" | "while" | "foreach"))),
            ..Frame::default()
        });
    }

    /// Follow the brackets and words of the line.
    fn read(&mut self, parsed: &Parsed, ends_do: bool) {
        let tokens = &parsed.lexed.tokens;
        let line = parsed.line;
        let label = self.label_line(parsed);
        if let Some(label) = label {
            let under = self.new[label] + self.tab_width;
            self.top_mut().under_label = Some(under);
        }
        let mut line_base = line;
        let mut header = None;
        for (index, token) in tokens.iter().enumerate() {
            match token.kind {
                Kind::Open(bracket) => self.open(bracket, parsed, index, line_base),
                Kind::Close(bracket) => {
                    let Some(at) = self.frame_of(bracket).filter(|at| *at > 0) else {
                        continue;
                    };
                    let frame = &self.frames[at];
                    if frame.opened_on < line {
                        line_base = frame.base;
                    }
                    if frame.condition && index + 1 == tokens.len() && !ends_do {
                        header = Some(frame.opened_on);
                    }
                    self.frames.truncate(at);
                }
                Kind::Word(word) if self.dialect.opens_switch(word) => {
                    self.top_mut().switch_ahead = true;
                }
                Kind::Word("where" | "implements" | "extends") => {
                    if let Some(statement) = &mut self.top_mut().statement {
                        statement.keeps_commas = true;
                    }
                }
                _ => {}
            }
        }
        if self.dialect == Dialect::Rust && parsed.text.trim() == "where" {
            if let Some(statement) = &mut self.top_mut().statement {
                statement.bounds = true;
            }
        }
        for frame in &mut self.frames {
            if frame.opened_on == line {
                frame.hanging = frame.hanging.map(|at| {
                    parsed.text[..at]
                        .chars()
                        .fold(0, |column, ch| advance_column(column, ch, self.tab_width))
                });
            }
        }
        self.end_line(parsed, label.is_some(), header);
    }

    /// The line a label ending here started on.
    fn label_line(&self, parsed: &Parsed) -> Option<usize> {
        let top = self.top();
        let ends_wrapped_case = top.switch
            && parsed.lexed.tokens.last().map(|token| token.kind) == Some(Kind::Punct(':'));
        let wrapped = top
            .statement
            .filter(|statement| statement.case && statement.open && ends_wrapped_case)
            .map(|statement| statement.start);
        let here = self.is_block_label(parsed) && parsed.has_punct(':') && !parsed.has_arrow('-');
        here.then_some(parsed.line).or(wrapped)
    }

    fn end_line(&mut self, parsed: &Parsed, ends_label: bool, header: Option<usize>) {
        let Some(last) = parsed.lexed.tokens.last().map(|token| token.kind) else {
            return;
        };
        let operator = parsed.ends_with_operator();
        self.after_operator = operator;
        self.after_inline_brace = last == Kind::Close(Bracket::Brace)
            && parsed
                .lexed
                .tokens
                .iter()
                .fold(0isize, |open, token| match token.kind {
                    Kind::Open(Bracket::Brace) => open + 1,
                    Kind::Close(Bracket::Brace) => open - 1,
                    _ => open,
                })
                == 0;
        self.after_separator =
            matches!(last, Kind::Punct(';' | ',') | Kind::Open(_) | Kind::TagEnd);
        if matches!(last, Kind::Open(_)) {
            return;
        }
        let label = ends_label || self.is_jump_label(parsed);
        let newline_ends = self.dialect.newline_ends_statements();
        let header = header
            .or(matches!(last, Kind::Word("else" | "do")).then_some(parsed.line))
            .filter(|_| self.dialect.has_braceless_bodies());
        let top = self.top_mut();
        let Some(statement) = &mut top.statement else {
            return;
        };
        if let Some(header) = header {
            statement.open = false;
            top.bodies.push(header);
            return;
        }
        let completes = label
            || match last {
                Kind::Punct(';') => true,
                Kind::Punct(',') => !statement.keeps_commas,
                Kind::Close(Bracket::Brace | Bracket::Alternative) | Kind::TagEnd => true,
                Kind::Close(_) | Kind::Word(_) if statement.annotation => true,
                _ => !operator && newline_ends,
            };
        statement.open = !completes;
        if completes {
            statement.carried = statement.carried.filter(|_| last == Kind::Punct(','));
            top.bodies.clear();
            top.switch_ahead = false;
        }
    }

    /// Whether the line belongs to the preprocessor.
    fn preprocess(&mut self, text: &str, preprocessor: &mut Preprocessor) -> bool {
        let directive = text.trim_start().strip_prefix('#').map(str::trim_start);
        let conditional = directive.filter(|directive| {
            ["if", "el", "endif"]
                .iter()
                .any(|start| directive.starts_with(start))
        });
        let is_directive = match self.dialect {
            Dialect::C => directive.is_some() || preprocessor.continued,
            Dialect::Swift => conditional.is_some(),
            _ => false,
        };
        if !is_directive {
            return false;
        }
        preprocessor.continued = text.ends_with('\\');
        let Some(conditional) = conditional else {
            return true;
        };
        if conditional.starts_with("if") {
            preprocessor.branches.push(
                self.frames
                    .iter()
                    .map(|frame| (frame.bracket, frame.base))
                    .collect(),
            );
        } else if conditional.starts_with("endif") {
            preprocessor.branches.pop();
        } else if let Some(open) = preprocessor.branches.last() {
            self.frames.truncate(open.len());
            for &(bracket, base) in &open[self.frames.len()..] {
                self.frames.push(Frame {
                    bracket,
                    base,
                    opened_on: base,
                    ..Frame::default()
                });
            }
        }
        true
    }
}

/// The indent of every line `first..=last` that `=` changes, in columns.
pub(crate) fn reindented_widths(
    lines: &[String],
    first: usize,
    last: usize,
    indenting: Indenting,
    hints: Option<&TagHints>,
    tab_width: usize,
) -> Vec<(usize, usize)> {
    let dialect = match indenting {
        Indenting::Syntax(dialect) => Some(dialect),
        Indenting::Brackets => None,
        Indenting::Keep => return Vec::new(),
    };
    let old: Vec<usize> = lines
        .iter()
        .map(|line| indent_width(line, tab_width))
        .collect();
    let mut engine = Engine {
        dialect: dialect.unwrap_or(Dialect::C),
        tab_width,
        lines,
        new: old.clone(),
        old,
        frames: vec![Frame::default()],
        after_separator: true,
        after_inline_brace: false,
        after_operator: false,
    };
    let mut lexer = Lexer::new(dialect, lines);
    let mut preprocessor = Preprocessor::default();
    let mut changed = Vec::new();

    for line in 0..=last.min(lines.len().saturating_sub(1)) {
        let text = engine.lines[line].as_str();
        let lexed = lexer.lex(line, text, hints);
        let blank = text.trim().is_empty();
        if dialect.is_some()
            && lexed.start == Start::Code
            && engine.preprocess(text, &mut preprocessor)
        {
            continue;
        }
        let parsed = Parsed {
            line,
            text,
            lexed: &lexed,
        };
        let width = match lexed.start {
            _ if blank => None,
            Start::Literal => None,
            Start::Comment(opened_on) => Some(
                (engine.new[opened_on] + engine.old[line]).saturating_sub(engine.old[opened_on]),
            ),
            Start::Code if dialect.is_none() => engine.bracket_width(&parsed),
            Start::Code => Some(engine.width(&parsed)),
        };
        if let Some(width) = width.filter(|_| line >= first) {
            engine.new[line] = width;
            if width != engine.old[line] {
                changed.push((line, width));
            }
        }
        let ends_do = dialect.is_some() && engine.begin_line(&parsed);
        engine.read(&parsed, ends_do);
    }
    changed
}

impl Engine<'_> {
    /// Without a language: one level for each bracket opened on the line the
    /// innermost one is indented from. `None` outside every bracket.
    fn bracket_width(&self, parsed: &Parsed) -> Option<usize> {
        if self.frames.len() == 1 {
            return None;
        }
        let top = self.top();
        let line = parsed.line;
        if top.hanging == Some(self.old[line]) && top.opened_on < line {
            return Some(
                (self.new[top.opened_on] + self.old[line]).saturating_sub(self.old[top.opened_on]),
            );
        }
        let (base, inside) = match parsed.leading() {
            Some(Kind::Close(bracket)) => {
                let at = self.frame_of(bracket)?;
                (self.frames[at].base, at)
            }
            _ => (top.base, self.frames.len()),
        };
        let levels = self.frames[1..inside]
            .iter()
            .filter(|frame| frame.base == base)
            .count();
        Some(self.new[base] + levels * self.tab_width)
    }
}
