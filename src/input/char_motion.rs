//! `<Space>` and `<BS>`, which run on over line ends (`:h 'whichwrap'`).

use super::motion::{MotionEnd, MotionUse};
use crate::editor::Buffer;

/// `count` characters to the right. An operator takes the line break after the
/// last character of a line with that character, and a Visual selection stops
/// on the break. Fails when the cursor cannot move at all.
pub(crate) fn next_character(
    buffer: &Buffer,
    mut line: usize,
    mut col: usize,
    count: usize,
    motion_use: MotionUse,
) -> Option<MotionEnd> {
    let operate = motion_use == MotionUse::Operate;
    let last_line = buffer.addressable_line_count().saturating_sub(1);
    let start = (line, col);
    let mut inclusive = false;
    for _ in 0..count {
        let len = buffer.line_len(line);
        let next = buffer.col_forward(line, col, 1);
        let steps = match motion_use {
            MotionUse::Select => col < len,
            MotionUse::Move | MotionUse::Operate => next < len,
        };
        if steps {
            col = next;
        } else if line >= last_line {
            inclusive = operate && len > 0;
            break;
        } else if operate && !inclusive && len > 0 {
            inclusive = true;
        } else {
            (line, col, inclusive) = (line + 1, 0, false);
        }
    }
    (operate || (line, col) != start).then_some(MotionEnd {
        line,
        col,
        inclusive,
        fails: false,
    })
}

/// `count` characters to the left. `takes_line_break` is for `d` and `c`, which
/// count the line break they cross as a character of its own.
pub(crate) fn previous_character(
    buffer: &Buffer,
    mut line: usize,
    mut col: usize,
    count: usize,
    motion_use: MotionUse,
    takes_line_break: bool,
) -> Option<MotionEnd> {
    let start = (line, col);
    for _ in 0..count {
        if col > 0 {
            col = buffer.col_backward(line, col, 1);
        } else if line > 0 {
            line -= 1;
            col = if motion_use == MotionUse::Select || takes_line_break {
                buffer.line_len(line)
            } else {
                buffer.last_char_col(line)
            };
        } else {
            break;
        }
    }
    (motion_use == MotionUse::Operate || (line, col) != start).then_some(MotionEnd {
        line,
        col,
        inclusive: false,
        fails: false,
    })
}
