//! Manual folds (`:h folding` with 'foldmethod' "manual"): made by hand,
//! kept for each window, and gone with the buffer.

mod commands;
mod text;
mod tree;
mod view;
mod window;

pub use commands::FoldCommand;
pub(super) use commands::motion_opens_folds;
pub(super) use tree::Shift as FoldShift;
pub(crate) use view::ClosedFolds;
pub(crate) use window::FoldStore;
