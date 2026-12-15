//! brollian — Rust lints for review comments clippy does not cover.
//!
//! The binary is a thin CLI over this. The library exists so `tests/ui` can drive the
//! rules directly against the snippets on disk.

pub mod config;
pub mod diff;
pub mod rules;
