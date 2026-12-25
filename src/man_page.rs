//! Finding and reading a man page for `{Visual}K`, as Neovim's `man.lua` does.
//! `man` is run with arguments, never through a shell.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::shell_filter;

/// How long looking a page up and formatting it may take altogether.
const TIME_LIMIT: Duration = Duration::from_secs(10);
/// Characters no man page name has. A `/` would make `man` read a file, and
/// the rest mean something to the shell script that `man` is on macOS.
const REFUSED_IN_NAMES: [char; 5] = ['/', '\\', '$', '`', '"'];

/// Runs `man` with these arguments for a window of `width` columns. Gives what
/// it printed, or None when it failed.
pub(crate) type ManProgram = fn(
    args: &[&str],
    width: usize,
    interrupted: &mut dyn FnMut() -> bool,
) -> Result<Option<String>, String>;

pub(crate) struct ManPage {
    /// `man://name(section)`, from the file the page was found in.
    pub title: String,
    pub text: String,
}

/// The name and section that `selection` and a typed count refer to.
fn parse_reference(
    selection: &str,
    count: Option<usize>,
) -> Result<(String, Option<String>), String> {
    let reference = selection.trim();
    let invalid = || format!("man.lua: invalid manpage reference \"{reference}\"");
    if reference.is_empty() || reference.starts_with('-') {
        return Err(invalid());
    }

    let pieces: Vec<&str> = reference.split_inclusive(['(', ')']).collect();
    let in_parentheses = pieces.windows(2).find_map(|pair| {
        let name = pair[0].strip_suffix('(')?;
        let section = pair[1].strip_suffix(')')?;
        (!name.is_empty() && !section.is_empty()).then(|| (name, section.to_lowercase()))
    });
    let (name, mut section) = match in_parentheses {
        Some((name, section)) => (name, Some(section)),
        None => {
            let name = reference
                .split(['(', ')'])
                .find(|piece| !piece.is_empty())
                .ok_or_else(invalid)?;
            (name, None)
        }
    };
    if let Some(count) = count {
        section = Some(count.to_string());
    }

    let name = name.trim();
    let section_is_option = section.as_deref().is_some_and(|s| s.starts_with('-'));
    if name.starts_with('-') || section_is_option {
        return Err(invalid());
    }
    let refused = |c: char| c.is_control() && c != '\t' || REFUSED_IN_NAMES.contains(&c);
    if name.is_empty() || name.contains(refused) || section.iter().any(|s| s.contains(refused)) {
        return Err(no_entry(name));
    }
    Ok((name.to_string(), section))
}

fn no_entry(name: &str) -> String {
    format!("man.lua: no manual entry for {name}")
}

/// Look up and format the page that `selection` names.
pub(crate) fn load(
    program: ManProgram,
    selection: &str,
    count: Option<usize>,
    width: usize,
    interrupted: &mut dyn FnMut() -> bool,
) -> Result<ManPage, String> {
    let (name, section) = parse_reference(selection, count)?;
    let deadline = Instant::now() + TIME_LIMIT;
    let mut timed_out = false;
    let mut run = |args: &[&str]| {
        let printed = program(args, width, &mut || {
            timed_out |= Instant::now() >= deadline;
            timed_out || interrupted()
        });
        match printed {
            Err(_) if Instant::now() >= deadline => Err("man: command timed out".to_string()),
            printed => printed,
        }
    };

    let mut path = find(&mut run, &name, section.as_deref())?;
    if path.is_none() && name.contains(char::is_whitespace) {
        let joined = name.replace(char::is_whitespace, "_");
        path = find(&mut run, &joined, section.as_deref())?;
    }
    let path = path.ok_or_else(|| no_entry(&name))?;
    let title = title(&path).ok_or_else(|| no_entry(&name))?;
    let printed = run(&[&path])?.ok_or_else(|| no_entry(&name))?;
    Ok(ManPage {
        title: format!("man://{title}"),
        text: plain_text(&printed),
    })
}

/// The file of `name` in `section`, or in any section when that one has none.
fn find(
    run: &mut impl FnMut(&[&str]) -> Result<Option<String>, String>,
    name: &str,
    section: Option<&str>,
) -> Result<Option<String>, String> {
    if let Some(section) = section
        && let Some(path) = pick(run(&["-w", section, name])?, name, Some(section))
    {
        return Ok(Some(path));
    }
    Ok(pick(run(&["-w", name])?, name, None))
}

/// The page among those `man -w` listed: one named for `name`, in `section`
/// if there is such a one.
fn pick(listed: Option<String>, name: &str, section: Option<&str>) -> Option<String> {
    let listed = listed?;
    let paths: Vec<&str> = listed.lines().filter(|line| !line.is_empty()).collect();
    if section.is_none() && paths == [name] {
        return None;
    }
    let file_name = |path: &str| path.rsplit('/').next().unwrap_or(path).to_string();
    let named: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|path| file_name(path).contains(name))
        .collect();
    named
        .iter()
        .find(|path| section.is_some_and(|s| path.ends_with(&format!(".{s}"))))
        .or(named.first())
        .or(paths.first())
        .filter(|path| !path.starts_with('-'))
        .map(|path| path.to_string())
}

/// `name(section)` of a page's file, compressed or not.
fn title(path: &str) -> Option<String> {
    let mut file = path.rsplit(['/', '\\']).next()?;
    for compressed in [".gz", ".lz", ".xz", ".zz", ".bz2", ".lzma", ".Z"] {
        file = file.strip_suffix(compressed).unwrap_or(file);
    }
    let (name, section) = file.rsplit_once('.')?;
    (!name.is_empty() && !section.is_empty()).then(|| format!("{name}({section})"))
}

/// The page without overstriking, escape sequences and leading blank lines.
fn plain_text(printed: &str) -> String {
    let mut text = String::with_capacity(printed.len());
    let mut chars = printed.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\u{8}' => {
                let struck = text.pop();
                if struck == Some('+') && chars.peek() == Some(&'o') {
                    chars.next();
                    text.push('·');
                }
            }
            '\u{1b}' => match chars.next() {
                Some('[') => {
                    chars.find(|c| ('@'..='~').contains(c));
                }
                Some(']') => {
                    let end = chars.find(|&c| c == '\u{7}' || c == '\u{1b}');
                    if end == Some('\u{1b}') {
                        chars.next();
                    }
                }
                _ => {}
            },
            '\n' | '\t' => text.push(ch),
            _ if ch.is_control() => {}
            _ => text.push(ch),
        }
    }
    let start = text
        .split_inclusive('\n')
        .take_while(|line| line.trim().is_empty())
        .map(str::len)
        .sum();
    text.split_off(start)
}

/// Run the `man` program on this system.
pub(crate) fn run_man(
    args: &[&str],
    width: usize,
    interrupted: &mut dyn FnMut() -> bool,
) -> Result<Option<String>, String> {
    if !crate::health::command_exists_on_path("man") {
        return Err("man: the `man` program was not found".to_string());
    }
    let width = std::env::var("MANWIDTH").unwrap_or_else(|_| width.to_string());
    let mut command = Command::new("man");
    command
        .args(args)
        .env("MANPAGER", "cat")
        .env("PAGER", "cat")
        .env("MANWIDTH", width)
        .env("MAN_KEEP_FORMATTING", "1")
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    match shell_filter::run_prepared(command, String::new(), interrupted) {
        Ok(output) => Ok(output.status.success().then(|| output.lines.join("\n"))),
        Err(shell_filter::Error::Interrupted) => Err("Interrupted".to_string()),
        Err(shell_filter::Error::Failed(message)) => Err(message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(selection: &str) -> Option<(String, Option<String>)> {
        parse_reference(selection, None).ok()
    }

    fn named(name: &str, section: Option<&str>) -> Option<(String, Option<String>)> {
        Some((name.to_string(), section.map(str::to_string)))
    }

    #[test]
    fn a_reference_is_read_as_neovim_reads_it() {
        assert_eq!(reference("printf(3)"), named("printf", Some("3")));
        assert_eq!(reference("  printf (3X) \n"), named("printf", Some("3x")));
        assert_eq!(reference("ls()"), named("ls", None));
        assert_eq!(reference("3 printf"), named("3 printf", None));
        assert_eq!(reference("git commit"), named("git commit", None));
        assert_eq!(parse_reference("ls", Some(8)).ok(), named("ls", Some("8")));
    }

    #[test]
    fn text_that_could_be_read_as_more_than_a_name_is_refused() {
        for selection in [
            "",
            "   ",
            "-P",
            " --help",
            "a(-P)",
            "/etc/passwd",
            "../x",
            "$(id)",
            "`id`",
            "a\"b",
            "a\u{0}b",
            "a\nb",
            "()",
        ] {
            assert!(reference(selection).is_none(), "{selection:?}");
        }
    }

    #[test]
    fn overstrikes_and_escape_sequences_are_removed() {
        let printed = "\n\n_\u{8}n_\u{8}a N\u{8}N +\u{8}o\n\u{1b}[1mB\u{1b}[0m \u{1b}]8;;u\u{1b}\\link\u{7}\n";
        assert_eq!(plain_text(printed), "na N ·\nB link\n");
    }

    #[test]
    fn the_listed_page_named_for_the_reference_is_picked() {
        let listed = Some("/m/man3/string.3\n/m/man3/strlen.3\n".to_string());
        assert_eq!(
            pick(listed, "strlen", Some("3")).as_deref(),
            Some("/m/man3/strlen.3")
        );
        assert_eq!(pick(Some("notes".to_string()), "notes", None), None);
        assert_eq!(title("/m/man1/printf.1.gz").as_deref(), Some("printf(1)"));
        assert_eq!(
            title("/m/man3/App::CLI.3pm").as_deref(),
            Some("App::CLI(3pm)")
        );
    }
}
