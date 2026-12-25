//! Runs the real Neovim for the oracle tests.
//!
//! A key sequence can make Neovim loop forever, such as a macro that calls
//! itself and never fails, so every run has a time limit. Runs also wait for
//! each other, so the oracle never keeps more than one core busy.

use std::io::Read;
use std::process::{Command, ExitStatus, Output, Stdio};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

const TIME_LIMIT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(2);

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Runs `command` to its end, or kills it after the time limit.
pub(crate) fn run_neovim(command: &mut Command) -> Result<Output, String> {
    run_with_time_limit(command, TIME_LIMIT)
}

fn run_with_time_limit(command: &mut Command, limit: Duration) -> Result<Output, String> {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("failed to run nvim: {err}"))?;

    let stdout = read_in_background(child.stdout.take());
    let stderr = read_in_background(child.stderr.take());

    let deadline = Instant::now() + limit;
    let status: Option<ExitStatus> = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(POLL_INTERVAL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };

    let status = status.ok_or_else(|| format!("nvim was stopped after {limit:?}"))?;
    Ok(Output {
        status,
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
    })
}

fn read_in_background(pipe: Option<impl Read + Send + 'static>) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        bytes
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn a_process_that_never_ends_is_killed_at_the_limit() {
        let started = Instant::now();
        let result =
            run_with_time_limit(Command::new("sleep").arg("30"), Duration::from_millis(100));
        assert!(result.unwrap_err().contains("stopped after"));
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn output_larger_than_a_pipe_buffer_is_read_whole() {
        let output = run_with_time_limit(
            Command::new("sh").args(["-c", "head -c 300000 /dev/zero; echo problem >&2"]),
            Duration::from_secs(20),
        )
        .unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout.len(), 300_000);
        assert_eq!(output.stderr, b"problem\n");
    }
}
