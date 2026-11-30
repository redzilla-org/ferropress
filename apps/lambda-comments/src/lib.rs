//! Comment-submission Lambda: decides, stores and redirects public comment POSTs.
//!
//! Work in progress from the p10 worktree: only the Function URL event codec exists so far. This
//! root exists so the workspace loads; the runtime loop, config and handler are still to be written.

pub mod event;
