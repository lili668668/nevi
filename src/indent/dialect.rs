//! How `=` indents a language: by its syntax, by brackets alone, or not at all.

use std::path::Path;

/// What `=` does to a buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Indenting {
    /// Brackets, statements and the language's own rules.
    Syntax(Dialect),
    /// No language is known: lines inside brackets follow them, the others
    /// keep their indent.
    Brackets,
    /// Indentation carries meaning, or brackets do not tell it: every line
    /// keeps its indent.
    Keep,
}

/// A language `=` knows the syntax of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dialect {
    Rust,
    /// C, C++ and Java.
    C,
    JavaScript,
    TypeScript,
    Tsx,
    Css,
    Scss,
    Json,
    Toml,
    Html,
    Php,
    Go,
    Swift,
}

/// File types laid out by keywords or by indentation itself.
const KEPT_EXTENSIONS: &[&str] = &[
    "coffee", "elm", "erl", "ex", "exs", "f90", "fs", "fsx", "haml", "hs", "jade", "jl", "lhs",
    "lua", "mk", "ml", "mli", "nim", "pug", "sass", "slim", "sql", "vim",
];

impl Indenting {
    /// The rule for a buffer: its detected `language`, else its file name.
    pub(crate) fn of(language: Option<&str>, path: Option<&Path>) -> Self {
        let extension = path
            .and_then(Path::extension)
            .and_then(|extension| extension.to_str());
        let file_name = path
            .and_then(Path::file_name)
            .and_then(|name| name.to_str());
        if extension.is_some_and(|extension| KEPT_EXTENSIONS.contains(&extension))
            || matches!(file_name, Some("Makefile" | "makefile" | "GNUmakefile"))
        {
            return Self::Keep;
        }
        let dialect = match language {
            Some("rust") => Dialect::Rust,
            Some("javascript") => Dialect::JavaScript,
            Some("typescript") => Dialect::TypeScript,
            Some("tsx") => Dialect::Tsx,
            Some("css") => Dialect::Css,
            Some("scss") => Dialect::Scss,
            Some("json") => Dialect::Json,
            Some("toml") => Dialect::Toml,
            Some("html") => Dialect::Html,
            Some("php") => Dialect::Php,
            Some("go") => Dialect::Go,
            Some("swift") => Dialect::Swift,
            Some(_) => return Self::Keep,
            None => match extension {
                Some("c" | "h" | "cc" | "cpp" | "cxx" | "hh" | "hpp" | "hxx" | "java") => {
                    Dialect::C
                }
                _ => return Self::Brackets,
            },
        };
        Self::Syntax(dialect)
    }
}

impl Dialect {
    /// A line break ends a statement unless an operator carries it on.
    pub(super) fn newline_ends_statements(self) -> bool {
        !matches!(
            self,
            Self::Rust | Self::C | Self::Php | Self::Css | Self::Scss
        )
    }

    /// `if (a)` may be followed by one statement without braces.
    pub(super) fn has_braceless_bodies(self) -> bool {
        matches!(
            self,
            Self::C | Self::JavaScript | Self::TypeScript | Self::Tsx | Self::Php | Self::Html
        )
    }

    /// Whether `word` announces a block of `case` labels.
    pub(super) fn opens_switch(self, word: &str) -> bool {
        match self {
            Self::Rust | Self::Css | Self::Scss | Self::Json | Self::Toml => false,
            Self::Go => matches!(word, "switch" | "select"),
            _ => word == "switch",
        }
    }

    /// `case` stands in the column of its `switch`.
    pub(super) fn case_is_flush_with_switch(self) -> bool {
        matches!(self, Self::Go | Self::Swift)
    }

    /// A line may start with an operator that carries on the line above.
    pub(super) fn operators_lead_lines(self) -> bool {
        !matches!(self, Self::Css | Self::Scss | Self::Json | Self::Toml)
    }

    /// `<` at the end of a line opens a list of type arguments.
    pub(super) fn has_type_arguments(self) -> bool {
        matches!(
            self,
            Self::Rust | Self::C | Self::TypeScript | Self::Tsx | Self::Swift
        )
    }

    /// The syntax tree has tags that brackets do not show.
    pub(crate) fn has_tags(self) -> bool {
        matches!(self, Self::JavaScript | Self::Tsx | Self::Html)
    }
}
