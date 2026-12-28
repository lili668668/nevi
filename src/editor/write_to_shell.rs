//! `:w !cmd` (`:h :w_c`): the lines go to a shell command, and no file is
//! written.

use super::{Editor, LineRange};
use crate::ex::ExError;
use crate::shell::ExternalCommand;

/// The letters of the filename modifiers that can follow `%` and `#`.
const FILENAME_MODIFIERS: &str = "p8~.htresg";

impl Editor {
    /// Queue `command_line` to run with the lines of `range` on its standard
    /// input, the whole buffer without one.
    pub(crate) fn write_to_shell(
        &mut self,
        range: Option<LineRange>,
        command_line: &str,
    ) -> Result<(), ExError> {
        let last_line = self.last_ex_line();
        let part = match range {
            Some(range) if range.first < 0 || range.last > last_line => {
                return Err(ExError::invalid_range());
            }
            Some(range) if range.first > 1 || range.last < last_line => Some((
                range.first.max(1) as usize - 1,
                range.last.max(1) as usize - 1,
            )),
            _ => None,
        };
        let command_line = self.expand_file_names(command_line)?;
        if command_line.is_empty() {
            return Ok(());
        }
        let input = match part {
            Some(lines) => self.filter_input(lines),
            None => self.buffer().file_text(),
        };
        self.pending_external_commands.push_back(ExternalCommand {
            command_line,
            input: Some(input),
        });
        Ok(())
    }

    /// Say how a shell command that failed ended.
    pub fn report_exit_status(&mut self, status: std::process::ExitStatus) {
        if !status.success() {
            match status.code() {
                Some(code) => self.set_status(format!("shell returned {code}")),
                None => self.set_status("shell command was killed"),
            }
        }
    }

    /// `%` is the current file and `#` the alternate one (`:h cmdline-special`);
    /// a backslash keeps either as it is.
    fn expand_file_names(&self, command_line: &str) -> Result<String, ExError> {
        let mut expanded = String::new();
        let mut chars = command_line.chars().peekable();
        while let Some(ch) = chars.next() {
            let path = match ch {
                '\\' if matches!(chars.peek(), Some('%' | '#')) => {
                    expanded.extend(chars.next());
                    continue;
                }
                '%' => self.buffer().path.as_ref().ok_or_else(|| {
                    ExError::new("E499: Empty file name for '%' or '#', only works with \":p:h\"")
                })?,
                '#' => self.alternate_file_path().ok_or_else(|| {
                    ExError::new("E194: No alternate file name to substitute for '#'")
                })?,
                _ => {
                    expanded.push(ch);
                    continue;
                }
            };
            let mut rest = chars.clone();
            if rest.next() == Some(':')
                && rest
                    .next()
                    .is_some_and(|modifier| FILENAME_MODIFIERS.contains(modifier))
            {
                return Err(ExError::new("Filename modifiers are not supported"));
            }
            expanded.push_str(&path.to_string_lossy());
        }
        Ok(expanded)
    }
}
