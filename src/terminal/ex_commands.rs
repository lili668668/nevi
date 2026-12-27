//! Running a command line: each command with its range, the `|` between
//! commands, the second pass of `:g` and the answers to the `c` flag of `:s`.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::execute_command;
use crate::commands::{Command, parse_command};
use crate::editor::{ConfirmEnd, Editor, LineRange, MarkedLines, RangeQuestion};
use crate::ex::command::{self, ExCommand, PatternSource, ReadSource};
use crate::ex::range::{Range, Step};
use crate::ex::{ExError, ExRun, Task};
use crate::replay::play_normal;
use crate::shell_filter;

/// Lines of the buffer counted from 0, the last one included.
type Lines = (usize, usize);

/// Run what was typed after `:`.
pub(super) fn run_command_line(editor: &mut Editor, line: &str) {
    editor.replay.forget_failure();
    drive(editor, ExRun::new(line));
}

/// `@:` with a count: the same line that many times, as one undo step.
pub(super) fn run_command_line_times(editor: &mut Editor, line: &str, times: usize) {
    editor.replay.forget_failure();
    let run = ExRun {
        tasks: vec![Task::Repeat(line.to_string(), times.max(1))],
        ..ExRun::default()
    };
    drive(editor, run);
}

/// `@:` in Visual mode: the `:` it types brings `'<,'>`, the first time round.
pub(super) fn repeat_on_selection(editor: &mut Editor, line: &str, times: usize) {
    editor.replay.forget_failure();
    let line = line.strip_prefix("'<,'>").unwrap_or(line);
    let mut tasks = Vec::new();
    if times > 1 {
        tasks.push(Task::Repeat(line.to_string(), times - 1));
    }
    tasks.push(Task::Line(format!("'<,'>{line}")));
    let run = ExRun {
        tasks,
        ..ExRun::default()
    };
    drive(editor, run);
}

/// Run what is left of `run`, until it ends, fails or has a question. A `:`
/// command leaves the kind of the last motion, whatever `:normal` typed.
fn drive(editor: &mut Editor, mut run: ExRun) {
    let kind = editor.motion_kind;
    while !editor.has_ex_question() && !editor.should_quit && !editor.replay.failed() {
        let Some(task) = run.tasks.pop() else {
            break;
        };
        match task {
            Task::Line(line) => {
                if let Err(error) = run_command(editor, &mut run, &line, None) {
                    editor.set_error(error.0);
                }
            }
            Task::Swapped(line, range) => {
                if let Err(error) = run_command(editor, &mut run, &line, Some(range)) {
                    editor.set_error(error.0);
                }
            }
            Task::Global(command) => next_global_line(editor, &mut run, command),
            Task::Repeat(line, times) => {
                if times > 1 {
                    run.tasks.push(Task::Repeat(line.clone(), times - 1));
                }
                run.tasks.push(Task::Line(line));
            }
        }
    }
    if let Some(confirm) = &mut editor.substitute_confirm {
        confirm.run = Some(run);
    } else if let Some(question) = &mut editor.range_question {
        question.run = Some(run);
        editor.set_status(SWAP_QUESTION);
    } else {
        finish(editor, run);
    }
    editor.motion_kind = kind;
}

fn finish(editor: &mut Editor, mut run: ExRun) {
    if run.owns_global {
        editor.global_lines = None;
        // A `:g` that substituted ends on the first non-blank.
        if run.substitutions > 0 {
            editor.cursor_to_first_non_blank(editor.cursor.line);
        }
    }
    close_group(editor, &mut run);
    if run.follow_cursor {
        editor.scroll_to_cursor();
    }
    // Vim says how many only past 'report' changes.
    if run.substitutions > 2 && !editor.replay.failed() {
        let lines = if run.substituted_lines == 1 {
            "line"
        } else {
            "lines"
        };
        editor.set_status(format!(
            "{} substitutions on {} {lines}",
            run.substitutions, run.substituted_lines
        ));
    }
}

/// The changes of a command line are one undo step.
fn open_group(editor: &mut Editor, run: &mut ExRun) {
    if !run.group_open {
        editor
            .undo_stack
            .begin_compound_group(editor.cursor.line, editor.cursor.col);
        run.group_open = true;
    }
}

fn close_group(editor: &mut Editor, run: &mut ExRun) {
    if std::mem::take(&mut run.group_open) {
        editor.undo_stack.end_compound_group();
    }
}

fn run_command(
    editor: &mut Editor,
    run: &mut ExRun,
    line: &str,
    swapped: Option<LineRange>,
) -> Result<(), ExError> {
    let parsed = command::parse(line)?;
    let range = parsed.range;
    if let ExCommand::Other(text) = &parsed.command {
        known_command(text, line)?;
    }
    let resolved = match swapped {
        Some(swapped) => swapped,
        None => editor.resolve_range(&range)?,
    };
    // Vim asks ahead of anything else the command does, except inside `:g`.
    if resolved.first > resolved.last
        && editor.global_lines.is_none()
        && takes_a_range(&parsed.command)
    {
        let swapped = LineRange {
            first: resolved.last,
            last: resolved.first,
            ..resolved
        };
        run.tasks.push(Task::Swapped(line.to_string(), swapped));
        editor.range_question = Some(RangeQuestion {
            run: None,
            asked: (editor.buffer().id(), editor.buffer().version()),
        });
        return Ok(());
    }
    // A range alone only goes to its last line, but nothing follows a
    // backwards one on the line.
    if parsed.command == ExCommand::Goto && parsed.next.is_some() {
        forwards(resolved)?;
    }
    if let Some(next) = parsed.next {
        run.tasks.push(Task::Line(next.to_string()));
    }
    match parsed.command {
        ExCommand::Goto => goto(editor, &range, resolved),
        ExCommand::Other(text) => other(editor, run, &range, resolved, &text),
        ExCommand::Shell(shell) if range.is_empty() => {
            close_group(editor, run);
            execute_command(editor, Command::Shell(shell));
            Ok(())
        }
        command => {
            run.follow_cursor = true;
            open_group(editor, run);
            run_on_lines(editor, run, &range, resolved, command)
        }
    }
}

/// A range alone goes to its last line.
fn goto(editor: &mut Editor, range: &Range, resolved: LineRange) -> Result<(), ExError> {
    if range.is_empty() {
        return Ok(());
    }
    if resolved.first < 0 || resolved.last < 0 {
        return Err(ExError::invalid_range());
    }
    let line = resolved.last.clamp(1, editor.last_ex_line()) as usize;
    editor.goto_ex_line(line - 1);
    Ok(())
}

/// Refuse a range that runs backwards where nothing asks about it.
fn forwards(range: LineRange) -> Result<(), ExError> {
    if range.first > range.last {
        return Err(ExError::new("E493: Backwards range given"));
    }
    Ok(())
}

/// The lines a command acts on. Line 0 stands for the first.
fn lines_of(editor: &Editor, range: LineRange) -> Result<Lines, ExError> {
    forwards(range)?;
    if range.first < 0 || range.last > editor.last_ex_line() {
        return Err(ExError::invalid_range());
    }
    Ok((
        range.first.max(1) as usize - 1,
        range.last.max(1) as usize - 1,
    ))
}

/// A count after a command takes that many lines from the end of the range.
fn counted(editor: &Editor, lines: Lines, count: Option<usize>) -> Lines {
    let Some(count) = count else {
        return lines;
    };
    let end = editor.last_ex_line() as usize - 1;
    (lines.1, lines.1.saturating_add(count - 1).min(end))
}

/// The address after `:m` and `:t`, as the line to put the lines below.
fn destination(editor: &mut Editor, address: &[Step]) -> Result<usize, ExError> {
    let line = editor.resolve_address(address, false)?;
    if line < 0 || line > editor.last_ex_line() {
        return Err(ExError::invalid_range());
    }
    Ok(line as usize)
}

fn run_on_lines(
    editor: &mut Editor,
    run: &mut ExRun,
    range: &Range,
    mut resolved: LineRange,
    command: ExCommand,
) -> Result<(), ExError> {
    let whole_file = (0, editor.last_ex_line() as usize - 1);
    let takes_whole_folds = !matches!(command, ExCommand::Normal(_) | ExCommand::FoldDo { .. });
    if takes_whole_folds || resolved.count >= 2 {
        resolved = editor.cover_folds_in_range(resolved);
    }
    match command {
        ExCommand::Substitute(substitute) => {
            let lines = lines_of(editor, resolved)?;
            editor.substitute_lines(lines, &substitute, run)?;
        }
        ExCommand::Delete { register, count } => {
            let lines = counted(editor, lines_of(editor, resolved)?, count);
            editor.delete_ex_lines(lines, register);
        }
        ExCommand::Yank { register, count } => {
            let lines = counted(editor, lines_of(editor, resolved)?, count);
            editor.yank_ex_lines(lines, register);
        }
        ExCommand::Move(address) => {
            let lines = lines_of(editor, resolved)?;
            let below = destination(editor, &address)?;
            editor.move_ex_lines(lines, below)?;
        }
        ExCommand::Copy(address) => {
            let lines = lines_of(editor, resolved)?;
            let below = destination(editor, &address)?;
            editor.copy_ex_lines(lines, below);
        }
        ExCommand::Join { spaces, count } => join(editor, resolved, spaces, count)?,
        ExCommand::Shift {
            right,
            levels,
            count,
        } => {
            let lines = counted(editor, lines_of(editor, resolved)?, count);
            editor.shift_ex_lines(lines, right, levels);
        }
        ExCommand::Normal(keys) => {
            let lines = match range.is_empty() {
                true => None,
                false => Some(lines_of(editor, resolved)?),
            };
            if !play_normal(editor, &keys, lines) {
                run.tasks.clear();
                editor.set_status("Interrupted");
            }
        }
        ExCommand::Fold => {
            let (first, last) = lines_of(editor, resolved)?;
            editor.create_ex_fold(first, last);
        }
        ExCommand::SetFolds { open, recursive } => {
            let (first, last) = lines_of(editor, resolved)?;
            editor.set_ex_folds(first, last, open, recursive)?;
        }
        ExCommand::FoldDo { closed, command } => {
            let lines = match range.is_empty() {
                true => whole_file,
                false => lines_of(editor, resolved)?,
            };
            fold_do(editor, run, lines, closed, command)?;
        }
        ExCommand::Global {
            invert,
            pattern,
            command,
        } => {
            let lines = match range.is_empty() {
                true => None,
                false => Some(lines_of(editor, resolved)?),
            };
            global(editor, run, lines, invert, &pattern, command)?;
        }
        ExCommand::Sort(sort) => {
            let lines = match range.is_empty() {
                true => whole_file,
                false => lines_of(editor, resolved)?,
            };
            editor.sort_ex_lines(lines, &sort)?;
        }
        ExCommand::Read(source) => {
            // `:0r` puts the lines above the first.
            let below = resolved.last;
            if below < 0 || below > editor.last_ex_line() {
                return Err(ExError::invalid_range());
            }
            read(editor, below as usize, source)?;
        }
        ExCommand::Shell(shell) => {
            let lines = lines_of(editor, resolved)?;
            filter(editor, lines, &shell)?;
        }
        ExCommand::Goto | ExCommand::Other(_) => {}
    }
    Ok(())
}

fn join(
    editor: &mut Editor,
    range: LineRange,
    spaces: bool,
    count: Option<usize>,
) -> Result<(), ExError> {
    let (mut first, mut last) = lines_of(editor, range)?;
    let end = editor.last_ex_line() as usize - 1;
    if let Some(count) = count {
        (first, last) = counted(editor, (first, last), Some(count));
    } else if first == last {
        editor.cursor.line = first;
        editor.clamp_cursor();
        if range.count >= 2 {
            return Ok(());
        }
        if last == end {
            editor.fail_command();
            return Ok(());
        }
        last += 1;
    }
    editor.join_ex_lines((first, last), spaces);
    Ok(())
}

fn global(
    editor: &mut Editor,
    run: &mut ExRun,
    lines: Option<Lines>,
    invert: bool,
    pattern: &PatternSource,
    command: String,
) -> Result<(), ExError> {
    if editor.global_lines.is_some() {
        if lines.is_some() {
            return Err(ExError::new(
                "E147: Cannot do :global recursive with a range",
            ));
        }
        if editor.global_matches_here(pattern, invert)? {
            run.tasks.push(Task::Line(command));
        }
        return Ok(());
    }
    let lines = lines.unwrap_or((0, editor.last_ex_line() as usize - 1));
    run.global_column = editor.ex_column();
    if !editor.mark_global_lines(lines, pattern, invert)? {
        return Ok(());
    }
    run.owns_global = true;
    if command.is_empty() {
        editor.visit_global_lines();
    } else {
        run.tasks.push(Task::Global(command));
    }
    Ok(())
}

/// `:folddoopen` and `:folddoclosed`, which run like `:g` on the lines that
/// are outside or inside closed folds.
fn fold_do(
    editor: &mut Editor,
    run: &mut ExRun,
    lines: Lines,
    closed: bool,
    command: String,
) -> Result<(), ExError> {
    if editor.global_lines.is_some() {
        return Err(ExError::new("E147: Cannot do :global recursive"));
    }
    run.global_column = editor.ex_column();
    if editor.mark_fold_lines(lines, closed) {
        run.owns_global = true;
        run.tasks.push(Task::Global(command));
    }
    Ok(())
}

/// Run the command of a `:g` on the next line still marked.
fn next_global_line(editor: &mut Editor, run: &mut ExRun, command: String) {
    if editor.interrupt_typed() {
        run.tasks.clear();
        editor.set_status("Interrupted");
        return;
    }
    let Some(line) = editor
        .global_lines
        .as_mut()
        .and_then(MarkedLines::take_first)
    else {
        return;
    };
    editor.go_to_global_line(line, run.global_column);
    run.tasks.push(Task::Global(command.clone()));
    run.tasks.push(Task::Line(command));
}

/// Run `shell`, saying why when it gives nothing back. `None` then.
fn run_shell(editor: &mut Editor, shell: &str, input: String) -> Option<shell_filter::Output> {
    match shell_filter::run(shell, input, || editor.interrupt_typed()) {
        Ok(output) => Some(output),
        Err(shell_filter::Error::Interrupted) => {
            editor.set_error("Interrupted");
            None
        }
        Err(shell_filter::Error::Failed(message)) => {
            editor.set_error(message);
            None
        }
    }
}

fn report_exit_status(editor: &mut Editor, status: std::process::ExitStatus) {
    if !status.success() {
        match status.code() {
            Some(code) => editor.set_status(format!("shell returned {code}")),
            None => editor.set_status("shell command was killed"),
        }
    }
}

/// `:{range}!cmd`
fn filter(editor: &mut Editor, lines: Lines, shell: &str) -> Result<(), ExError> {
    if shell.is_empty() {
        return Ok(());
    }
    let mut input = String::new();
    for line in lines.0..=lines.1 {
        input.push_str(&editor.raw_line(line));
        input.push('\n');
    }
    if let Some(output) = run_shell(editor, shell, input) {
        editor.filter_ex_lines(lines, output.lines);
        report_exit_status(editor, output.status);
    }
    Ok(())
}

/// `:r`, putting what is read below line `below`.
fn read(editor: &mut Editor, below: usize, source: ReadSource) -> Result<(), ExError> {
    match source {
        ReadSource::Command(shell) => {
            if shell.is_empty() {
                return Err(ExError::new("E471: Argument required"));
            }
            if let Some(output) = run_shell(editor, &shell, String::new()) {
                editor.read_ex_lines(below, output.lines, true);
                report_exit_status(editor, output.status);
            }
        }
        ReadSource::File(name) => {
            let path = match &name {
                Some(name) => std::path::PathBuf::from(name),
                None => editor
                    .buffer()
                    .path
                    .clone()
                    .ok_or_else(|| ExError::new("E32: No file name"))?,
            };
            let bytes = std::fs::read(&path)
                .map_err(|_| ExError::new(format!("E484: Can't open file {}", path.display())))?;
            editor.read_ex_lines(below, file_lines(&bytes), false);
        }
    }
    Ok(())
}

/// The lines of a file, without the `\r` of one that ends them all with CRLF.
fn file_lines(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    let dos = !lines.is_empty() && lines.iter().all(|line| line.ends_with('\r'));
    lines
        .into_iter()
        .map(|line| match dos {
            true => line[..line.len() - 1].to_string(),
            false => line.to_string(),
        })
        .collect()
}

/// The commands that have nothing to do with lines.
/// The command `text` names, when it names one.
fn known_command(text: &str, line: &str) -> Result<Command, ExError> {
    let command = parse_command(text);
    let name = text.split_whitespace().next().unwrap_or("");
    if matches!(&command, Command::Unknown(unknown) if unknown == name && !name.is_empty()) {
        let line = line.trim_start_matches([':', ' ', '\t']).trim_end();
        return Err(ExError::new(format!("E492: Not an editor command: {line}")));
    }
    Ok(command)
}

/// Whether Vim gives `command` a range, so that a backwards one is asked
/// about. A range alone only goes to its last line.
fn takes_a_range(command: &ExCommand) -> bool {
    match command {
        ExCommand::Goto => false,
        ExCommand::Other(text) => matches!(
            parse_command(text),
            Command::Write(_)
                | Command::Update(_)
                | Command::ForceWrite(_)
                | Command::WriteQuit
                | Command::WriteQuitIfModified
                | Command::Quit
                | Command::ForceQuit
                | Command::BufferDelete(_)
                | Command::Only
                | Command::Next
                | Command::Prev
                | Command::BufferFirst
                | Command::BufferLast
        ),
        _ => true,
    }
}

fn other(
    editor: &mut Editor,
    run: &mut ExRun,
    range: &Range,
    resolved: LineRange,
    text: &str,
) -> Result<(), ExError> {
    let command = parse_command(text);
    if !range.is_empty() {
        check_range_of_other(editor, resolved, &command)?;
    }
    close_group(editor, run);
    execute_command(editor, command);
    Ok(())
}

/// Only writing the whole buffer makes sense of a range here; running the
/// command on all of it regardless would do more than was asked.
fn check_range_of_other(
    editor: &mut Editor,
    resolved: LineRange,
    command: &Command,
) -> Result<(), ExError> {
    match command {
        Command::Write(path) | Command::Update(path) | Command::ForceWrite(path) => {
            let lines = lines_of(editor, resolved)?;
            let whole = lines == (0, editor.last_ex_line() as usize - 1);
            let unchanged = matches!(command, Command::Update(_)) && !editor.has_unsaved_changes();
            if whole || unchanged {
                Ok(())
            } else if path.is_none() && !matches!(command, Command::ForceWrite(_)) {
                Err(ExError::new("E140: Use ! to write partial buffer"))
            } else {
                Err(ExError::new("Writing part of the buffer is not supported"))
            }
        }
        Command::WriteQuit | Command::WriteQuitIfModified => {
            let lines = lines_of(editor, resolved)?;
            if lines == (0, editor.last_ex_line() as usize - 1) {
                Ok(())
            } else {
                Err(ExError::new("E140: Use ! to write partial buffer"))
            }
        }
        Command::Quit
        | Command::ForceQuit
        | Command::BufferDelete(_)
        | Command::Only
        | Command::Next
        | Command::Prev
        | Command::BufferFirst
        | Command::BufferLast => Err(ExError::invalid_range()),
        _ => Err(ExError::no_range()),
    }
}

/// A key typed while the `c` flag of `:s` waits for an answer.
pub(super) fn handle_substitute_confirm_key(editor: &mut Editor, key: KeyEvent) {
    if editor.substitute_confirm_is_stale() {
        end_substitute_confirm(editor, ConfirmEnd::Left, true);
        return;
    }
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let answer = match key.code {
        KeyCode::Esc => 'q',
        KeyCode::Char('[' | 'c') if control => 'q',
        KeyCode::Char('e') if control => {
            editor.scroll_pane_viewport(editor.active_pane_idx(), 1);
            return;
        }
        KeyCode::Char('y') if control => {
            editor.scroll_pane_viewport(editor.active_pane_idx(), -1);
            return;
        }
        KeyCode::Char(answer @ ('y' | 'n' | 'a' | 'q' | 'l'))
            if !control && !key.modifiers.contains(KeyModifiers::ALT) =>
        {
            answer
        }
        _ => return,
    };
    editor.replay.forget_failure();
    if let Some(end) = editor.answer_substitute(answer) {
        end_substitute_confirm(editor, end, false);
    }
}

/// Close the questions and go on with the command line they held up.
fn end_substitute_confirm(editor: &mut Editor, end: ConfirmEnd, abandon: bool) {
    let Some(mut run) = editor.finish_substitute_confirm(end) else {
        return;
    };
    if abandon {
        run.tasks.clear();
    }
    drive(editor, run);
}

fn stop_substitute_confirm(editor: &mut Editor) {
    while editor.substitute_confirm.is_some() {
        if let Some(end) = editor.answer_substitute('q') {
            end_substitute_confirm(editor, end, false);
        }
    }
}

const SWAP_QUESTION: &str = "Backwards range given, OK to swap (y/n)?";

/// A key typed at `OK to swap (y/n)?`, which waits for one of those or Esc.
pub(super) fn handle_range_question_key(editor: &mut Editor, key: KeyEvent) {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let swap = match key.code {
        KeyCode::Esc => false,
        KeyCode::Char('[' | 'c') if control => false,
        KeyCode::Char(answer @ ('y' | 'n'))
            if !control && !key.modifiers.contains(KeyModifiers::ALT) =>
        {
            answer == 'y'
        }
        _ => return,
    };
    editor.replay.forget_failure();
    answer_range_question(editor, swap);
}

/// `n` gives up the command and whatever follows it on the line.
fn answer_range_question(editor: &mut Editor, swap: bool) {
    let Some(question) = editor.range_question.take() else {
        return;
    };
    let Some(mut run) = question.run else {
        return;
    };
    editor.clear_status();
    if !swap || question.asked != (editor.buffer().id(), editor.buffer().version()) {
        run.tasks.clear();
    }
    drive(editor, run);
}

/// `:normal` gives a question it leaves unanswered an Esc.
pub(crate) fn stop_ex_question(editor: &mut Editor) {
    stop_substitute_confirm(editor);
    while editor.range_question.is_some() {
        answer_range_question(editor, false);
    }
}
