//! The command after a range: its name in any abbreviation Vim accepts
//! (`:h ex-cmd-index`), its arguments, and the `|` that starts the next one.

use super::ExError;
use super::range::{Range, Step, parse_address, parse_range};
use crate::vim_regex::split_at_delimiter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PatternSource {
    /// Typed between delimiters; empty stands for the last search pattern.
    Typed(String),
    /// `\/` and `\?`
    LastSearch,
    /// `\&`
    LastSubstitute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Print {
    Plain,
    Numbered,
    List,
}

/// The flags of `:s` (`:h :s_flags`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SubstituteFlags {
    /// `&`: keep the flags of the last substitute.
    pub(crate) keep: bool,
    pub(crate) global: bool,
    pub(crate) confirm: bool,
    pub(crate) no_error: bool,
    /// `i` and `I`.
    pub(crate) ignore_case: Option<bool>,
    pub(crate) count_only: bool,
    pub(crate) print: Option<Print>,
    /// `r`: an empty pattern is the last one searched for.
    pub(crate) search_pattern: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Substitution {
    New {
        pattern: PatternSource,
        replacement: String,
    },
    /// `:s`, `:&` and, with the search pattern, `:~`.
    Repeat { search_pattern: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Substitute {
    pub(crate) what: Substitution,
    pub(crate) flags: SubstituteFlags,
    pub(crate) count: Option<usize>,
}

/// What `:sort` compares (`:h :sort`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SortNumber {
    Decimal,
    Float,
    Hex,
    Octal,
    Binary,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Sort {
    pub(crate) reverse: bool,
    pub(crate) ignore_case: bool,
    pub(crate) unique: bool,
    pub(crate) number: Option<SortNumber>,
    /// Sort on what follows the match, or on the match with `r`. An empty
    /// pattern is the last one searched for.
    pub(crate) pattern: Option<String>,
    pub(crate) on_match: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReadSource {
    /// Without a name, the file of the buffer.
    File(Option<String>),
    Command(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ExCommand {
    /// A range with no command.
    Goto,
    Substitute(Substitute),
    Delete {
        register: Option<char>,
        count: Option<usize>,
    },
    Yank {
        register: Option<char>,
        count: Option<usize>,
    },
    Move(Vec<Step>),
    Copy(Vec<Step>),
    Join {
        spaces: bool,
        count: Option<usize>,
    },
    Shift {
        right: bool,
        levels: usize,
        count: Option<usize>,
    },
    Normal(String),
    /// `:fold`
    Fold,
    /// `:foldopen` and `:foldclose`, every level with `!`.
    SetFolds {
        open: bool,
        recursive: bool,
    },
    /// `:folddoopen` and `:folddoclosed`
    FoldDo {
        closed: bool,
        command: String,
    },
    Global {
        invert: bool,
        pattern: PatternSource,
        command: String,
    },
    Sort(Sort),
    Read(ReadSource),
    /// `:!cmd`, a filter when it has a range.
    Shell(String),
    /// `:w !cmd`, which takes the rest of the line, bars and all.
    WriteToShell(String),
    /// Any other command, as typed.
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedCommand<'a> {
    pub(crate) range: Range,
    pub(crate) command: ExCommand,
    /// What follows a `|`.
    pub(crate) next: Option<&'a str>,
}

/// Commands whose arguments may hold a `|`.
const TAKES_THE_BAR: [&str; 8] = [
    "ProjectReplace",
    "projectreplace",
    "PReplace",
    "preplace",
    "termrename",
    "TermRename",
    "TerminalRename",
    "terminalrename",
];

fn skip_blanks(text: &str) -> &str {
    text.trim_start_matches([' ', '\t'])
}

/// Whether `name` is `full` cut short to no less than `shortest` letters.
fn abbreviates(name: &str, full: &str, shortest: usize) -> bool {
    name.len() >= shortest && full.starts_with(name)
}

/// The end of a command: nothing, a comment, or the next command.
fn finish(rest: &str) -> Result<Option<&str>, ExError> {
    let rest = skip_blanks(rest);
    match rest.chars().next() {
        None | Some('"') => Ok(None),
        Some('|') => Ok(Some(&rest[1..])),
        Some(_) => Err(ExError::trailing(rest)),
    }
}

fn count(text: &str) -> Result<(Option<usize>, &str), ExError> {
    let text = skip_blanks(text);
    let end = text
        .find(|ch: char| !ch.is_ascii_digit())
        .unwrap_or(text.len());
    if end == 0 {
        return Ok((None, text));
    }
    let number = text[..end].parse().unwrap_or(usize::MAX / 4);
    if number == 0 {
        return Err(ExError::new("E939: Positive count required"));
    }
    Ok((Some(number), &text[end..]))
}

/// The register and count of `:d` and `:y`.
fn register_and_count(text: &str) -> Result<(Option<char>, Option<usize>, &str), ExError> {
    let mut rest = skip_blanks(text);
    let register = rest
        .chars()
        .next()
        .filter(|ch| ch.is_ascii_alphabetic() || "\"_+*-".contains(*ch));
    if register.is_some() {
        rest = &rest[1..];
    }
    let (count, rest) = count(rest)?;
    Ok((register, count, rest))
}

fn substitute_flags(text: &str) -> Result<(SubstituteFlags, Option<usize>, &str), ExError> {
    let mut flags = SubstituteFlags::default();
    let mut rest = text;
    if let Some(after) = rest.strip_prefix('&') {
        flags.keep = true;
        rest = after;
    }
    let mut chars = rest.chars();
    while let Some(flag) = chars.next() {
        match flag {
            'g' => flags.global = !flags.global,
            'c' => flags.confirm = !flags.confirm,
            'e' => flags.no_error = true,
            'i' => flags.ignore_case = Some(true),
            'I' => flags.ignore_case = Some(false),
            'n' => flags.count_only = true,
            'p' => flags.print = Some(Print::Plain),
            '#' => flags.print = Some(Print::Numbered),
            'l' => flags.print = Some(Print::List),
            'r' => flags.search_pattern = true,
            _ => break,
        }
        rest = chars.as_str();
    }
    let (count, rest) = count(rest)?;
    Ok((flags, count, rest))
}

/// Read what follows `:s`.
fn substitute(args: &str) -> Result<(Substitute, Option<&str>), ExError> {
    let args = skip_blanks(args);
    let delimiter = args
        .chars()
        .next()
        .filter(|ch| !"0123456789cegriIp|\"".contains(*ch));
    let Some(mut delimiter) = delimiter else {
        return repeat(args, false);
    };
    if delimiter.is_alphanumeric() {
        return Err(ExError::new(
            "E146: Regular expressions can't be delimited by letters",
        ));
    }
    let mut after = &args[delimiter.len_utf8()..];
    let (pattern, after) = if delimiter == '\\' {
        let special = after.chars().next();
        delimiter = match special {
            Some(ch @ ('/' | '?' | '&')) => ch,
            _ => return Err(ExError::new("E10: \\ should be followed by /, ? or &")),
        };
        after = &after[1..];
        let pattern = if delimiter == '&' {
            PatternSource::LastSubstitute
        } else {
            PatternSource::LastSearch
        };
        (pattern, Some(after))
    } else {
        let (pattern, rest) = split_at_delimiter(after, delimiter);
        (PatternSource::Typed(pattern), rest)
    };
    let after = after.unwrap_or("");

    // The replacement keeps its backslashes; one escapes the delimiter too.
    let mut end = after.len();
    let mut chars = after.char_indices();
    let mut flags_at = after.len();
    while let Some((at, ch)) = chars.next() {
        if ch == '\\' {
            chars.next();
        } else if ch == delimiter {
            end = at;
            flags_at = at + ch.len_utf8();
            break;
        }
    }
    let (flags, count, rest) = substitute_flags(&after[flags_at..])?;
    let command = Substitute {
        what: Substitution::New {
            pattern,
            replacement: after[..end].to_string(),
        },
        flags,
        count,
    };
    Ok((command, finish(rest)?))
}

fn repeat(args: &str, search_pattern: bool) -> Result<(Substitute, Option<&str>), ExError> {
    let (flags, count, rest) = substitute_flags(skip_blanks(args))?;
    let command = Substitute {
        what: Substitution::Repeat { search_pattern },
        flags,
        count,
    };
    Ok((command, finish(rest)?))
}

/// The `:s` whose flags are written against the name, as in `:sgc`.
fn is_substitute_with_flags(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next() == Some('s')
        && chars.next().is_some_and(|ch| "cgiIr".contains(ch))
        && name.chars().skip(1).all(|ch| "cegiInpr".contains(ch))
        && !["sig", "sim", "sre", "scr"].contains(&name)
}

fn global(args: &str, invert: bool) -> Result<ExCommand, ExError> {
    let args = skip_blanks(args);
    let Some(delimiter) = args.chars().next() else {
        return Err(ExError::new(
            "E148: Regular expression missing from :global",
        ));
    };
    if delimiter.is_alphanumeric() {
        return Err(ExError::new(
            "E146: Regular expressions can't be delimited by letters",
        ));
    }
    let after = &args[delimiter.len_utf8()..];
    let (pattern, rest) = if delimiter == '\\' {
        match after.chars().next() {
            Some('&') => (PatternSource::LastSubstitute, Some(&after[1..])),
            Some('/' | '?') => (PatternSource::LastSearch, Some(&after[1..])),
            _ => return Err(ExError::new("E10: \\ should be followed by /, ? or &")),
        }
    } else {
        let (pattern, rest) = split_at_delimiter(after, delimiter);
        (PatternSource::Typed(pattern), rest)
    };
    Ok(ExCommand::Global {
        invert,
        pattern,
        command: skip_blanks(rest.unwrap_or("")).to_string(),
    })
}

fn sort(args: &str, reverse: bool) -> Result<(Sort, Option<&str>), ExError> {
    let mut sort = Sort {
        reverse,
        ..Sort::default()
    };
    let mut rest = args;
    loop {
        rest = skip_blanks(rest);
        let Some(flag) = rest.chars().next() else {
            return Ok((sort, None));
        };
        let mut after = &rest[flag.len_utf8()..];
        let number = match flag {
            'n' => Some(SortNumber::Decimal),
            'f' => Some(SortNumber::Float),
            'x' => Some(SortNumber::Hex),
            'o' => Some(SortNumber::Octal),
            'b' => Some(SortNumber::Binary),
            _ => None,
        };
        if let Some(number) = number {
            if sort.number.is_some() {
                return Err(ExError::new("E474: Invalid argument"));
            }
            sort.number = Some(number);
        } else {
            match flag {
                'i' => sort.ignore_case = true,
                'u' => sort.unique = true,
                'r' => sort.on_match = true,
                '"' | '|' => return Ok((sort, finish(rest)?)),
                flag if flag.is_alphabetic() => {
                    return Err(ExError::new(format!("E475: Invalid argument: {rest}")));
                }
                delimiter => {
                    let (pattern, closed) = split_at_delimiter(after, delimiter);
                    let Some(closed) = closed else {
                        return Err(ExError::new(format!(
                            "E654: Missing delimiter after search pattern: {after}"
                        )));
                    };
                    sort.pattern = Some(pattern);
                    after = closed;
                }
            }
        }
        rest = after;
    }
}

/// Split a file name from the command after it; `\|` is part of the name.
fn split_at_bar(text: &str) -> (String, Option<&str>) {
    let mut head = String::new();
    let mut chars = text.char_indices().peekable();
    while let Some((at, ch)) = chars.next() {
        match ch {
            '\\' if chars.peek().is_some_and(|&(_, next)| next == '|') => {
                head.push('|');
                chars.next();
            }
            '|' => return (head, Some(&text[at + 1..])),
            ch => head.push(ch),
        }
    }
    (head, None)
}

/// Read one command off `line`.
pub(crate) fn parse(line: &str) -> Result<ParsedCommand<'_>, ExError> {
    let (range, rest) = parse_range(line)?;
    let rest = skip_blanks(rest);
    let parsed = |command, next| {
        Ok(ParsedCommand {
            range: range.clone(),
            command,
            next,
        })
    };
    let Some(first) = rest.chars().next() else {
        return parsed(ExCommand::Goto, None);
    };
    match first {
        '"' => return parsed(ExCommand::Goto, None),
        '|' => return parsed(ExCommand::Goto, Some(&rest[1..])),
        '!' => return parsed(ExCommand::Shell(rest[1..].trim().to_string()), None),
        '&' | '~' => {
            let (command, next) = repeat(&rest[1..], first == '~')?;
            return parsed(ExCommand::Substitute(command), next);
        }
        '<' | '>' => {
            let levels = rest.chars().take_while(|&ch| ch == first).count();
            let (count, after) = count(&rest[levels..])?;
            let command = ExCommand::Shift {
                right: first == '>',
                levels,
                count,
            };
            return parsed(command, finish(after)?);
        }
        _ => {}
    }
    let end = rest
        .find(|ch: char| !ch.is_ascii_alphabetic())
        .unwrap_or(rest.len());
    let (name, args) = rest.split_at(end);
    let bang = args.starts_with('!');
    let after_bang = if bang { &args[1..] } else { args };
    let no_bang = || {
        if bang {
            Err(ExError::new("E477: No ! allowed"))
        } else {
            Ok(())
        }
    };

    if abbreviates(name, "substitute", 1) {
        let (command, next) = substitute(args)?;
        return parsed(ExCommand::Substitute(command), next);
    }
    if is_substitute_with_flags(name) {
        let (command, next) = repeat(&rest[1..], false)?;
        return parsed(ExCommand::Substitute(command), next);
    }
    if abbreviates(name, "delete", 1) || abbreviates(name, "yank", 1) {
        no_bang()?;
        let (register, count, after) = register_and_count(args)?;
        let command = if name.starts_with('d') {
            ExCommand::Delete { register, count }
        } else {
            ExCommand::Yank { register, count }
        };
        return parsed(command, finish(after)?);
    }
    let moves = abbreviates(name, "move", 1);
    if moves || name == "t" || abbreviates(name, "copy", 2) {
        no_bang()?;
        let (address, after) = parse_address(args)?;
        let address = address.ok_or_else(ExError::invalid_range)?;
        let command = if moves {
            ExCommand::Move(address)
        } else {
            ExCommand::Copy(address)
        };
        return parsed(command, finish(after)?);
    }
    if abbreviates(name, "join", 1) {
        let (count, after) = count(after_bang)?;
        let command = ExCommand::Join {
            spaces: !bang,
            count,
        };
        return parsed(command, finish(after)?);
    }
    if abbreviates(name, "normal", 4) {
        let keys = skip_blanks(after_bang);
        if keys.is_empty() {
            return Err(ExError::new("E471: Argument required"));
        }
        return parsed(ExCommand::Normal(keys.to_string()), None);
    }
    if abbreviates(name, "fold", 2) {
        no_bang()?;
        return parsed(ExCommand::Fold, finish(args)?);
    }
    let opens = abbreviates(name, "foldopen", 5);
    if opens || abbreviates(name, "foldclose", 5) {
        let command = ExCommand::SetFolds {
            open: opens,
            recursive: bang,
        };
        return parsed(command, finish(after_bang)?);
    }
    let closed = abbreviates(name, "folddoclosed", 7);
    if closed || abbreviates(name, "folddoopen", 5) {
        no_bang()?;
        let command = skip_blanks(args);
        if command.is_empty() {
            return Err(ExError::new("E471: Argument required"));
        }
        let command = ExCommand::FoldDo {
            closed,
            command: command.to_string(),
        };
        return parsed(command, None);
    }
    if abbreviates(name, "global", 1) {
        return parsed(global(after_bang, bang)?, None);
    }
    if abbreviates(name, "vglobal", 1) {
        no_bang()?;
        return parsed(global(args, true)?, None);
    }
    if abbreviates(name, "sort", 3) {
        let (sort, next) = sort(after_bang, bang)?;
        return parsed(ExCommand::Sort(sort), next);
    }
    if abbreviates(name, "write", 1)
        && let Some(command) = skip_blanks(after_bang).strip_prefix('!')
    {
        let command = command.trim().to_string();
        return parsed(ExCommand::WriteToShell(command), None);
    }
    if abbreviates(name, "read", 1) {
        // `:r!cmd` is `:r !cmd`.
        if let Some(command) = skip_blanks(args).strip_prefix('!') {
            let command = command.trim().to_string();
            return parsed(ExCommand::Read(ReadSource::Command(command)), None);
        }
        let (file, next) = split_at_bar(skip_blanks(args));
        let file = file.trim();
        let file = (!file.is_empty()).then(|| file.to_string());
        return parsed(ExCommand::Read(ReadSource::File(file)), next);
    }

    if TAKES_THE_BAR.iter().any(|name| rest.starts_with(name)) {
        return parsed(ExCommand::Other(rest.to_string()), None);
    }
    let (head, next) = split_at_bar(rest);
    parsed(ExCommand::Other(head), next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(line: &str) -> ExCommand {
        parse(line).unwrap().command
    }

    fn error(line: &str) -> String {
        parse(line).unwrap_err().0
    }

    fn delete(register: Option<char>, count: Option<usize>) -> ExCommand {
        ExCommand::Delete { register, count }
    }

    #[test]
    fn names_are_accepted_in_every_abbreviation() {
        for name in ["d", "de", "del", "dele", "delet", "delete"] {
            assert_eq!(command(name), delete(None, None), "{name}");
        }
        for name in ["da", "dx", "deletes", "nor", "so", "vs", "rm", "noh"] {
            assert!(matches!(command(name), ExCommand::Other(_)), "{name}");
        }
        for name in ["s", "su", "substitute", "sg", "sgc", "sr", "sI"] {
            assert!(matches!(command(name), ExCommand::Substitute(_)), "{name}");
        }
        for name in ["set nu", "sp", "split", "sus", "sig"] {
            assert!(matches!(command(name), ExCommand::Other(_)), "{name}");
        }
    }

    #[test]
    fn fold_commands_are_told_apart_by_their_abbreviations() {
        for name in ["fo", "fol", "fold"] {
            assert_eq!(command(name), ExCommand::Fold, "{name}");
        }
        for (name, open) in [("foldo", true), ("foldopen", true), ("foldc!", false)] {
            let expected = ExCommand::SetFolds {
                open,
                recursive: name.ends_with('!'),
            };
            assert_eq!(command(name), expected, "{name}");
        }
        for (line, closed) in [("foldd d", false), ("folddoc d", true)] {
            let expected = ExCommand::FoldDo {
                closed,
                command: "d".to_string(),
            };
            assert_eq!(command(line), expected, "{line}");
        }
        assert_eq!(error("folddoopen"), "E471: Argument required");
        assert!(matches!(command("f"), ExCommand::Other(_)));
    }

    #[test]
    fn registers_and_counts_follow_delete_and_yank() {
        assert_eq!(command("d x 3"), delete(Some('x'), Some(3)));
        assert_eq!(command("d2"), delete(None, Some(2)));
        assert_eq!(command("d_"), delete(Some('_'), None));
        assert_eq!(error("d 0"), "E939: Positive count required");
        assert_eq!(error("d!"), "E477: No ! allowed");
        assert_eq!(error("d x y"), "E488: Trailing characters: y");
    }

    #[test]
    fn the_bar_ends_a_substitute_only_after_its_parts() {
        let parsed = parse(r"s/a|b/c|d/g | d").unwrap();
        assert_eq!(parsed.next, Some(" d"));
        let ExCommand::Substitute(substitute) = parsed.command else {
            panic!("not a substitute");
        };
        assert_eq!(
            substitute.what,
            Substitution::New {
                pattern: PatternSource::Typed("a|b".to_string()),
                replacement: "c|d".to_string(),
            }
        );
        assert!(substitute.flags.global);
        assert_eq!(error("s/a/b/ z"), "E488: Trailing characters: z");
    }

    #[test]
    fn commands_that_take_the_rest_keep_their_bars() {
        for line in ["g/a/d|j", "norm ax|y", "!a|b", "r !a|b", "w !a|b"] {
            assert_eq!(parse(line).unwrap().next, None, "{line}");
        }
        assert_eq!(parse(r"e a\|b|noh").unwrap().next, Some("noh"));
        assert_eq!(command(r"e a\|b"), ExCommand::Other("e a|b".to_string()));
    }

    #[test]
    fn substitute_repeats_and_delimiters() {
        for line in ["s", "s g", "s 3", "&&", "~", "sg"] {
            let ExCommand::Substitute(substitute) = command(line) else {
                panic!("{line}");
            };
            assert!(
                matches!(substitute.what, Substitution::Repeat { .. }),
                "{line}"
            );
        }
        for line in ["s#a#b", "s&&", r"s\/b/", "s!a!b!"] {
            let ExCommand::Substitute(substitute) = command(line) else {
                panic!("{line}");
            };
            assert!(
                matches!(substitute.what, Substitution::New { .. }),
                "{line}"
            );
        }
        assert_eq!(
            error("s one"),
            "E146: Regular expressions can't be delimited by letters"
        );
    }

    #[test]
    fn sort_reads_flags_and_a_pattern() {
        let ExCommand::Sort(sort) = command("sort! n /-/ u") else {
            panic!("not a sort");
        };
        assert!(sort.reverse && sort.unique);
        assert_eq!(sort.number, Some(SortNumber::Decimal));
        assert_eq!(sort.pattern.as_deref(), Some("-"));
        assert_eq!(error("sort q"), "E475: Invalid argument: q");
        assert_eq!(
            error("sort /x"),
            "E654: Missing delimiter after search pattern: x"
        );
    }
}
