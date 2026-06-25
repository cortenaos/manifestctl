pub mod app;
pub mod cli;
pub mod diff;
pub mod fs;
pub mod manifest;
pub mod snippets;
pub mod tui;

pub use diff::diff;
pub use fs::write_with_backup;
pub use manifest::{parser, validation, writer};
