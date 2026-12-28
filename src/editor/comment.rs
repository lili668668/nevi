//! Commenting lines with `gc`, laid out as Neovim's built-in commenting does it
//! (`runtime/lua/vim/_comment.lua`).

use super::forced_motion::ForcedMotion;
use super::operator_motion::MotionEnds;
use super::text_object::Pos;
use super::{Editor, MarkEffect};

/// What Lua's `%s` matches.
fn is_space(ch: char) -> bool {
    ch.is_ascii_whitespace() || ch == '\x0b'
}

fn is_blank(text: &str) -> bool {
    text.chars().all(is_space)
}

fn indent_of(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches(is_space).len()]
}

/// The two halves of a `'commentstring'`.
#[derive(Clone, Copy)]
struct CommentParts {
    left: &'static str,
    right: &'static str,
}

impl CommentParts {
    fn is_commented(self, line: &str) -> bool {
        line.trim_start_matches(is_space)
            .strip_prefix(self.left.trim())
            .is_some_and(|rest| rest.trim_end_matches(is_space).ends_with(self.right.trim()))
    }

    /// `indent` is the smallest of the lines', and a blank line gets only the
    /// marks.
    fn comment(self, line: &str, indent: &str) -> String {
        if is_blank(line) {
            return format!("{indent}{}{}", self.left.trim(), self.right.trim());
        }
        let text = &line[indent.len()..];
        format!("{indent}{}{text}{}", self.left, self.right)
    }

    fn uncomment(self, line: &str) -> String {
        let trimmed = CommentParts {
            left: self.left.trim(),
            right: self.right.trim(),
        };
        self.stripped(line)
            .or_else(|| trimmed.stripped(line))
            .unwrap_or_else(|| line.to_string())
    }

    fn stripped(self, line: &str) -> Option<String> {
        let indent = indent_of(line);
        let rest = line[indent.len()..].strip_prefix(self.left)?;
        let (body, trail) = if self.right.is_empty() {
            (rest, "")
        } else {
            let end = rest.rfind(self.right)?;
            let trail = &rest[end + self.right.len()..];
            if !is_blank(trail) {
                return None;
            }
            (&rest[..end], trail)
        };
        Some(if is_blank(body) {
            body.to_string()
        } else {
            format!("{indent}{body}{trail}")
        })
    }
}

impl Editor {
    /// Uncomment the lines when every one with text is a comment, else comment
    /// them all at the smallest indent among those.
    pub fn toggle_comment_lines(&mut self, start_line: usize, end_line: usize) {
        if self.reject_read_only_edit() {
            return;
        }
        let parts = self.comment_parts();
        let last = self.buffer().addressable_line_count().saturating_sub(1);
        let lines = self.raw_lines((start_line.min(last), end_line.min(last)));
        let with_text = || lines.iter().filter(|line| !is_blank(line));
        let commented = with_text().all(|line| parts.is_commented(line));
        let indent = with_text()
            .map(|line| indent_of(line))
            .min_by_key(|indent| indent.len())
            .unwrap_or("");
        let toggled: Vec<String> = lines
            .iter()
            .map(|line| match commented {
                true => parts.uncomment(line),
                false => parts.comment(line, indent),
            })
            .collect();

        self.begin_change();
        self.splice_lines(
            start_line.min(last),
            lines.len(),
            &toggled,
            MarkEffect::Linewise,
        );
        self.undo_stack.end_undo_group();
        self.follow_comment_toggle(start_line.min(last));
        self.clamp_cursor();
    }

    fn comment_parts(&self) -> CommentParts {
        let language = self.syntax.language_name();
        CommentParts {
            left: crate::syntax::get_comment_string(language),
            right: crate::syntax::get_comment_end(language).unwrap_or(""),
        }
    }

    /// The first and last line of the run of comment lines holding `line`.
    fn comment_block(&self, line: usize) -> Option<(usize, usize)> {
        let parts = self.comment_parts();
        let commented = |line: &usize| {
            self.raw_lines((*line, *line))
                .first()
                .is_some_and(|text| parts.is_commented(text))
        };
        if !commented(&line) {
            return None;
        }
        let end = self.buffer().addressable_line_count();
        let first = (0..line).rev().take_while(commented).last();
        let last = (line + 1..end).take_while(commented).last();
        Some((first.unwrap_or(line), last.unwrap_or(line)))
    }

    /// The range of the `gc` text object (:h o_gc), an empty one off a comment.
    ///
    /// Neovim selects the block as `{first}GV{last}G` does: it is linewise
    /// whatever `v` or `V` forced, a closed fold over the first line is taken
    /// from its start and one over the last is left as it is, a forced block is
    /// the cursor's column, and `''` leads to the first line.
    pub(super) fn comment_object_ends(&mut self) -> MotionEnds {
        let cursor = Pos {
            line: self.cursor.line,
            col: self.cursor.col,
        };
        let curswant = self.curswant();
        let to_line_end = curswant == usize::MAX;
        let Some((first, last)) = self.comment_block(cursor.line) else {
            return MotionEnds {
                from: cursor,
                to: cursor,
                inclusive: false,
                linewise: false,
                keep_end: false,
                to_line_end,
                covers_folds: true,
            };
        };
        let first = self
            .closed_folds()
            .containing(first)
            .map_or(first, |(start, _)| start);
        let block = self.forced_motion == Some(ForcedMotion::Blockwise);
        if !block {
            self.forced_motion = None;
        }
        let in_column = |line| {
            let col = self.col_at_screen_column(line, curswant);
            Pos {
                line,
                col: col.min(self.buffer().last_char_col(line)),
            }
        };
        let (from, to) = (in_column(first), in_column(last));
        let typed_at = self.cursor;
        for end in [from, to] {
            self.record_jump();
            (self.cursor.line, self.cursor.col) = (end.line, end.col);
            self.check_previous_context();
        }
        self.cursor = typed_at;
        MotionEnds {
            from: if block { from } else { Pos { col: 0, ..from } },
            to,
            inclusive: block,
            linewise: !block,
            keep_end: false,
            to_line_end,
            covers_folds: false,
        }
    }

    /// `{Visual}gc`, which leaves the cursor in the column the selection starts
    /// in.
    pub(crate) fn comment_selection(&mut self) {
        let (first, _, last, _) = self.get_visual_range();
        let col = self.selection_start_col();
        self.exit_visual_mode();
        self.move_to(first, col);
        self.toggle_comment_lines(first, last);
        self.undo_stack.set_op_marks((first, col), (last, col));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSS: CommentParts = CommentParts {
        left: "/* ",
        right: " */",
    };
    const HTML: CommentParts = CommentParts {
        left: "<!-- ",
        right: " -->",
    };

    /// What Neovim makes with these 'commentstring's, which the oracle cannot
    /// set for both editors.
    #[test]
    fn a_comment_with_an_end_part_wraps_each_line() {
        assert_eq!(CSS.comment("  a { }", "  "), "  /* a { } */");
        assert_eq!(CSS.comment("", "  "), "  /**/");
        assert_eq!(CSS.comment("    b", "  "), "  /*   b */");
        assert_eq!(HTML.comment("<p>", ""), "<!-- <p> -->");
        assert_eq!(HTML.comment("", ""), "<!---->");
    }

    #[test]
    fn a_comment_with_an_end_part_is_taken_off_again() {
        for (commented, plain) in [
            ("  /*a*/", "  a"),
            ("  /* b */  ", "  b  "),
            ("  /**/", ""),
            ("  /* c */ d */", "  c */ d"),
        ] {
            assert!(CSS.is_commented(commented));
            assert_eq!(CSS.uncomment(commented), plain);
        }
        assert_eq!(HTML.uncomment("<!--<p>-->"), "<p>");
        assert_eq!(HTML.uncomment("  <!--  x  -->"), "   x ");
        assert_eq!(HTML.uncomment("<!-- -->"), " ");
        assert!(!CSS.is_commented("/* open"));
        assert!(!HTML.is_commented("<p> <!-- after -->"));
    }
}
