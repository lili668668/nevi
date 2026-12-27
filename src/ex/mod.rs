//! The syntax of Ex command lines (`:h cmdline`): ranges, command names,
//! their arguments and the bar between commands. Nothing here reads the
//! editor.

pub(crate) mod command;
pub(crate) mod range;
pub(crate) mod replacement;

/// What is left of a command line that is running.
#[derive(Debug, Clone, Default)]
pub(crate) struct ExRun {
    /// The last one runs first.
    pub(crate) tasks: Vec<Task>,
    pub(crate) substitutions: usize,
    pub(crate) substituted_lines: usize,
    /// An undo step is open for the changes.
    pub(crate) group_open: bool,
    /// The marks of a `:g` are this run's to clear.
    pub(crate) owns_global: bool,
    /// The column a `:g` aims for on each of its lines.
    pub(crate) global_column: usize,
    /// A command on lines ran, so the view has to follow the cursor.
    pub(crate) follow_cursor: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum Task {
    /// Commands, separated by bars.
    Line(String),
    /// The command of a `:g`, for the lines still marked.
    Global(String),
    /// The same line this many times, for a count before `@:`.
    Repeat(String, usize),
    /// A line whose range ran backwards, with the range swapped.
    Swapped(String, crate::editor::LineRange),
}

impl ExRun {
    pub(crate) fn new(line: &str) -> Self {
        ExRun {
            tasks: vec![Task::Line(line.to_string())],
            ..ExRun::default()
        }
    }

    pub(crate) fn count_substitutions(&mut self, done: &crate::editor::Substituted) {
        self.substitutions += done.substitutions;
        self.substituted_lines += done.lines;
    }
}

/// A message in Vim's own words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExError(pub(crate) String);

impl ExError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        ExError(message.into())
    }

    pub(crate) fn invalid_range() -> Self {
        Self::new("E16: Invalid range")
    }

    pub(crate) fn no_range() -> Self {
        Self::new("E481: No range allowed")
    }

    pub(crate) fn trailing(rest: &str) -> Self {
        Self::new(format!("E488: Trailing characters: {rest}"))
    }
}
