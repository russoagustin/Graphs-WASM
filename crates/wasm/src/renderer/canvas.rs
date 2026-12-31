//! HTML5 Canvas 2D rendering (grid, nodes, directed/curved edges, weights, labels, overlays).

use crate::error::StudioError;
use crate::renderer::camera::Camera;
use crate::renderer::hit_test::{
    compute_edge_geometry, compute_edge_offsets, EdgeGeometry, DEFAULT_NODE_RADIUS,
};
use crate::renderer::theme::{EdgeVisualState, NodeVisualState, Theme};
use graph_studio_core::structures::graph::{Edge, EdgeId, Graph, Node, NodeId};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

/// Per-frame visual state supplied by the interaction controller and execution engine.
#[derive(Debug, Clone, Default)]
pub struct RenderState {
    pub selected_node: Option<NodeId>,
    pub selected_edge: Option<EdgeId>,
    pub hovered_node: Option<NodeId>,
    pub hovered_edge: Option<EdgeId>,
    /// Active edge creation preview: `(source_node_id, cursor_world_x, cursor_world_y)`.
    pub edge_draft: Option<(NodeId, f64, f64)>,
    /// Algorithm execution node highlights (applied below active hover/draft feedback).
    pub node_highlights: BTreeMap<NodeId, NodeVisualState>,
    /// Algorithm execution edge highlights.
    pub edge_highlights: BTreeMap<EdgeId, EdgeVisualState>,
}

/// HTML5 Canvas 2D renderer with `devicePixelRatio` scaling.
pub struct CanvasRenderer {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    css_width: f64,
    css_height: f64,
    dpr: f64,
}

impl CanvasRenderer {
    /// Creates a renderer bound to the given `<canvas>` element.
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, StudioError> {
        let context = canvas
            .get_context("2d")
            .map_err(|err| StudioError::Canvas(format!("{err:?}")))?
            .ok_or_else(|| StudioError::Canvas("could not acquire 2d context".into()))?;
        let ctx = context
            .dyn_into::<CanvasRenderingContext2d>()
            .map_err(|_| StudioError::Canvas("context is not CanvasRenderingContext2d".into()))?;

        Ok(Self {
            canvas,
            ctx,
            css_width: 1.0,
            css_height: 1.0,
            dpr: 1.0,
        })
    }

    /// Resizes the backing pixel buffer for crisp HiDPI rendering.
    pub fn resize(&mut self, css_width: f64, css_height: f64, dpr: f64) -> Result<(), StudioError> {
        self.css_width = css_width.max(1.0);
        self.css_height = css_height.max(1.0);
        self.dpr = if dpr.is_finite() && dpr > 0.0 {
            dpr.min(3.0)
        } else {
            1.0
        };

        let pixel_width = (self.css_width * self.dpr).round().max(1.0) as u32;
        let pixel_height = (self.css_height * self.dpr).round().max(1.0) as u32;

        if self.canvas.width() != pixel_width {
            self.canvas.set_width(pixel_width);
        }
        if self.canvas.height() != pixel_height {
            self.canvas.set_height(pixel_height);
        }

        self.ctx
            .set_transform(self.dpr, 0.0, 0.0, self.dpr, 0.0, 0.0)
            .map_err(|err| StudioError::Canvas(format!("failed to set transform: {err:?}")))?;
        Ok(())
    }

    /// Draws the complete graph frame.
    pub fn render(
        &self,
        graph: &Graph,
        camera: &Camera,
        theme: &Theme,
        state: &RenderState,
    ) -> Result<(), StudioError> {
        let ctx = &self.ctx;
        ctx.save();
        ctx.set_transform(self.dpr, 0.0, 0.0, self.dpr, 0.0, 0.0)
            .map_err(|err| StudioError::Canvas(format!("{err:?}")))?;

        // 1. Background
        ctx.set_fill_style_str(theme.canvas_bg);
        ctx.fill_rect(0.0, 0.0, self.css_width, self.css_height);

        // 2. Adaptive world-space grid (drawn in screen space for crisp 1px lines)
        self.draw_grid(camera, theme);

        // 3. Apply camera transform for world-space geometry
        ctx.save();
        ctx.translate(camera.pan_x, camera.pan_y)
            .map_err(|err| StudioError::Canvas(format!("{err:?}")))?;
        ctx.scale(camera.zoom, camera.zoom)
            .map_err(|err| StudioError::Canvas(format!("{err:?}")))?;

        // 4. Edges (sorted deterministically so selection/hover/path draw on top nicely)
        let offsets = compute_edge_offsets(graph);
        let mut edges: Vec<&Edge> = graph.edges().collect();
        edges.sort_by_key(|edge| {
            let state_rank = if state.selected_edge == Some(edge.id) {
                4
            } else if state.hovered_edge == Some(edge.id) {
                3
            } else {
                match state.edge_highlights.get(&edge.id).copied() {
                    Some(EdgeVisualState::Path | EdgeVisualState::Active) => 2,
                    Some(EdgeVisualState::Visited) => 1,
                    _ => 0,
                }
            };
            (state_rank, edge.id)
        });

        for edge in edges {
            let offset = offsets.get(&edge.id).copied().unwrap_or(0.0);
            if let Some(geom) = compute_edge_geometry(graph, edge, offset, DEFAULT_NODE_RADIUS) {
                let visual = if let Some(&algo_state) = state.edge_highlights.get(&edge.id) {
                    algo_state
                } else if state.selected_edge == Some(edge.id) {
                    EdgeVisualState::Selected
                } else if state.hovered_edge == Some(edge.id) {
                    EdgeVisualState::Hovered
                } else {
                    EdgeVisualState::Default
                };
                self.draw_edge(edge, &geom, graph.directed, theme, visual);
            }
        }

        // 5. Edge draft preview while using the Add Edge tool
        if let Some((source_id, cursor_wx, cursor_wy)) = state.edge_draft {
            if let Some(src) = graph.node(source_id) {
                self.draw_draft_edge(src.x, src.y, cursor_wx, cursor_wy, graph.directed, theme);
            }
        }

        // 6. Nodes (sorted deterministically by ID, with active/path/selected/hovered topmost)
        let mut nodes: Vec<&Node> = graph.nodes().collect();
        nodes.sort_by_key(|node| {
            let state_rank = if state.edge_draft.is_some_and(|(src, _, _)| src == node.id) {
                4
            } else if state.selected_node == Some(node.id) {
                3
            } else if matches!(
                state.node_highlights.get(&node.id),
                Some(NodeVisualState::Active | NodeVisualState::Path)
            ) {
                2
            } else if state.hovered_node == Some(node.id)
                || state.node_highlights.contains_key(&node.id)
            {
                1
            } else {
                0
            };
            (state_rank, node.id)
        });

        for node in nodes {
            let visual = if state.edge_draft.is_some_and(|(src, _, _)| src == node.id) {
                NodeVisualState::EdgeDraftSource
            } else if let Some(&algo_state) = state.node_highlights.get(&node.id) {
                algo_state
            } else if state.selected_node == Some(node.id) {
                NodeVisualState::Selected
            } else if state.hovered_node == Some(node.id) {
                NodeVisualState::Hovered
            } else {
                NodeVisualState::Default
            };
            self.draw_node(node, theme, visual);
        }

        ctx.restore();
        ctx.restore();
        Ok(())
    }

    fn draw_grid(&self, camera: &Camera, theme: &Theme) {
        let ctx = &self.ctx;
        let base_step = 40.0;
        let screen_step = base_step * camera.zoom;
        let world_step = if screen_step < 18.0 {
            base_step * 4.0
        } else if screen_step < 28.0 {
            base_step * 2.0
        } else {
            base_step
        };

        let (min_wx, min_wy) = camera.screen_to_world(0.0, 0.0);
        let (max_wx, max_wy) = camera.screen_to_world(self.css_width, self.css_height);

        let start_ix = (min_wx / world_step).floor() as i64 - 1;
        let end_ix = (max_wx / world_step).ceil() as i64 + 1;
        let start_iy = (min_wy / world_step).floor() as i64 - 1;
        let end_iy = (max_wy / world_step).ceil() as i64 + 1;

        ctx.set_line_width(1.0);

        // Minor lines
        ctx.begin_path();
        ctx.set_stroke_style_str(theme.grid_minor);
        for ix in start_ix..=end_ix {
            if ix % 4 == 0 {
                continue;
            }
            let (sx, _) = camera.world_to_screen(ix as f64 * world_step, 0.0);
            let x = sx.round() + 0.5;
            ctx.move_to(x, 0.0);
            ctx.line_to(x, self.css_height);
        }
        for iy in start_iy..=end_iy {
            if iy % 4 == 0 {
                continue;
            }
            let (_, sy) = camera.world_to_screen(0.0, iy as f64 * world_step);
            let y = sy.round() + 0.5;
            ctx.move_to(0.0, y);
            ctx.line_to(self.css_width, y);
        }
        ctx.stroke();

        // Major lines
        ctx.begin_path();
        ctx.set_stroke_style_str(theme.grid_major);
        for ix in start_ix..=end_ix {
            if ix % 4 != 0 || ix == 0 {
                continue;
            }
            let (sx, _) = camera.world_to_screen(ix as f64 * world_step, 0.0);
            let x = sx.round() + 0.5;
            ctx.move_to(x, 0.0);
            ctx.line_to(x, self.css_height);
        }
        for iy in start_iy..=end_iy {
            if iy % 4 != 0 || iy == 0 {
                continue;
            }
            let (_, sy) = camera.world_to_screen(0.0, iy as f64 * world_step);
            let y = sy.round() + 0.5;
            ctx.move_to(0.0, y);
            ctx.line_to(self.css_width, y);
        }
        ctx.stroke();

        // Origin axes
        let (ox, oy) = camera.world_to_screen(0.0, 0.0);
        ctx.begin_path();
        ctx.set_stroke_style_str(theme.axis_line);
        if ox >= 0.0 && ox <= self.css_width {
            let x = ox.round() + 0.5;
            ctx.move_to(x, 0.0);
            ctx.line_to(x, self.css_height);
        }
        if oy >= 0.0 && oy <= self.css_height {
            let y = oy.round() + 0.5;
            ctx.move_to(0.0, y);
            ctx.line_to(self.css_width, y);
        }
        ctx.stroke();
    }

    fn draw_edge(
        &self,
        edge: &Edge,
        geom: &EdgeGeometry,
        directed: bool,
        theme: &Theme,
        visual: EdgeVisualState,
    ) {
        let ctx = &self.ctx;
        let style = theme.edge_style(visual);

        ctx.save();
        ctx.set_stroke_style_str(style.stroke);
        ctx.set_line_width(style.width);
        ctx.set_line_cap("round");

        if geom.is_self_loop {
            ctx.begin_path();
            let _ = ctx.arc(
                geom.loop_center_x,
                geom.loop_center_y,
                geom.loop_radius,
                0.0,
                TAU,
            );
            ctx.stroke();

            if directed {
                // Arrowhead pointing down-left toward the node rim on the right side of the loop.
                let tip_angle = PI * 0.22;
                let tip_x = geom.loop_center_x + geom.loop_radius * tip_angle.cos();
                let tip_y = geom.loop_center_y + geom.loop_radius * tip_angle.sin();
                let tangent_angle = tip_angle - PI * 0.5;
                self.draw_arrowhead(tip_x, tip_y, tangent_angle, style.stroke, style.width);
            }
        } else {
            ctx.begin_path();
            ctx.move_to(geom.start_x, geom.start_y);
            ctx.quadratic_curve_to(geom.control_x, geom.control_y, geom.end_x, geom.end_y);
            ctx.stroke();

            if directed {
                let (tip_x, tip_y, angle) = compute_arrow_at_node_rim(geom, DEFAULT_NODE_RADIUS);
                self.draw_arrowhead(tip_x, tip_y, angle, style.stroke, style.width);
            }
        }

        self.draw_weight_badge(geom.label_x, geom.label_y, edge.weight, style);
        ctx.restore();
    }

    fn draw_draft_edge(&self, sx: f64, sy: f64, tx: f64, ty: f64, directed: bool, theme: &Theme) {
        let ctx = &self.ctx;
        ctx.save();
        ctx.set_stroke_style_str(theme.draft_edge);
        ctx.set_line_width(2.2);
        let dash = js_sys::Array::new();
        dash.push(&wasm_bindgen::JsValue::from_f64(7.0));
        dash.push(&wasm_bindgen::JsValue::from_f64(5.0));
        let _ = ctx.set_line_dash(&dash);

        ctx.begin_path();
        ctx.move_to(sx, sy);
        ctx.line_to(tx, ty);
        ctx.stroke();

        let _ = ctx.set_line_dash(&js_sys::Array::new());
        if directed {
            let dx = tx - sx;
            let dy = ty - sy;
            if dx * dx + dy * dy > 16.0 {
                let angle = dy.atan2(dx);
                self.draw_arrowhead(tx, ty, angle, theme.draft_edge, 2.2);
            }
        }
        ctx.restore();
    }

    fn draw_arrowhead(&self, tip_x: f64, tip_y: f64, angle: f64, color: &str, stroke_width: f64) {
        let ctx = &self.ctx;
        let head_len = 9.0 + stroke_width * 1.1;
        let spread = 0.42;

        let x1 = tip_x - head_len * (angle - spread).cos();
        let y1 = tip_y - head_len * (angle - spread).sin();
        let x2 = tip_x - head_len * (angle + spread).cos();
        let y2 = tip_y - head_len * (angle + spread).sin();

        ctx.begin_path();
        ctx.move_to(tip_x, tip_y);
        ctx.line_to(x1, y1);
        ctx.line_to(x2, y2);
        ctx.close_path();
        ctx.set_fill_style_str(color);
        ctx.fill();
    }

    fn draw_weight_badge(
        &self,
        cx: f64,
        cy: f64,
        weight: f64,
        style: crate::renderer::theme::EdgeStyle,
    ) {
        let ctx = &self.ctx;
        let text = format_weight(weight);
        ctx.set_font("600 11px ui-monospace, SFMono-Regular, Menlo, monospace");
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");

        let text_width = ctx
            .measure_text(&text)
            .map(|m| m.width())
            .unwrap_or_else(|_| text.len() as f64 * 6.5);
        let pad_x = 5.5;
        let width = (text_width + pad_x * 2.0).max(20.0);
        let height = 18.0;
        let x = cx - width * 0.5;
        let y = cy - height * 0.5;
        let r = 6.0;

        // Rounded rectangle pill
        ctx.begin_path();
        ctx.move_to(x + r, y);
        ctx.line_to(x + width - r, y);
        let _ = ctx.arc_to(x + width, y, x + width, y + r, r);
        ctx.line_to(x + width, y + height - r);
        let _ = ctx.arc_to(x + width, y + height, x + width - r, y + height, r);
        ctx.line_to(x + r, y + height);
        let _ = ctx.arc_to(x, y + height, x, y + height - r, r);
        ctx.line_to(x, y + r);
        let _ = ctx.arc_to(x, y, x + r, y, r);
        ctx.close_path();

        ctx.set_fill_style_str(style.badge_bg);
        ctx.fill();
        ctx.set_line_width(1.0);
        ctx.set_stroke_style_str(style.badge_border);
        ctx.stroke();

        ctx.set_fill_style_str(style.badge_text);
        let _ = ctx.fill_text(&text, cx, cy + 0.5);
    }

    fn draw_node(&self, node: &Node, theme: &Theme, visual: NodeVisualState) {
        let ctx = &self.ctx;
        let style = theme.node_style(visual);

        ctx.save();

        // Outer halo for hover / selection / draft source
        if let Some(halo) = style.halo {
            ctx.begin_path();
            let _ = ctx.arc(node.x, node.y, DEFAULT_NODE_RADIUS + 6.0, 0.0, TAU);
            ctx.set_fill_style_str(halo);
            ctx.fill();
        }

        // Main circle
        ctx.begin_path();
        let _ = ctx.arc(node.x, node.y, DEFAULT_NODE_RADIUS, 0.0, TAU);
        ctx.set_fill_style_str(style.fill);
        ctx.fill();
        ctx.set_line_width(style.stroke_width);
        ctx.set_stroke_style_str(style.stroke);
        ctx.stroke();

        // Centered label
        ctx.set_fill_style_str(style.text);
        let font_size = if node.label.len() > 5 {
            11
        } else if node.label.len() > 3 {
            12
        } else {
            14
        };
        ctx.set_font(&format!(
            "600 {font_size}px Inter, system-ui, -apple-system, sans-serif"
        ));
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        let label = truncate_label(&node.label, 8);
        let _ = ctx.fill_text(&label, node.x, node.y + 0.5);

        ctx.restore();
    }
}

/// Finds the arrowhead tip and tangent angle where a quadratic Bézier edge enters the target node.
fn compute_arrow_at_node_rim(geom: &EdgeGeometry, node_radius: f64) -> (f64, f64, f64) {
    let target_dist = node_radius + 2.0;
    // Approximate intersection by sampling backward from t = 1.0 toward t = 0.0.
    const SAMPLES: usize = 32;
    let mut tip_t = 1.0;
    for i in 1..=SAMPLES {
        let t = 1.0 - (i as f64 / SAMPLES as f64);
        let (qx, qy) = eval_quad(geom, t);
        let dist = ((qx - geom.end_x).powi(2) + (qy - geom.end_y).powi(2)).sqrt();
        if dist >= target_dist {
            tip_t = t;
            break;
        }
    }

    let (tip_x, tip_y) = eval_quad(geom, tip_t);
    // Tangent derivative of quadratic Bézier at `tip_t`.
    let inv = 1.0 - tip_t;
    let dx =
        2.0 * inv * (geom.control_x - geom.start_x) + 2.0 * tip_t * (geom.end_x - geom.control_x);
    let dy =
        2.0 * inv * (geom.control_y - geom.start_y) + 2.0 * tip_t * (geom.end_y - geom.control_y);
    let angle = dy.atan2(dx);
    (tip_x, tip_y, angle)
}

fn eval_quad(geom: &EdgeGeometry, t: f64) -> (f64, f64) {
    let inv = 1.0 - t;
    let x = inv * inv * geom.start_x + 2.0 * inv * t * geom.control_x + t * t * geom.end_x;
    let y = inv * inv * geom.start_y + 2.0 * inv * t * geom.control_y + t * t * geom.end_y;
    (x, y)
}

fn format_weight(weight: f64) -> String {
    if weight.fract().abs() < 1e-9 {
        format!("{}", weight.round() as i64)
    } else {
        let formatted = format!("{weight:.2}");
        formatted
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

fn truncate_label(label: &str, max_chars: usize) -> String {
    if label.chars().count() <= max_chars {
        label.to_string()
    } else {
        let prefix: String = label.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{prefix}…")
    }
}
