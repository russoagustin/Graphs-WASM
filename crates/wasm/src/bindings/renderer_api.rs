//! Bindings for controlling the canvas, camera, theme, tools, and input events.

use crate::error::StudioError;
use crate::interaction::tools::Tool;
use crate::renderer::canvas::CanvasRenderer;
use crate::renderer::theme::ThemeKind;
use crate::GraphStudio;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

#[wasm_bindgen]
impl GraphStudio {
    /// Binds an HTML `<canvas>` element to the renderer and draws the initial frame.
    pub fn attach_canvas(
        &mut self,
        canvas: HtmlCanvasElement,
        width: f64,
        height: f64,
        dpr: f64,
    ) -> Result<(), JsValue> {
        let mut renderer = CanvasRenderer::new(canvas)?;
        renderer.resize(width, height, dpr)?;
        self.renderer = Some(renderer);
        self.camera.set_viewport(width, height);
        self.camera.fit_to_graph(&self.graph, 90.0);
        self.render_if_attached()?;
        Ok(())
    }

    /// Updates canvas buffer size and camera viewport after a container resize.
    pub fn resize(&mut self, width: f64, height: f64, dpr: f64) -> Result<(), JsValue> {
        self.camera.set_viewport(width, height);
        if let Some(renderer) = &mut self.renderer {
            renderer.resize(width, height, dpr)?;
        }
        self.render_if_attached()?;
        Ok(())
    }

    /// Forces a redraw of the canvas.
    pub fn render(&self) -> Result<(), JsValue> {
        self.render_if_attached()?;
        Ok(())
    }

    /// Switches the rendering theme (`"light"` or `"dark"`).
    pub fn set_theme(&mut self, theme: &str) -> Result<(), JsValue> {
        let next = ThemeKind::parse(theme)?;
        if self.theme_kind != next {
            self.theme_kind = next;
            self.render_if_attached()?;
        }
        Ok(())
    }

    /// Switches the active editing tool (`select`, `add_node`, `add_edge`, `move`, `delete`, `pan`).
    pub fn set_tool(&mut self, tool: &str) -> Result<(), JsValue> {
        let next = Tool::parse(tool)?;
        let outcome = self.controller.set_tool(next);
        if outcome.needs_redraw {
            self.render_if_attached()?;
        }
        Ok(())
    }

    /// Sets the default weight used when creating new edges with the `add_edge` tool.
    pub fn set_default_edge_weight(&mut self, weight: f64) -> Result<(), JsValue> {
        if !self.controller.set_default_edge_weight(weight) {
            return Err(StudioError::InvalidInput("edge weight must be finite".into()).into());
        }
        Ok(())
    }

    /// Zooms in around the viewport center.
    pub fn zoom_in(&mut self) -> Result<(), JsValue> {
        if self.camera.zoom_center(1.2) {
            self.render_if_attached()?;
        }
        Ok(())
    }

    /// Zooms out around the viewport center.
    pub fn zoom_out(&mut self) -> Result<(), JsValue> {
        if self.camera.zoom_center(1.0 / 1.2) {
            self.render_if_attached()?;
        }
        Ok(())
    }

    /// Resets the camera to origin `(0, 0)` at `100%` zoom.
    pub fn reset_view(&mut self) -> Result<(), JsValue> {
        self.camera.reset();
        self.render_if_attached()?;
        Ok(())
    }

    /// Adjusts camera pan and zoom to frame the entire graph inside the viewport.
    pub fn fit_view(&mut self) -> Result<(), JsValue> {
        self.camera.fit_to_graph(&self.graph, 90.0);
        self.render_if_attached()?;
        Ok(())
    }

    /// Forwards a pointer-down event (coordinates in canvas-local CSS pixels).
    pub fn pointer_down(&mut self, x: f64, y: f64, button: i16) -> Result<JsValue, JsValue> {
        let outcome = self
            .controller
            .on_pointer_down(x, y, button, &mut self.graph, &self.camera);
        if outcome.graph_changed {
            self.runner.clear();
        }
        if outcome.needs_redraw {
            self.render_if_attached()?;
        }
        Self::to_js(&outcome)
    }

    /// Forwards a pointer-move event (coordinates in canvas-local CSS pixels).
    pub fn pointer_move(&mut self, x: f64, y: f64) -> Result<JsValue, JsValue> {
        let outcome = self
            .controller
            .on_pointer_move(x, y, &mut self.graph, &mut self.camera);
        if outcome.needs_redraw {
            self.render_if_attached()?;
        }
        Self::to_js(&outcome)
    }

    /// Forwards a pointer-up event.
    pub fn pointer_up(&mut self, button: i16) -> Result<JsValue, JsValue> {
        let outcome = self.controller.on_pointer_up(button);
        if outcome.needs_redraw {
            self.render_if_attached()?;
        }
        Self::to_js(&outcome)
    }

    /// Forwards a pointer-leave event.
    pub fn pointer_leave(&mut self) -> Result<JsValue, JsValue> {
        let outcome = self.controller.on_pointer_leave();
        if outcome.needs_redraw {
            self.render_if_attached()?;
        }
        Self::to_js(&outcome)
    }

    /// Forwards a mouse wheel event (coordinates in canvas-local CSS pixels).
    pub fn wheel(&mut self, x: f64, y: f64, delta_y: f64) -> Result<JsValue, JsValue> {
        let outcome = self.controller.on_wheel(x, y, delta_y, &mut self.camera);
        if outcome.needs_redraw {
            self.render_if_attached()?;
        }
        Self::to_js(&outcome)
    }

    /// Forwards a keyboard key-down event.
    pub fn key_down(&mut self, key: &str) -> Result<JsValue, JsValue> {
        let outcome = self.controller.on_key_down(key, &mut self.graph);
        if outcome.graph_changed {
            self.runner.clear();
        }
        if outcome.needs_redraw {
            self.render_if_attached()?;
        }
        Self::to_js(&outcome)
    }

    /// Forwards a keyboard key-up event.
    pub fn key_up(&mut self, key: &str) -> Result<JsValue, JsValue> {
        let outcome = self.controller.on_key_up(key);
        if outcome.needs_redraw {
            self.render_if_attached()?;
        }
        Self::to_js(&outcome)
    }
}
