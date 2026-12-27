//! 2D camera and coordinate transformations (world <-> screen, pan, and zoom).

use graph_studio_core::structures::graph::Graph;

/// Minimum allowed zoom factor.
pub const MIN_ZOOM: f64 = 0.2;
/// Maximum allowed zoom factor.
pub const MAX_ZOOM: f64 = 4.0;
/// Default zoom factor.
pub const DEFAULT_ZOOM: f64 = 1.0;

/// 2D orthographic camera transforming between world coordinates and canvas CSS pixels.
///
/// Screen coordinates are computed as:
/// `screen_x = world_x * zoom + pan_x`
/// `screen_y = world_y * zoom + pan_y`
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    pub pan_x: f64,
    pub pan_y: f64,
    pub zoom: f64,
    pub viewport_width: f64,
    pub viewport_height: f64,
}

impl Camera {
    /// Creates a camera centered on world origin `(0, 0)` for the given viewport size.
    pub fn new(viewport_width: f64, viewport_height: f64) -> Self {
        let width = sanitize_dimension(viewport_width);
        let height = sanitize_dimension(viewport_height);
        Self {
            pan_x: width * 0.5,
            pan_y: height * 0.5,
            zoom: DEFAULT_ZOOM,
            viewport_width: width,
            viewport_height: height,
        }
    }

    /// Updates the viewport dimensions while keeping the world point at the center stationary.
    pub fn set_viewport(&mut self, width: f64, height: f64) {
        let new_width = sanitize_dimension(width);
        let new_height = sanitize_dimension(height);
        let dx = (new_width - self.viewport_width) * 0.5;
        let dy = (new_height - self.viewport_height) * 0.5;
        self.pan_x += dx;
        self.pan_y += dy;
        self.viewport_width = new_width;
        self.viewport_height = new_height;
    }

    /// Converts a world-space point into screen-space CSS pixels.
    pub fn world_to_screen(&self, wx: f64, wy: f64) -> (f64, f64) {
        (wx * self.zoom + self.pan_x, wy * self.zoom + self.pan_y)
    }

    /// Converts a screen-space CSS pixel coordinate into world space.
    pub fn screen_to_world(&self, sx: f64, sy: f64) -> (f64, f64) {
        ((sx - self.pan_x) / self.zoom, (sy - self.pan_y) / self.zoom)
    }

    /// Translates the camera by a delta expressed in screen-space CSS pixels.
    pub fn pan_by(&mut self, dx: f64, dy: f64) {
        if dx.is_finite() {
            self.pan_x += dx;
        }
        if dy.is_finite() {
            self.pan_y += dy;
        }
    }

    /// Multiplies the zoom by `factor`, keeping the world point under `(screen_x, screen_y)` fixed.
    pub fn zoom_at(&mut self, screen_x: f64, screen_y: f64, factor: f64) -> bool {
        if !factor.is_finite() || factor <= 0.0 {
            return false;
        }
        let target_zoom = clamp_zoom(self.zoom * factor);
        if (target_zoom - self.zoom).abs() < f64::EPSILON {
            return false;
        }
        let (wx, wy) = self.screen_to_world(screen_x, screen_y);
        self.zoom = target_zoom;
        self.pan_x = screen_x - wx * self.zoom;
        self.pan_y = screen_y - wy * self.zoom;
        true
    }

    /// Zooms around the center of the viewport by `factor`.
    pub fn zoom_center(&mut self, factor: f64) -> bool {
        self.zoom_at(
            self.viewport_width * 0.5,
            self.viewport_height * 0.5,
            factor,
        )
    }

    /// Sets zoom to an explicit value clamped to `[MIN_ZOOM, MAX_ZOOM]` around viewport center.
    pub fn set_zoom(&mut self, zoom: f64) -> bool {
        if !zoom.is_finite() || zoom <= 0.0 {
            return false;
        }
        self.zoom_center(zoom / self.zoom)
    }

    /// Resets pan and zoom so world origin `(0, 0)` is centered at `100%`.
    pub fn reset(&mut self) {
        self.zoom = DEFAULT_ZOOM;
        self.pan_x = self.viewport_width * 0.5;
        self.pan_y = self.viewport_height * 0.5;
    }

    /// Fits all graph nodes inside the viewport with the given world-space padding.
    ///
    /// If the graph is empty, resets the camera to the default centered view.
    pub fn fit_to_graph(&mut self, graph: &Graph, padding: f64) {
        let mut nodes = graph.nodes();
        let Some(first) = nodes.next() else {
            self.reset();
            return;
        };

        let mut min_x = first.x;
        let mut max_x = first.x;
        let mut min_y = first.y;
        let mut max_y = first.y;

        for node in nodes {
            min_x = min_x.min(node.x);
            max_x = max_x.max(node.x);
            min_y = min_y.min(node.y);
            max_y = max_y.max(node.y);
        }

        let pad = padding.max(0.0);
        let content_w = (max_x - min_x + pad * 2.0).max(1.0);
        let content_h = (max_y - min_y + pad * 2.0).max(1.0);
        let center_x = (min_x + max_x) * 0.5;
        let center_y = (min_y + max_y) * 0.5;

        let scale_x = self.viewport_width / content_w;
        let scale_y = self.viewport_height / content_h;
        let next_zoom = if graph.node_count() == 1 {
            DEFAULT_ZOOM
        } else {
            clamp_zoom(scale_x.min(scale_y).min(1.5))
        };

        self.zoom = next_zoom;
        self.pan_x = self.viewport_width * 0.5 - center_x * self.zoom;
        self.pan_y = self.viewport_height * 0.5 - center_y * self.zoom;
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self::new(800.0, 600.0)
    }
}

/// Clamps a zoom factor to `[MIN_ZOOM, MAX_ZOOM]`.
pub fn clamp_zoom(zoom: f64) -> f64 {
    zoom.clamp(MIN_ZOOM, MAX_ZOOM)
}

fn sanitize_dimension(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_and_screen_roundtrip() {
        let mut cam = Camera::new(1000.0, 600.0);
        cam.pan_by(45.0, -30.0);
        cam.zoom_at(320.0, 200.0, 1.8);

        let (sx, sy) = cam.world_to_screen(120.5, -80.25);
        let (wx, wy) = cam.screen_to_world(sx, sy);

        assert!((wx - 120.5).abs() < 1e-9);
        assert!((wy - (-80.25)).abs() < 1e-9);
    }

    #[test]
    fn zoom_at_keeps_anchor_point_fixed() {
        let mut cam = Camera::new(800.0, 600.0);
        let anchor_sx = 250.0;
        let anchor_sy = 175.0;
        let before = cam.screen_to_world(anchor_sx, anchor_sy);

        assert!(cam.zoom_at(anchor_sx, anchor_sy, 2.0));
        let after = cam.screen_to_world(anchor_sx, anchor_sy);

        assert!((before.0 - after.0).abs() < 1e-9);
        assert!((before.1 - after.1).abs() < 1e-9);
    }

    #[test]
    fn zoom_clamps_to_limits() {
        let mut cam = Camera::new(800.0, 600.0);
        cam.zoom_center(100.0);
        assert_eq!(cam.zoom, MAX_ZOOM);

        cam.zoom_center(0.001);
        assert_eq!(cam.zoom, MIN_ZOOM);
    }

    #[test]
    fn fit_to_graph_centers_nodes() {
        let mut graph = Graph::new(false);
        graph.add_node("A", 100.0, 100.0);
        graph.add_node("B", 300.0, 100.0);

        let mut cam = Camera::new(800.0, 600.0);
        cam.fit_to_graph(&graph, 80.0);

        let (sx, sy) = cam.world_to_screen(200.0, 100.0);
        assert!((sx - 400.0).abs() < 1e-6);
        assert!((sy - 300.0).abs() < 1e-6);
    }
}
