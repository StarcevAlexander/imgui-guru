use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Mouse input for one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mouse {
    /// Cursor position in screen coordinates.
    pub pos: (f64, f64),
    /// Left button is down this frame.
    pub left_down: bool,
    /// Left button went down this frame (edge, not level).
    pub left_clicked: bool,
    /// Left button went up this frame.
    pub left_released: bool,
}

/// One frame's input, the ImGuiIO analog.
#[derive(Debug, Clone, Copy, Default)]
pub struct Io {
    /// The mouse state for this frame.
    pub mouse: Mouse,
    /// Frame delta time in seconds.
    pub delta_seconds: f64,
}

/// A rectangle in screen coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

impl Rect {
    /// Whether `point` is inside the rectangle.
    pub fn contains(&self, point: (f64, f64)) -> bool {
        point.0 >= self.x
            && point.0 < self.x + self.w
            && point.1 >= self.y
            && point.1 < self.y + self.h
    }
}

/// A recorded draw command: primitive geometry for a backend to render.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand {
    /// A filled rectangle.
    Rect {
        /// Position and size.
        rect: Rect,
        /// Fill color label.
        color: &'static str,
    },
    /// A single line of text.
    Text {
        /// Top-left position.
        pos: (f64, f64),
        /// The text content.
        text: String,
    },
}

/// The immediate-mode context. State persists across frames through a
/// string-keyed store; the ID stack scopes widget names to their window
/// and parents, exactly like ImGui's ID stack.
#[derive(Debug, Default)]
pub struct Context {
    io: Io,
    id_stack: Vec<String>,
    windows: BTreeMap<String, WindowState>,
    storage: BTreeMap<String, bool>,
    sliders: BTreeMap<String, f64>,
    draws: Vec<DrawCommand>,
    hot_item: Option<String>,
    active_item: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct WindowState {
    pos: (f64, f64),
    size: (f64, f64),
    collapsed: bool,
    known: bool,
}

impl Context {
    /// Starts a new frame with the given input; clears last frame's draws.
    pub fn new_frame(&mut self, io: Io) {
        self.io = io;
        self.draws.clear();
        self.hot_item = None;
        if self.io.mouse.left_clicked {
            self.active_item = None;
        }
    }

    /// Pushes an ID scope (ImGui `PushID`).
    pub fn push_id(&mut self, scope: &str) {
        self.id_stack.push(scope.to_string());
    }

    /// Pops the last ID scope (ImGui `PopID`).
    pub fn pop_id(&mut self) {
        self.id_stack.pop();
    }

    /// Resolves a widget label into a full ID through the ID stack.
    pub fn resolve_id(&self, label: &str) -> String {
        if self.id_stack.is_empty() {
            return label.to_string();
        }
        let mut id = self.id_stack.join("/");
        let _ = write!(id, "/{label}");
        id
    }

    /// Begins a window, creating persistent state on first use and
    /// recording the title bar draw.
    pub fn begin(&mut self, title: &str, pos: (f64, f64), size: (f64, f64)) {
        let state = self
            .windows
            .entry(title.to_string())
            .or_insert_with(|| WindowState {
                pos,
                size,
                collapsed: false,
                known: true,
            });
        state.known = true;
        self.push_id(title);
    }

    /// Ends the innermost window scope.
    pub fn end(&mut self) {
        self.pop_id();
    }

    /// Whether a window exists and is not collapsed.
    pub fn window_visible(&self, title: &str) -> bool {
        self.windows
            .get(title)
            .is_some_and(|state| !state.collapsed)
    }

    /// Toggles a window's collapsed state.
    pub fn collapse_window(&mut self, title: &str, collapsed: bool) {
        if let Some(state) = self.windows.get_mut(title) {
            state.collapsed = collapsed;
        }
    }

    /// A window's stored geometry.
    pub fn window_geometry(&self, title: &str) -> Option<((f64, f64), (f64, f64))> {
        self.windows.get(title).map(|state| (state.pos, state.size))
    }

    /// A checkbox widget: flips on click inside its rect, draws the box and
    /// returns the new value.
    pub fn checkbox(&mut self, label: &str, rect: Rect, value: bool) -> bool {
        let id = self.resolve_id(label);
        self.hot_item = Some(id.clone());
        let clicked = self.io.mouse.left_clicked && rect.contains(self.io.mouse.pos);
        let next = if clicked { !value } else { value };
        self.storage.insert(id.clone(), next);
        self.draws.push(DrawCommand::Rect {
            rect,
            color: if next { "#4caf50" } else { "#9e9e9e" },
        });
        self.draws.push(DrawCommand::Text {
            pos: (rect.x + rect.w + 6.0, rect.y),
            text: label.to_string(),
        });
        next
    }

    /// Reads a checkbox value without drawing.
    pub fn checkbox_value(&self, label: &str) -> bool {
        *self.storage.get(&self.resolve_id(label)).unwrap_or(&false)
    }

    /// A button widget: returns `true` on the frame the click happens.
    pub fn button(&mut self, label: &str, rect: Rect) -> bool {
        let id = self.resolve_id(label);
        self.hot_item = Some(id.clone());
        let clicked = self.io.mouse.left_clicked && rect.contains(self.io.mouse.pos);
        self.draws.push(DrawCommand::Rect {
            rect,
            color: if clicked { "#2196f3" } else { "#607d8b" },
        });
        self.draws.push(DrawCommand::Text {
            pos: (rect.x + 8.0, rect.y + 6.0),
            text: label.to_string(),
        });
        clicked
    }

    /// A slider widget: dragging inside the track maps the mouse X into
    /// `[min, max]`; otherwise the stored value persists.
    pub fn slider(&mut self, label: &str, track: Rect, min: f64, max: f64) -> f64 {
        let id = self.resolve_id(label);
        self.hot_item = Some(id.clone());
        let value = *self.sliders.get(&id).unwrap_or(&min);
        let dragging = self.io.mouse.left_down && track.contains(self.io.mouse.pos);
        let next = if dragging {
            let fraction = ((self.io.mouse.pos.0 - track.x) / track.w).clamp(0.0, 1.0);
            min + fraction * (max - min)
        } else {
            value
        };
        self.sliders.insert(id.clone(), next);
        self.draws.push(DrawCommand::Rect {
            rect: track,
            color: "#78909c",
        });
        let fill_width = track.w * ((next - min) / (max - min).max(f64::EPSILON));
        self.draws.push(DrawCommand::Rect {
            rect: Rect {
                x: track.x,
                y: track.y,
                w: fill_width,
                h: track.h,
            },
            color: "#2196f3",
        });
        self.draws.push(DrawCommand::Text {
            pos: (track.x, track.y - 14.0),
            text: format!("{label}: {:.2}", next),
        });
        next
    }

    /// A stored slider value without drawing.
    pub fn slider_value(&self, label: &str) -> f64 {
        *self.sliders.get(&self.resolve_id(label)).unwrap_or(&0.0)
    }

    /// The draws recorded this frame.
    pub fn draws(&self) -> &[DrawCommand] {
        &self.draws
    }

    /// The current hot (hovered-most-recently-drawn) widget id.
    pub fn hot_item(&self) -> Option<&str> {
        self.hot_item.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame_io(pos: (f64, f64), clicked: bool) -> Io {
        Io {
            mouse: Mouse {
                pos,
                left_down: clicked,
                left_clicked: clicked,
                left_released: false,
            },
            delta_seconds: 0.016,
        }
    }

    #[test]
    fn id_stack_scopes_labels() {
        let mut ctx = Context::default();
        assert_eq!(ctx.resolve_id("ok"), "ok");
        ctx.push_id("toolbar");
        assert_eq!(ctx.resolve_id("ok"), "toolbar/ok");
        ctx.push_id("left");
        assert_eq!(ctx.resolve_id("ok"), "toolbar/left/ok");
        ctx.pop_id();
        assert_eq!(ctx.resolve_id("ok"), "toolbar/ok");
        ctx.pop_id();
        assert_eq!(ctx.resolve_id("ok"), "ok");
    }

    #[test]
    fn button_clicks_only_on_frame_with_click_inside() {
        let mut ctx = Context::default();
        let rect = Rect {
            x: 10.0,
            y: 10.0,
            w: 60.0,
            h: 24.0,
        };
        ctx.new_frame(frame_io((30.0, 20.0), true));
        assert!(ctx.button("send", rect));
        ctx.new_frame(frame_io((30.0, 20.0), false));
        assert!(!ctx.button("send", rect));
        ctx.new_frame(frame_io((300.0, 300.0), true));
        assert!(!ctx.button("send", rect), "click outside must not fire");
    }

    #[test]
    fn checkbox_persists_between_frames() {
        let mut ctx = Context::default();
        let rect = Rect {
            x: 0.0,
            y: 0.0,
            w: 16.0,
            h: 16.0,
        };
        ctx.new_frame(frame_io((8.0, 8.0), true));
        let value = ctx.checkbox("sound", rect, false);
        assert!(value);
        ctx.new_frame(frame_io((400.0, 400.0), false));
        assert!(
            ctx.checkbox_value("sound"),
            "state persists without redraw click"
        );
        ctx.new_frame(frame_io((8.0, 8.0), true));
        assert!(!ctx.checkbox("sound", rect, ctx.checkbox_value("sound")));
        ctx.new_frame(frame_io((400.0, 400.0), false));
        assert!(!ctx.checkbox_value("sound"), "flipped value persists too");
    }

    #[test]
    fn slider_drags_with_mouse_and_holds_without() {
        let mut ctx = Context::default();
        let track = Rect {
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 8.0,
        };
        ctx.new_frame(frame_io((50.0, 4.0), true));
        let value = ctx.slider("volume", track, 0.0, 10.0);
        assert!((value - 5.0).abs() < 1e-9);
        ctx.new_frame(frame_io((400.0, 400.0), false));
        assert!((ctx.slider_value("volume") - 5.0).abs() < 1e-9);
    }

    #[test]
    fn window_state_persists_and_collapses() {
        let mut ctx = Context::default();
        ctx.begin("debug", (20.0, 20.0), (200.0, 140.0));
        ctx.end();
        assert!(ctx.window_visible("debug"));
        assert_eq!(
            ctx.window_geometry("debug"),
            Some(((20.0, 20.0), (200.0, 140.0)))
        );
        ctx.collapse_window("debug", true);
        assert!(!ctx.window_visible("debug"));
    }

    #[test]
    fn draws_clear_each_frame() {
        let mut ctx = Context::default();
        ctx.new_frame(frame_io((0.0, 0.0), false));
        ctx.button(
            "one",
            Rect {
                x: 0.0,
                y: 0.0,
                w: 10.0,
                h: 10.0,
            },
        );
        assert_eq!(ctx.draws().len(), 2);
        ctx.new_frame(frame_io((0.0, 0.0), false));
        assert_eq!(ctx.draws().len(), 0);
    }
}
