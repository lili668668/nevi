//! 'fileformat' (`:h file-formats`) with Neovim's default 'fileformats'
//! `unix,dos`: text whose lines all end in CRLF is `dos` and is held without
//! those CRs. In any other text a CR is a character of its line.

use ropey::{Rope, RopeBuilder, RopeSlice};
use std::borrow::Cow;

/// How the lines of a file end.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FileFormat {
    #[default]
    Unix,
    Dos,
}

impl FileFormat {
    /// The value `:set fileformat?` shows.
    pub(crate) fn name(self) -> &'static str {
        match self {
            FileFormat::Unix => "unix",
            FileFormat::Dos => "dos",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        [FileFormat::Unix, FileFormat::Dos]
            .into_iter()
            .find(|format| format.name() == name)
    }

    /// What Neovim puts after the file name in a message.
    pub(crate) fn message_tag(self) -> &'static str {
        match self {
            FileFormat::Unix => "",
            FileFormat::Dos => " [dos]",
        }
    }

    fn line_break(self) -> &'static str {
        match self {
            FileFormat::Unix => "\n",
            FileFormat::Dos => "\r\n",
        }
    }

    /// The format of a file's text, and the text a buffer holds for it.
    pub(crate) fn decode(text: Rope) -> (Rope, Self) {
        let mut ended_lines = text.lines().filter(ends_with_line_feed).peekable();
        if ended_lines.peek().is_none() || !ended_lines.all(|line| ends_with_crlf(&line)) {
            return (text, FileFormat::Unix);
        }
        let mut held = RopeBuilder::new();
        for line in text.lines() {
            let is_ended = ends_with_line_feed(&line);
            let body = line.slice(..line.len_chars() - 2 * usize::from(is_ended));
            for chunk in body.chunks() {
                held.append(chunk);
            }
            if is_ended {
                held.append("\n");
            }
        }
        (held.finish(), FileFormat::Dos)
    }

    /// The pieces of the file that holds the buffer text `text`.
    pub(crate) fn file_pieces(self, text: &Rope) -> impl Iterator<Item = &str> {
        let line_break = self.line_break();
        text.chunks()
            .flat_map(|chunk| chunk.split_inclusive('\n'))
            .flat_map(move |piece| match piece.strip_suffix('\n') {
                Some(body) => [body, line_break],
                None => [piece, ""],
            })
    }

    /// Text from a language server or a formatter, for a buffer of this format
    /// that holds `text`. Its CRLFs are line ends, unless the buffer is `unix`
    /// and has CRs of its own to give back.
    pub(crate) fn incoming<'a>(self, text: &Rope, incoming: &'a str) -> Cow<'a, str> {
        let has_own_cr =
            self == FileFormat::Unix && text.chunks().any(|chunk| chunk.contains('\r'));
        match !has_own_cr && incoming.contains("\r\n") {
            true => Cow::Owned(incoming.replace("\r\n", "\n")),
            false => Cow::Borrowed(incoming),
        }
    }
}

/// The lines of what `:r` or a filter reads, without their line ends.
pub(crate) fn lines_read(text: &str) -> Vec<String> {
    let (text, _) = FileFormat::decode(Rope::from_str(text));
    text.to_string()
        .split_terminator('\n')
        .map(str::to_string)
        .collect()
}

fn ends_with_line_feed(line: &RopeSlice<'_>) -> bool {
    let len = line.len_chars();
    len > 0 && line.char(len - 1) == '\n'
}

fn ends_with_crlf(line: &RopeSlice<'_>) -> bool {
    let len = line.len_chars();
    len >= 2 && line.char(len - 2) == '\r' && line.char(len - 1) == '\n'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decoded(text: &str) -> (String, FileFormat) {
        let (text, format) = FileFormat::decode(Rope::from_str(text));
        (text.to_string(), format)
    }

    #[test]
    fn only_text_whose_lines_all_end_in_crlf_is_dos() {
        use FileFormat::{Dos, Unix};
        for (text, held, format) in [
            ("", "", Unix),
            ("a", "a", Unix),
            ("a\r", "a\r", Unix),
            ("a\n", "a\n", Unix),
            ("a\r\nb\n", "a\r\nb\n", Unix),
            ("a\nb\r\n", "a\nb\r\n", Unix),
            ("\r\n", "\n", Dos),
            ("a\r\n", "a\n", Dos),
            ("a\r\nb", "a\nb", Dos),
            ("a\r\nb\r", "a\nb\r", Dos),
            ("a\r\r\nb\r\n", "a\r\nb\n", Dos),
            ("a\rb\r\n", "a\rb\n", Dos),
        ] {
            assert_eq!(decoded(text), (held.to_string(), format), "{text:?}");
            let rope = Rope::from_str(held);
            let file: String = format.file_pieces(&rope).collect();
            assert_eq!(file, text, "{text:?} written back");
        }
    }

    #[test]
    fn a_large_dos_text_comes_back_byte_for_byte() {
        let text = "wide \u{4e2d} e\u{301} line\r\n".repeat(20_000);
        let (held, format) = FileFormat::decode(Rope::from_str(&text));

        assert_eq!(format, FileFormat::Dos);
        assert_eq!(held.len_chars(), text.chars().count() - 20_000);
        assert_eq!(format.file_pieces(&held).collect::<String>(), text);
    }

    #[test]
    fn crlf_from_a_tool_is_a_line_end_unless_the_buffer_has_crs_of_its_own() {
        let plain = Rope::from_str("a\n");
        let mixed = Rope::from_str("a\r\nb\n");
        for (format, text, expected) in [
            (FileFormat::Unix, &plain, "x\ny\n"),
            (FileFormat::Dos, &plain, "x\ny\n"),
            (FileFormat::Dos, &mixed, "x\ny\n"),
            (FileFormat::Unix, &mixed, "x\r\ny\n"),
        ] {
            assert_eq!(format.incoming(text, "x\r\ny\n"), expected, "{format:?}");
        }
    }

    #[test]
    fn lines_read_drop_the_cr_only_when_every_line_has_one() {
        assert_eq!(lines_read("x\r\ny\r\n"), ["x", "y"]);
        assert_eq!(lines_read("x\r\ny"), ["x", "y"]);
        assert_eq!(lines_read("x\r\ny\n"), ["x\r", "y"]);
        assert_eq!(lines_read(""), Vec::<String>::new());
    }
}
