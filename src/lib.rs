#![deny(missing_docs)]

//! Dear ImGui-style immediate mode state engine: ID stack, mouse IO,
//! stateful widgets and per-frame draw commands.

/// Immediate-mode context: ID stack, per-frame IO and draw commands.
pub mod context;

pub use context::{Context, DrawCommand, Io, Mouse, Rect};
