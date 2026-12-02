//! Dear ImGui-style immediate mode state engine: ID stack, mouse IO,
//! stateful widgets and per-frame draw commands.

pub mod context;

pub use context::{Context, DrawCommand, Io, Mouse, Rect};
