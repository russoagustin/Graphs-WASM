//! Central event controller (pointer down/move/up, wheel, keyboard).
//!
//! Kept free of `web-sys` imports so all editing tools can be unit-tested natively.

use crate::interaction::tools::{DragState, Selection, Tool};
use crate::renderer::camera::Camera;
use crate::renderer::canvas::RenderState;
use crate::renderer::hit_test::{hit_test, hit_test_node, HitTarget, DEFAULT_NODE_RADIUS};
use graph_studio_core::structures::graph::Graph;
use serde::{Deserialize, Serialize};

/// Flags summarizing what changed after handling a user input event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventOutcome {
    pub needs_redraw: bool,
    pub graph_changed: bool,
    pub selection_changed: bool,
    pub camera_changed: bool,
    pub tool_changed: bool,
}

impl EventOutcome {
    fn redraw() -> Self {
        Self {
            needs_redraw: true,
            ..Self::default()
        }
    }
}

/// Coordinates active tool, selection, hover, drag state, and camera/graph mutations.
#[derive(Debug, Clone)]
pub struct InteractionController {
    pub tool: Tool,
    pub selection: Selection,
    pub hovered: Selection,
    pub drag: DragState,
    pub default_edge_weight: f64,
    pub space_held: bool,
    label_counter: u32,
}

impl InteractionController {
    pub fn new() -> Self {
        Self {
            tool: Tool::Select,
            selection: Selection::None,
            hovered: Selection::None,
            drag: DragState::Idle,
            default_edge_weight: 1.0,
            space_held: false,
            label_counter: 0,
        }
    }

    /// Resets transient interaction state (e.g. after loading a new graph).
    pub fn reset_state(&mut self, next_label_counter: u32) {
        self.selection = Selection::None;
        self.hovered = Selection::None;
        self.drag = DragState::Idle;
        self.label_counter = next_label_counter;
    }

    /// Switches the active editing tool, cancelling any unfinished edge draft.
    pub fn set_tool(&mut self, tool: Tool) -> EventOutcome {
        if self.tool == tool {
            return EventOutcome::default();
        }
        self.tool = tool;
        self.drag = DragState::Idle;
        EventOutcome {
            needs_redraw: true,
            tool_changed: true,
            ..EventOutcome::default()
        }
    }

    /// Updates the default weight assigned to newly created edges.
    pub fn set_default_edge_weight(&mut self, weight: f64) -> bool {
        if weight.is_finite() {
            self.default_edge_weight = weight;
            true
        } else {
            false
        }
    }

    /// Returns `true` when the user is actively panning the canvas.
    pub fn is_panning(&self) -> bool {
        matches!(self.drag, DragState::Panning { .. }) || self.space_held
    }

    /// Clears selection if it references an element that no longer exists in `graph`.
    pub fn prune_selection(&mut self, graph: &Graph) -> bool {
        let valid = match self.selection {
            Selection::None => true,
            Selection::Node(id) => graph.contains_node(id),
            Selection::Edge(id) => graph.contains_edge(id),
        };
        if !valid {
            self.selection = Selection::None;
            return true;
        }
        false
    }

    /// Produces the [`RenderState`] consumed by `CanvasRenderer::render`.
    pub fn render_state(&self) -> RenderState {
        let edge_draft = match self.drag {
            DragState::PendingEdge {
                source,
                cursor_wx,
                cursor_wy,
            } => Some((source, cursor_wx, cursor_wy)),
            _ => None,
        };
        RenderState {
            selected_node: self.selection.node_id(),
            selected_edge: self.selection.edge_id(),
            hovered_node: self.hovered.node_id(),
            hovered_edge: self.hovered.edge_id(),
            edge_draft,
            ..RenderState::default()
        }
    }

    /// Handles pointer press in canvas-local CSS pixels.
    pub fn on_pointer_down(
        &mut self,
        sx: f64,
        sy: f64,
        button: i16,
        graph: &mut Graph,
        camera: &Camera,
    ) -> EventOutcome {
        // Middle mouse button, Spacebar pan mode, or Pan tool always pans.
        if button == 1 || self.space_held || self.tool == Tool::Pan {
            self.drag = DragState::Panning {
                last_sx: sx,
                last_sy: sy,
            };
            return EventOutcome::redraw();
        }

        // Only left button triggers editing tools.
        if button != 0 {
            return EventOutcome::default();
        }

        let (wx, wy) = camera.screen_to_world(sx, sy);

        match self.tool {
            Tool::Pan => unreachable!("handled above"),
            Tool::Select => self.handle_select_down(wx, wy, graph, camera.zoom),
            Tool::AddNode => self.handle_add_node_down(wx, wy, graph),
            Tool::AddEdge => self.handle_add_edge_down(wx, wy, graph),
            Tool::Move => self.handle_move_down(sx, sy, wx, wy, graph),
            Tool::Delete => self.handle_delete_down(wx, wy, graph, camera.zoom),
        }
    }

    /// Handles pointer movement in canvas-local CSS pixels.
    pub fn on_pointer_move(
        &mut self,
        sx: f64,
        sy: f64,
        graph: &mut Graph,
        camera: &mut Camera,
    ) -> EventOutcome {
        let mut outcome = EventOutcome::default();

        match self.drag {
            DragState::Panning { last_sx, last_sy } => {
                let dx = sx - last_sx;
                let dy = sy - last_sy;
                if dx.abs() > 0.0 || dy.abs() > 0.0 {
                    camera.pan_by(dx, dy);
                    self.drag = DragState::Panning {
                        last_sx: sx,
                        last_sy: sy,
                    };
                    outcome.needs_redraw = true;
                    outcome.camera_changed = true;
                }
            }
            DragState::MovingNode {
                node_id,
                offset_wx,
                offset_wy,
            } => {
                let (wx, wy) = camera.screen_to_world(sx, sy);
                if graph
                    .set_node_position(node_id, wx + offset_wx, wy + offset_wy)
                    .is_ok()
                {
                    outcome.needs_redraw = true;
                    outcome.graph_changed = true;
                }
            }
            DragState::PendingEdge { source, .. } => {
                let (wx, wy) = camera.screen_to_world(sx, sy);
                self.drag = DragState::PendingEdge {
                    source,
                    cursor_wx: wx,
                    cursor_wy: wy,
                };
                let next_hover = hit_test_node(graph, wx, wy, DEFAULT_NODE_RADIUS)
                    .map_or(Selection::None, Selection::Node);
                self.hovered = next_hover;
                outcome.needs_redraw = true;
            }
            DragState::Idle => {
                let (wx, wy) = camera.screen_to_world(sx, sy);
                let next_hover = match self.tool {
                    Tool::Pan | Tool::AddNode => Selection::None,
                    Tool::AddEdge | Tool::Move => hit_test_node(graph, wx, wy, DEFAULT_NODE_RADIUS)
                        .map_or(Selection::None, Selection::Node),
                    Tool::Select | Tool::Delete => {
                        match hit_test(graph, wx, wy, camera.zoom, DEFAULT_NODE_RADIUS) {
                            HitTarget::Node(id) => Selection::Node(id),
                            HitTarget::Edge(id) => Selection::Edge(id),
                            HitTarget::None => Selection::None,
                        }
                    }
                };
                if next_hover != self.hovered {
                    self.hovered = next_hover;
                    outcome.needs_redraw = true;
                }
            }
        }

        outcome
    }

    /// Handles pointer release.
    pub fn on_pointer_up(&mut self, button: i16) -> EventOutcome {
        if matches!(
            self.drag,
            DragState::Panning { .. } | DragState::MovingNode { .. }
        ) && (button == 0 || button == 1)
        {
            self.drag = DragState::Idle;
            return EventOutcome::redraw();
        }
        EventOutcome::default()
    }

    /// Clears hover feedback when the cursor leaves the canvas.
    pub fn on_pointer_leave(&mut self) -> EventOutcome {
        let mut outcome = EventOutcome::default();
        if self.hovered != Selection::None {
            self.hovered = Selection::None;
            outcome.needs_redraw = true;
        }
        if matches!(self.drag, DragState::Panning { .. }) {
            self.drag = DragState::Idle;
            outcome.needs_redraw = true;
        }
        outcome
    }

    /// Zooms smoothly around the cursor position on wheel input.
    pub fn on_wheel(
        &mut self,
        sx: f64,
        sy: f64,
        delta_y: f64,
        camera: &mut Camera,
    ) -> EventOutcome {
        if !delta_y.is_finite() || delta_y.abs() < f64::EPSILON {
            return EventOutcome::default();
        }
        let clamped_delta = delta_y.clamp(-180.0, 180.0);
        let factor = (-clamped_delta * 0.0015).exp();
        if camera.zoom_at(sx, sy, factor) {
            EventOutcome {
                needs_redraw: true,
                camera_changed: true,
                ..EventOutcome::default()
            }
        } else {
            EventOutcome::default()
        }
    }

    /// Handles keyboard shortcuts (caller ignores keys typed inside form fields).
    pub fn on_key_down(&mut self, key: &str, graph: &mut Graph) -> EventOutcome {
        match key {
            " " => {
                if !self.space_held {
                    self.space_held = true;
                    return EventOutcome::redraw();
                }
                EventOutcome::default()
            }
            "Escape" => {
                let mut outcome = EventOutcome::default();
                if !matches!(self.drag, DragState::Idle) {
                    self.drag = DragState::Idle;
                    outcome.needs_redraw = true;
                } else if self.selection != Selection::None {
                    self.selection = Selection::None;
                    outcome.selection_changed = true;
                    outcome.needs_redraw = true;
                }
                outcome
            }
            "Delete" | "Backspace" => self.delete_selection(graph),
            "1" | "v" | "V" => self.set_tool(Tool::Select),
            "2" | "n" | "N" => self.set_tool(Tool::AddNode),
            "3" | "e" | "E" => self.set_tool(Tool::AddEdge),
            "4" | "m" | "M" => self.set_tool(Tool::Move),
            "5" | "x" | "X" => self.set_tool(Tool::Delete),
            "6" | "h" | "H" => self.set_tool(Tool::Pan),
            _ => EventOutcome::default(),
        }
    }

    /// Handles key release events.
    pub fn on_key_up(&mut self, key: &str) -> EventOutcome {
        if key == " " && self.space_held {
            self.space_held = false;
            if matches!(self.drag, DragState::Panning { .. }) {
                self.drag = DragState::Idle;
            }
            return EventOutcome::redraw();
        }
        EventOutcome::default()
    }

    /// Deletes the currently selected node or edge, if any.
    pub fn delete_selection(&mut self, graph: &mut Graph) -> EventOutcome {
        match self.selection {
            Selection::None => EventOutcome::default(),
            Selection::Node(id) => {
                if graph.remove_node(id).is_ok() {
                    self.selection = Selection::None;
                    self.hovered = Selection::None;
                    EventOutcome {
                        needs_redraw: true,
                        graph_changed: true,
                        selection_changed: true,
                        ..EventOutcome::default()
                    }
                } else {
                    EventOutcome::default()
                }
            }
            Selection::Edge(id) => {
                if graph.remove_edge(id).is_ok() {
                    self.selection = Selection::None;
                    self.hovered = Selection::None;
                    EventOutcome {
                        needs_redraw: true,
                        graph_changed: true,
                        selection_changed: true,
                        ..EventOutcome::default()
                    }
                } else {
                    EventOutcome::default()
                }
            }
        }
    }

    fn handle_select_down(&mut self, wx: f64, wy: f64, graph: &Graph, zoom: f64) -> EventOutcome {
        let mut outcome = EventOutcome::default();
        match hit_test(graph, wx, wy, zoom, DEFAULT_NODE_RADIUS) {
            HitTarget::Node(node_id) => {
                let next_sel = Selection::Node(node_id);
                if self.selection != next_sel {
                    self.selection = next_sel;
                    outcome.selection_changed = true;
                }
                if let Some(node) = graph.node(node_id) {
                    self.drag = DragState::MovingNode {
                        node_id,
                        offset_wx: node.x - wx,
                        offset_wy: node.y - wy,
                    };
                }
                outcome.needs_redraw = true;
            }
            HitTarget::Edge(edge_id) => {
                let next_sel = Selection::Edge(edge_id);
                if self.selection != next_sel {
                    self.selection = next_sel;
                    outcome.selection_changed = true;
                }
                outcome.needs_redraw = true;
            }
            HitTarget::None => {
                if self.selection != Selection::None {
                    self.selection = Selection::None;
                    outcome.selection_changed = true;
                    outcome.needs_redraw = true;
                }
            }
        }
        outcome
    }

    fn handle_add_node_down(&mut self, wx: f64, wy: f64, graph: &mut Graph) -> EventOutcome {
        let label = self.next_node_label();
        let Ok(node_id) = graph.try_add_node(label, wx, wy) else {
            return EventOutcome::default();
        };
        self.selection = Selection::Node(node_id);
        EventOutcome {
            needs_redraw: true,
            graph_changed: true,
            selection_changed: true,
            ..EventOutcome::default()
        }
    }

    fn handle_add_edge_down(&mut self, wx: f64, wy: f64, graph: &mut Graph) -> EventOutcome {
        let hit = hit_test_node(graph, wx, wy, DEFAULT_NODE_RADIUS);
        match (self.drag, hit) {
            (DragState::PendingEdge { source, .. }, Some(target)) => {
                self.drag = DragState::Idle;
                if let Ok(edge_id) = graph.add_edge(source, target, self.default_edge_weight) {
                    self.selection = Selection::Edge(edge_id);
                    return EventOutcome {
                        needs_redraw: true,
                        graph_changed: true,
                        selection_changed: true,
                        ..EventOutcome::default()
                    };
                }
                EventOutcome::redraw()
            }
            (_, Some(source)) => {
                self.drag = DragState::PendingEdge {
                    source,
                    cursor_wx: wx,
                    cursor_wy: wy,
                };
                let sel_changed = self.selection != Selection::Node(source);
                self.selection = Selection::Node(source);
                EventOutcome {
                    needs_redraw: true,
                    selection_changed: sel_changed,
                    ..EventOutcome::default()
                }
            }
            (DragState::PendingEdge { .. }, None) => {
                self.drag = DragState::Idle;
                EventOutcome::redraw()
            }
            (_, None) => EventOutcome::default(),
        }
    }

    fn handle_move_down(
        &mut self,
        sx: f64,
        sy: f64,
        wx: f64,
        wy: f64,
        graph: &Graph,
    ) -> EventOutcome {
        if let Some(node_id) = hit_test_node(graph, wx, wy, DEFAULT_NODE_RADIUS) {
            let sel_changed = self.selection != Selection::Node(node_id);
            self.selection = Selection::Node(node_id);
            if let Some(node) = graph.node(node_id) {
                self.drag = DragState::MovingNode {
                    node_id,
                    offset_wx: node.x - wx,
                    offset_wy: node.y - wy,
                };
            }
            EventOutcome {
                needs_redraw: true,
                selection_changed: sel_changed,
                ..EventOutcome::default()
            }
        } else {
            self.drag = DragState::Panning {
                last_sx: sx,
                last_sy: sy,
            };
            EventOutcome::redraw()
        }
    }

    fn handle_delete_down(
        &mut self,
        wx: f64,
        wy: f64,
        graph: &mut Graph,
        zoom: f64,
    ) -> EventOutcome {
        match hit_test(graph, wx, wy, zoom, DEFAULT_NODE_RADIUS) {
            HitTarget::Node(id) => {
                let _ = graph.remove_node(id);
                let sel_changed = self.selection == Selection::Node(id);
                if sel_changed {
                    self.selection = Selection::None;
                }
                self.hovered = Selection::None;
                EventOutcome {
                    needs_redraw: true,
                    graph_changed: true,
                    selection_changed: sel_changed,
                    ..EventOutcome::default()
                }
            }
            HitTarget::Edge(id) => {
                let _ = graph.remove_edge(id);
                let sel_changed = self.selection == Selection::Edge(id);
                if sel_changed {
                    self.selection = Selection::None;
                }
                self.hovered = Selection::None;
                EventOutcome {
                    needs_redraw: true,
                    graph_changed: true,
                    selection_changed: sel_changed,
                    ..EventOutcome::default()
                }
            }
            HitTarget::None => EventOutcome::default(),
        }
    }

    fn next_node_label(&mut self) -> String {
        let label = alphabetic_label(self.label_counter);
        self.label_counter = self.label_counter.saturating_add(1);
        label
    }
}

impl Default for InteractionController {
    fn default() -> Self {
        Self::new()
    }
}

/// Converts 0 -> "A", 1 -> "B", ..., 25 -> "Z", 26 -> "AA", ...
fn alphabetic_label(mut index: u32) -> String {
    let mut chars = Vec::new();
    loop {
        let rem = (index % 26) as u8;
        chars.push((b'A' + rem) as char);
        if index < 26 {
            break;
        }
        index = index / 26 - 1;
    }
    chars.into_iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_node_and_edge_tools() {
        let mut graph = Graph::new(true);
        let cam = Camera::new(800.0, 600.0);
        let mut ctrl = InteractionController::new();

        ctrl.set_tool(Tool::AddNode);
        let o1 = ctrl.on_pointer_down(400.0, 300.0, 0, &mut graph, &cam);
        assert!(o1.graph_changed);
        assert_eq!(graph.node_count(), 1);
        let n0 = ctrl.selection.node_id().unwrap();
        assert_eq!(graph.node(n0).unwrap().label, "A");

        ctrl.on_pointer_down(520.0, 300.0, 0, &mut graph, &cam);
        assert_eq!(graph.node_count(), 2);
        let n1 = ctrl.selection.node_id().unwrap();
        assert_eq!(graph.node(n1).unwrap().label, "B");

        ctrl.set_tool(Tool::AddEdge);
        ctrl.set_default_edge_weight(7.5);
        ctrl.on_pointer_down(400.0, 300.0, 0, &mut graph, &cam);
        assert!(matches!(ctrl.drag, DragState::PendingEdge { .. }));
        let o_edge = ctrl.on_pointer_down(520.0, 300.0, 0, &mut graph, &cam);
        assert!(o_edge.graph_changed);
        assert_eq!(graph.edge_count(), 1);
        let e = ctrl.selection.edge_id().unwrap();
        assert_eq!(graph.edge(e).unwrap().weight, 7.5);
    }

    #[test]
    fn select_move_and_delete_tools() {
        let mut graph = Graph::new(false);
        let mut cam = Camera::new(800.0, 600.0);
        let n = graph.add_node("A", 0.0, 0.0);
        let mut ctrl = InteractionController::new();

        // Select and drag node by +50, -25 screen pixels
        let (sx, sy) = cam.world_to_screen(0.0, 0.0);
        ctrl.on_pointer_down(sx, sy, 0, &mut graph, &cam);
        assert_eq!(ctrl.selection, Selection::Node(n));
        ctrl.on_pointer_move(sx + 50.0, sy - 25.0, &mut graph, &mut cam);
        ctrl.on_pointer_up(0);
        assert!((graph.node(n).unwrap().x - 50.0).abs() < 1e-6);
        assert!((graph.node(n).unwrap().y + 25.0).abs() < 1e-6);

        // Pan tool shifts camera
        ctrl.set_tool(Tool::Pan);
        let old_pan = cam.pan_x;
        ctrl.on_pointer_down(100.0, 100.0, 0, &mut graph, &cam);
        ctrl.on_pointer_move(140.0, 120.0, &mut graph, &mut cam);
        ctrl.on_pointer_up(0);
        assert!((cam.pan_x - (old_pan + 40.0)).abs() < 1e-6);

        // Delete tool removes node
        ctrl.set_tool(Tool::Delete);
        let (nsx, nsy) = cam.world_to_screen(50.0, -25.0);
        let o = ctrl.on_pointer_down(nsx, nsy, 0, &mut graph, &cam);
        assert!(o.graph_changed);
        assert_eq!(graph.node_count(), 0);
        assert_eq!(ctrl.selection, Selection::None);
    }

    #[test]
    fn alphabetic_labels_wrap_cleanly() {
        assert_eq!(alphabetic_label(0), "A");
        assert_eq!(alphabetic_label(25), "Z");
        assert_eq!(alphabetic_label(26), "AA");
        assert_eq!(alphabetic_label(27), "AB");
    }
}
