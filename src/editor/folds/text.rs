//! The line a closed fold shows: Neovim's default 'foldtext', `foldtext()`.

use crate::editor::{Buffer, Editor};
use crate::lsp::multi::LanguageId;
use crate::screen_column;

const MARKERS: [&str; 2] = ["{{{", "}}}"];
const MAX_DASHES: usize = 20;

fn is_blank(ch: char) -> bool {
    ch == ' ' || ch == '\t'
}

fn line_text(buffer: &Buffer, line: usize) -> String {
    let mut text: String = buffer
        .line(line)
        .map(|slice| slice.chars().take(buffer.line_len(line)).collect())
        .unwrap_or_default();
    if buffer.has_dos_cr(line) {
        text.pop();
    }
    text
}

/// Vim's `foldtext_cleanup`: take out the fold markers and the comment marks,
/// each half of 'commentstring' once.
fn clean(mut text: String, comment: (&str, &str)) -> String {
    let (start, end) = (comment.0.trim(), comment.1.trim());
    let (mut took_start, mut took_end) = (false, false);
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let mut len = 0;
        let mut from = at;
        if let Some(marker) = MARKERS.iter().find(|marker| rest.starts_with(*marker)) {
            len = marker.len();
            len += usize::from(rest[len..].starts_with(|ch: char| ch.is_ascii_digit()));
            let before = text[..at].trim_end_matches(is_blank);
            if !start.is_empty() && before.ends_with(start) {
                from = before.len() - start.len();
                len += at - from;
            }
        } else if !took_start && !start.is_empty() && rest.starts_with(start) {
            len = start.len();
            took_start = true;
        } else if !took_end && !end.is_empty() && rest.starts_with(end) {
            len = end.len();
            took_end = true;
        }
        if len == 0 {
            at += rest.chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let after = &text[from + len..];
        let to = text.len() - after.trim_start_matches(is_blank).len();
        text.replace_range(from..to, "");
        at = from;
    }
    text
}

/// `+--  3 lines: text`, with one dash for each fold level and the first line
/// of the fold that is not blank. `comment` is the two halves of the
/// buffer's 'commentstring'.
fn fold_text(
    buffer: &Buffer,
    (first, last): (usize, usize),
    level: usize,
    comment: (&str, &str),
) -> String {
    let count = last - first + 1;
    let mut line = first;
    while line < last && line_text(buffer, line).chars().all(is_blank) {
        line += 1;
    }
    let full = line_text(buffer, line);
    let mut text = full.trim_start_matches(is_blank).to_string();
    if let Some(body) = text.strip_prefix("/*").or_else(|| text.strip_prefix("//")) {
        text = body.trim_start_matches(is_blank).to_string();
        if text.is_empty() && line + 1 < last {
            let next = line_text(buffer, line + 1);
            let next = next.trim_start_matches(is_blank);
            text = next
                .strip_prefix('*')
                .unwrap_or(next)
                .trim_start_matches(is_blank)
                .to_string();
        }
    }
    let dashes = "-".repeat(level.min(MAX_DASHES));
    let lines = if count == 1 { "line" } else { "lines" };
    let mut shown = format!("+-{dashes}{count:3} {lines}: ");
    for ch in clean(text, comment).chars() {
        match screen_column::shown_form(ch, shown.len()) {
            Some(form) => shown.push_str(&form),
            None if ch == '\t' || ch == '\r' => shown.push(' '),
            None => shown.push(ch),
        }
    }
    shown
}

impl Editor {
    /// The line the closed fold `range` of the buffer at `buffer_idx` shows.
    pub(crate) fn closed_fold_text(
        &self,
        buffer_idx: usize,
        range: (usize, usize),
        level: usize,
    ) -> String {
        let Some(buffer) = self.buffer_at(buffer_idx) else {
            return String::new();
        };
        let language = match buffer_idx == self.current_buffer_index() {
            true => self.syntax.language_name(),
            false => buffer
                .path
                .as_deref()
                .and_then(LanguageId::from_path)
                .map(|language| language.as_lsp_id()),
        };
        let comment = (
            crate::syntax::get_comment_string(language),
            crate::syntax::get_comment_end(language).unwrap_or(""),
        );
        fold_text(buffer, range, level, comment)
    }
}

#[cfg(test)]
mod tests {
    use super::fold_text;
    use crate::editor::Buffer;

    fn text_of(content: &str, comment: (&str, &str)) -> String {
        let buffer = Buffer::virtual_read_only("fold text", content, None);
        let last = buffer.addressable_line_count() - 1;
        fold_text(&buffer, (0, last), 1, comment)
    }

    /// What `foldtextresult()` gives in nvim 0.11.6.
    #[test]
    fn the_text_of_a_closed_fold_is_neovims() {
        for (content, shown) in [
            ("hello world\nx\n", "hello world"),
            ("    hello world\nx\n", "hello world"),
            ("a\tb\t\tc\nx\n", "a b  c"),
            ("\t\tfoo\nx\n", "foo"),
            ("  // comment here // two\nx\n", "comment here two"),
            ("/* start */\nx\n", "start */"),
            ("/*\n * second\n", ""),
            ("fn a() { // {{{2\nx\n", "fn a() { "),
            ("x }}} y {{{ z\nx\n", "x y z"),
            ("\nx\n", "x"),
            ("a\u{1}b\u{7f}c\nx\n", "a^Ab^?c"),
        ] {
            assert_eq!(
                text_of(content, ("// ", "")),
                format!("+--  2 lines: {shown}"),
                "{content:?}"
            );
        }
        assert_eq!(
            text_of("/*\n * second\nthird\n", ("// ", "")),
            "+--  3 lines: second"
        );
        assert_eq!(text_of("/* a */\nx\n", ("/* ", " */")), "+--  2 lines: a ");
    }
}
