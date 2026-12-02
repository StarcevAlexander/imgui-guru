# imgui-guru

**Dear ImGui-style immediate mode GUI state engine for Rust** — an ID stack with scoped widget ids, mouse IO (position, click edges), stateful Button/Checkbox/Slider widgets, persisting windows with position/size/collapse, and per-frame draw-command collection for a backend renderer. Zero dependencies.

## Install

```toml
[dependencies]
imgui-guru = "0.1"
```

The crate has no dependencies.

## The immediate-mode loop

```rust
use imgui_guru::{Context, Io, Mouse, Rect};

let mut ctx = Context::default();
ctx.new_frame(Io { mouse: Mouse { pos: (30.0, 20.0), left_clicked: true, ..Mouse::default() }, delta_seconds: 0.016 });

if ctx.button("send", Rect { x: 10.0, y: 10.0, w: 60.0, h: 24.0 }) {
    // handle the click exactly on this frame
}
let commands = ctx.draws(); // feed to your renderer
```

Widgets are called every frame; their state lives in the context, keyed by the resolved widget id.

## ID stack

`push_id`/`pop_id` scope labels like ImGui: `toolbar` + `ok` resolves to `toolbar/ok`, so the same label can repeat in different scopes.

## Windows and widgets

`begin`/`end` create persisting window state (position, size, collapse). `checkbox` and `slider` mutate stored state on interaction and redraw from it — a checkbox keeps its value across frames, a slider follows the mouse while held and freezes when released.

## Draw commands

Each frame collects `Rect` and `Text` commands; the list clears on `new_frame`, ready for a backend.

## What is verified

Unit tests cover ID-stack scoping, click edge semantics (inside only, click-frame only), checkbox persistence, slider drag and hold, window persistence and collapse, and per-frame draw clearing.
