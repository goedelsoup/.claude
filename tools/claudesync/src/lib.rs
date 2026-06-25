//! `claudesync` — install and upgrade reusable Claude Code configuration
//! (skills, agents, commands) across codebases.
//!
//! The CLI in [`cli`] is a thin shell; all behavior lives in these modules so
//! it can be unit tested without spawning a process.

pub mod cli;
pub mod component;
pub mod manifest;
pub mod sync;
pub mod validate;
