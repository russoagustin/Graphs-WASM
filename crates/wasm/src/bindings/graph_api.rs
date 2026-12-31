//! Bindings for manipulating graphs and snapshots from JS/TS.

use crate::error::StudioError;
use crate::interaction::tools::{Selection, Tool};
use crate::renderer::theme::ThemeKind;
use crate::GraphStudio;
use graph_studio_core::io::serialization::{
    export_graph_json, import_graph_json, GraphDocument, GraphMetadata,
};
use graph_studio_core::structures::graph::{Edge, EdgeId, Graph, Node, NodeId};
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// Serializable snapshot pushed to the TypeScript UI on state changes.
#[derive(Debug, Clone, Serialize)]
pub struct StudioSnapshot {
    pub directed: bool,
    pub metadata: GraphMetadata,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub node_count: usize,
    pub edge_count: usize,
    pub selection: Selection,
    pub tool: Tool,
    pub theme: ThemeKind,
    pub default_edge_weight: f64,
    pub zoom: f64,
    pub pan_x: f64,
    pub pan_y: f64,
    pub is_panning: bool,
}

#[wasm_bindgen]
impl GraphStudio {
    /// Adds a node at world coordinates `(x, y)` and returns its numeric ID.
    pub fn create_node(&mut self, label: &str, x: f64, y: f64) -> Result<u32, JsValue> {
        let id = self
            .graph
            .try_add_node(label, x, y)
            .map_err(StudioError::from)?;
        self.runner.clear();
        self.controller.selection = Selection::Node(id);
        self.render_if_attached()?;
        Ok(id.0)
    }

    /// Updates a node's label and world position.
    pub fn update_node(&mut self, id: u32, label: &str, x: f64, y: f64) -> Result<(), JsValue> {
        self.graph
            .update_node(NodeId(id), label, x, y)
            .map_err(StudioError::from)?;
        self.render_if_attached()?;
        Ok(())
    }

    /// Updates only a node's label.
    pub fn set_node_label(&mut self, id: u32, label: &str) -> Result<(), JsValue> {
        self.graph
            .set_node_label(NodeId(id), label)
            .map_err(StudioError::from)?;
        self.render_if_attached()?;
        Ok(())
    }

    /// Updates only a node's world position.
    pub fn set_node_position(&mut self, id: u32, x: f64, y: f64) -> Result<(), JsValue> {
        self.graph
            .set_node_position(NodeId(id), x, y)
            .map_err(StudioError::from)?;
        self.render_if_attached()?;
        Ok(())
    }

    /// Removes a node and all incident edges.
    pub fn remove_node(&mut self, id: u32) -> Result<(), JsValue> {
        self.graph
            .remove_node(NodeId(id))
            .map_err(StudioError::from)?;
        self.runner.clear();
        self.controller.prune_selection(&self.graph);
        self.render_if_attached()?;
        Ok(())
    }

    /// Adds an edge between two nodes and returns its numeric ID.
    pub fn create_edge(&mut self, source: u32, target: u32, weight: f64) -> Result<u32, JsValue> {
        let id = self
            .graph
            .add_edge(NodeId(source), NodeId(target), weight)
            .map_err(StudioError::from)?;
        self.runner.clear();
        self.controller.selection = Selection::Edge(id);
        self.render_if_attached()?;
        Ok(id.0)
    }

    /// Updates an edge's numeric weight.
    pub fn set_edge_weight(&mut self, id: u32, weight: f64) -> Result<(), JsValue> {
        self.graph
            .set_edge_weight(EdgeId(id), weight)
            .map_err(StudioError::from)?;
        self.runner.clear();
        self.render_if_attached()?;
        Ok(())
    }

    /// Removes an edge by ID.
    pub fn remove_edge(&mut self, id: u32) -> Result<(), JsValue> {
        self.graph
            .remove_edge(EdgeId(id))
            .map_err(StudioError::from)?;
        self.runner.clear();
        self.controller.prune_selection(&self.graph);
        self.render_if_attached()?;
        Ok(())
    }

    /// Deletes the currently selected node or edge, returning whether anything changed.
    pub fn delete_selected(&mut self) -> Result<bool, JsValue> {
        let outcome = self.controller.delete_selection(&mut self.graph);
        if outcome.graph_changed {
            self.runner.clear();
        }
        if outcome.needs_redraw {
            self.render_if_attached()?;
        }
        Ok(outcome.graph_changed)
    }

    /// Switches between directed and undirected mode while preserving nodes, edges, and IDs.
    pub fn set_directed(&mut self, directed: bool) -> Result<(), JsValue> {
        if self.graph.directed == directed {
            return Ok(());
        }
        let mut nodes: Vec<Node> = self.graph.nodes().cloned().collect();
        nodes.sort_by_key(|n| n.id);
        let mut edges: Vec<Edge> = self.graph.edges().cloned().collect();
        edges.sort_by_key(|e| e.id);

        self.graph = Graph::from_parts(directed, nodes, edges).map_err(StudioError::from)?;
        self.runner.clear();
        self.render_if_attached()?;
        Ok(())
    }

    /// Removes all nodes and edges from the graph.
    pub fn clear_graph(&mut self) -> Result<(), JsValue> {
        self.graph = Graph::new(self.graph.directed);
        self.metadata = GraphMetadata::default();
        self.runner.clear();
        self.controller.reset_state(0);
        self.render_if_attached()?;
        Ok(())
    }

    /// Replaces the current graph with a clean weighted sample graph and fits the view.
    pub fn load_sample_graph(&mut self) -> Result<(), JsValue> {
        let mut graph = Graph::new(true);
        let a = graph.add_node("A", -220.0, -40.0);
        let b = graph.add_node("B", -60.0, -140.0);
        let c = graph.add_node("C", -60.0, 90.0);
        let d = graph.add_node("D", 110.0, -110.0);
        let e = graph.add_node("E", 110.0, 110.0);
        let f = graph.add_node("F", 260.0, 0.0);

        let _ = graph.add_edge(a, b, 4.0);
        let _ = graph.add_edge(a, c, 2.0);
        let _ = graph.add_edge(b, c, 1.0);
        let _ = graph.add_edge(b, d, 5.0);
        let _ = graph.add_edge(c, d, 8.0);
        let _ = graph.add_edge(c, e, 10.0);
        let _ = graph.add_edge(d, e, 2.0);
        let _ = graph.add_edge(d, f, 6.0);
        let _ = graph.add_edge(e, f, 3.0);

        self.graph = graph;
        self.metadata = GraphMetadata {
            name: Some("Sample Weighted Graph".into()),
            description: Some("Starter graph for editing and shortest-path exploration.".into()),
        };
        self.runner.clear();
        self.controller.reset_state(6);
        self.camera.fit_to_graph(&self.graph, 90.0);
        self.render_if_attached()?;
        Ok(())
    }

    /// Exports the graph using the versioned JSON schema from `graph-studio-core`.
    pub fn export_json(&self, pretty: bool) -> Result<String, JsValue> {
        if pretty {
            GraphDocument::from_graph(&self.graph, self.metadata.clone())
                .to_json_pretty()
                .map_err(|err| JsValue::from(StudioError::from(err)))
        } else {
            export_graph_json(&self.graph, self.metadata.clone())
                .map_err(|err| JsValue::from(StudioError::from(err)))
        }
    }

    /// Imports and validates a JSON graph document, replacing the current graph and fitting view.
    pub fn import_json(&mut self, json: &str) -> Result<(), JsValue> {
        let (graph, metadata) =
            import_graph_json(json).map_err(|err| JsValue::from(StudioError::from(err)))?;
        let next_label = graph.node_count() as u32;
        self.graph = graph;
        self.metadata = metadata;
        self.runner.clear();
        self.controller.reset_state(next_label);
        self.camera.fit_to_graph(&self.graph, 90.0);
        self.render_if_attached()?;
        Ok(())
    }

    /// Returns a lightweight JS snapshot of the graph, camera, selection, and active tool.
    pub fn get_snapshot(&self) -> Result<JsValue, JsValue> {
        let mut nodes: Vec<Node> = self.graph.nodes().cloned().collect();
        nodes.sort_by_key(|n| n.id);
        let mut edges: Vec<Edge> = self.graph.edges().cloned().collect();
        edges.sort_by_key(|e| e.id);

        let snapshot = StudioSnapshot {
            directed: self.graph.directed,
            metadata: self.metadata.clone(),
            node_count: nodes.len(),
            edge_count: edges.len(),
            nodes,
            edges,
            selection: self.controller.selection,
            tool: self.controller.tool,
            theme: self.theme_kind,
            default_edge_weight: self.controller.default_edge_weight,
            zoom: self.camera.zoom,
            pan_x: self.camera.pan_x,
            pan_y: self.camera.pan_y,
            is_panning: self.controller.is_panning(),
        };
        Self::to_js(&snapshot)
    }
}
