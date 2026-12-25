//! A shell command with text on its standard input and its output read back,
//! for `:{range}!cmd` and `:r !cmd`. Ctrl+C stops it.

use std::io::{self, Read, Write};
use std::process::{Child, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// How often a running command looks for Ctrl+C.
const INTERRUPT_CHECK_INTERVAL: Duration = Duration::from_millis(50);
/// Output past this is not a text to edit.
const MAX_OUTPUT_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Debug)]
pub(crate) struct Output {
    /// Standard output and standard error, as they were written.
    pub(crate) lines: Vec<String>,
    pub(crate) status: ExitStatus,
}

#[derive(Debug)]
pub(crate) enum Error {
    Interrupted,
    Failed(String),
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Failed(format!("Cannot run the command: {error}"))
    }
}

#[cfg(unix)]
fn command(command_line: &str) -> std::process::Command {
    use std::os::unix::process::CommandExt;
    // One pipe for both streams keeps their order, as Vim's 'shellredir' does.
    let mut command = crate::shell::command_for(&format!("exec 2>&1\n{command_line}"));
    command.stderr(Stdio::null()).process_group(0);
    command
}

#[cfg(not(unix))]
fn command(command_line: &str) -> std::process::Command {
    let mut command = crate::shell::command_for(command_line);
    command.stderr(Stdio::piped());
    command
}

/// End the command and, where process groups exist, everything it started.
fn stop(child: &mut Child) {
    #[cfg(unix)]
    // SAFETY: `kill` takes no pointers; the group is the one `child` leads.
    unsafe {
        libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn reader(stream: Option<impl Read + Send + 'static>) -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(stream) = stream {
            let _ = stream.take(MAX_OUTPUT_BYTES + 1).read_to_end(&mut bytes);
        }
        let _ = sender.send(bytes);
    });
    receiver
}

fn receive(
    child: &mut Child,
    receiver: &mpsc::Receiver<Vec<u8>>,
    interrupted: &mut impl FnMut() -> bool,
) -> Result<Vec<u8>, Error> {
    loop {
        match receiver.recv_timeout(INTERRUPT_CHECK_INTERVAL) {
            Ok(bytes) => return Ok(bytes),
            Err(RecvTimeoutError::Disconnected) => return Ok(Vec::new()),
            Err(RecvTimeoutError::Timeout) if interrupted() => {
                stop(child);
                return Err(Error::Interrupted);
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

/// Run `command_line` in the shell with `input` on its standard input.
pub(crate) fn run(
    command_line: &str,
    input: String,
    interrupted: impl FnMut() -> bool,
) -> Result<Output, Error> {
    run_prepared(command(command_line), input, interrupted)
}

/// Run `command`, whose process group must be its own on Unix, the same way.
pub(crate) fn run_prepared(
    mut command: std::process::Command,
    input: String,
    mut interrupted: impl FnMut() -> bool,
) -> Result<Output, Error> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        // A command need not read it all, as with `head`.
        thread::spawn(move || {
            let _ = stdin.write_all(input.as_bytes());
        });
    }
    let output = reader(child.stdout.take());
    let errors = reader(child.stderr.take());
    let mut bytes = receive(&mut child, &output, &mut interrupted)?;
    bytes.extend(receive(&mut child, &errors, &mut interrupted)?);
    if bytes.len() as u64 > MAX_OUTPUT_BYTES {
        stop(&mut child);
        return Err(Error::Failed("The output is too large".to_string()));
    }
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if interrupted() {
            stop(&mut child);
            return Err(Error::Interrupted);
        }
        thread::sleep(Duration::from_millis(5));
    };
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    Ok(Output { lines, status })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn both_streams_are_read_in_order() {
        let output = run("cat; echo two >&2; printf three", "one\n".into(), || false).unwrap();

        assert_eq!(output.lines, ["one", "two", "three"]);
        assert!(output.status.success());
    }

    #[test]
    fn a_command_that_does_not_end_is_stopped() {
        let started = Instant::now();
        let mut checks = 0;

        let result = run("sleep 30 | cat", String::new(), || {
            checks += 1;
            checks > 3
        });

        assert!(matches!(result, Err(Error::Interrupted)));
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn input_the_command_leaves_unread_is_no_error() {
        let output = run("head -n 1", "a\n".repeat(100_000), || false).unwrap();

        assert_eq!(output.lines, ["a"]);
    }
}
