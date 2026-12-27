//! Integration tests for graph operations and JSON serialization.

use graph_studio_core::io::serialization::{
    export_graph_json, import_graph_json, GraphDocument, GraphMetadata, SerializationError,
    SCHEMA_VERSION,
};
use graph_studio_core::structures::graph::{Edge, EdgeId, Graph, GraphError, Node, NodeId};

#[test]
fn node_crud_and_monotonic_ids() {
    let mut graph = Graph::new(false);
    assert!(graph.is_empty());

    let a = graph.add_node("A", 10.0, 20.0);
    let b = graph.add_node("B", 30.0, 40.0);
    let c = graph.add_node("C", 50.0, 60.0);
    assert_eq!(graph.node_count(), 3);
    assert!(!graph.is_empty());

    assert_eq!(graph.node(b).unwrap().label, "B");
    graph.update_node(b, "B2", 35.0, 45.0).unwrap();
    assert_eq!(graph.node(b).unwrap().label, "B2");
    assert_eq!(graph.node(b).unwrap().x, 35.0);

    graph.set_node_label(a, "Start").unwrap();
    graph.set_node_position(a, 0.0, 0.0).unwrap();
    assert_eq!(graph.node(a).unwrap().label, "Start");
    assert_eq!(graph.node(a).unwrap().y, 0.0);

    // Deleting a node must not cause future IDs to collide with existing nodes.
    let removed = graph.remove_node(b).unwrap();
    assert_eq!(removed.id, b);
    assert_eq!(graph.node_count(), 2);
    assert!(!graph.contains_node(b));

    let d = graph.add_node("D", 70.0, 80.0);
    assert!(d.0 > c.0);
    assert_eq!(graph.node_count(), 3);
    assert!(graph.contains_node(c));
    assert_eq!(graph.node(d).unwrap().label, "D");

    assert_eq!(graph.remove_node(b), Err(GraphError::NodeNotFound(b)));
}

#[test]
fn undirected_edges_neighbors_and_cleanup() {
    let mut graph = Graph::new(false);
    let a = graph.add_node("A", 0.0, 0.0);
    let b = graph.add_node("B", 100.0, 0.0);
    let c = graph.add_node("C", 50.0, 80.0);

    let ab = graph.add_edge(a, b, 2.5).unwrap();
    let bc = graph.add_edge(b, c, 3.0).unwrap();
    let aa = graph.add_edge(a, a, 1.0).unwrap();

    assert_eq!(graph.edge_count(), 3);
    assert!(graph.has_edge(a, b));
    assert!(graph.has_edge(b, a));
    assert!(graph.has_edge(a, a));
    assert!(!graph.has_edge(a, c));

    // Self-loop should only appear once in A's adjacency list.
    assert_eq!(graph.degree(a), Some(2));
    assert_eq!(graph.degree(b), Some(2));
    assert_eq!(graph.degree(c), Some(1));

    let mut neighbors_b = graph.neighbors(b).unwrap();
    neighbors_b.sort_by_key(|(n, _)| *n);
    assert_eq!(neighbors_b, vec![(a, ab), (c, bc)]);

    graph.set_edge_weight(ab, 9.0).unwrap();
    assert_eq!(graph.edge(ab).unwrap().weight, 9.0);

    // Removing B must remove both incident edges and update A and C adjacency lists.
    graph.remove_node(b).unwrap();
    assert_eq!(graph.edge_count(), 1);
    assert!(!graph.contains_edge(ab));
    assert!(!graph.contains_edge(bc));
    assert!(graph.contains_edge(aa));
    assert_eq!(graph.degree(a), Some(1));
    assert_eq!(graph.degree(c), Some(0));
}

#[test]
fn directed_edges_and_incoming_cleanup() {
    let mut graph = Graph::new(true);
    let a = graph.add_node("A", 0.0, 0.0);
    let b = graph.add_node("B", 10.0, 0.0);
    let c = graph.add_node("C", 20.0, 0.0);

    let ab = graph.add_edge(a, b, 1.0).unwrap();
    let _cb = graph.add_edge(c, b, 2.0).unwrap();
    let _bc = graph.add_edge(b, c, 3.0).unwrap();

    assert!(graph.has_edge(a, b));
    assert!(!graph.has_edge(b, a));
    assert_eq!(graph.degree(a), Some(1));
    assert_eq!(graph.degree(b), Some(1));
    assert_eq!(graph.neighbors(a).unwrap(), vec![(b, ab)]);

    // Removing B must also remove incoming edges A -> B and C -> B.
    graph.remove_node(b).unwrap();
    assert_eq!(graph.edge_count(), 0);
    assert_eq!(graph.degree(a), Some(0));
    assert_eq!(graph.degree(c), Some(0));
    assert!(graph.incident_edges(b).is_none());
}

#[test]
fn parallel_edges_and_remove_edge() {
    let mut graph = Graph::new(false);
    let a = graph.add_node("A", 0.0, 0.0);
    let b = graph.add_node("B", 1.0, 1.0);

    let e1 = graph.add_edge(a, b, 1.0).unwrap();
    let e2 = graph.add_edge(a, b, 4.0).unwrap();
    assert_ne!(e1, e2);
    assert_eq!(graph.edge_count(), 2);
    assert_eq!(graph.degree(a), Some(2));
    assert_eq!(graph.degree(b), Some(2));

    let removed = graph.remove_edge(e1).unwrap();
    assert_eq!(removed.id, e1);
    assert_eq!(graph.edge_count(), 1);
    assert!(graph.has_edge(a, b));
    assert_eq!(graph.degree(a), Some(1));
    assert_eq!(graph.degree(b), Some(1));
    assert_eq!(graph.remove_edge(e1), Err(GraphError::EdgeNotFound(e1)));
}

#[test]
fn validation_errors() {
    let mut graph = Graph::new(true);
    let a = graph.add_node("A", 0.0, 0.0);
    let missing = NodeId(999);

    assert!(matches!(
        graph.try_add_node("Bad", f64::NAN, 0.0),
        Err(GraphError::InvalidCoordinates { .. })
    ));
    assert_eq!(
        graph.set_node_position(a, f64::INFINITY, 1.0),
        Err(GraphError::InvalidCoordinates {
            x: f64::INFINITY,
            y: 1.0
        })
    );
    assert_eq!(
        graph.add_edge(a, missing, 1.0),
        Err(GraphError::NodeNotFound(missing))
    );
    assert_eq!(
        graph.add_edge(missing, a, 1.0),
        Err(GraphError::NodeNotFound(missing))
    );
    assert!(matches!(
        graph.add_edge(a, a, f64::NAN),
        Err(GraphError::InvalidWeight(_))
    ));
    assert_eq!(
        graph.add_edge(a, a, f64::NEG_INFINITY),
        Err(GraphError::InvalidWeight(f64::NEG_INFINITY))
    );
    assert_eq!(
        graph.set_edge_weight(EdgeId(42), 1.0),
        Err(GraphError::EdgeNotFound(EdgeId(42)))
    );
}

#[test]
fn clear_empties_graph() {
    let mut graph = Graph::new(false);
    let a = graph.add_node("A", 0.0, 0.0);
    let b = graph.add_node("B", 1.0, 0.0);
    graph.add_edge(a, b, 5.0).unwrap();

    graph.clear();
    assert!(graph.is_empty());
    assert_eq!(graph.node_count(), 0);
    assert_eq!(graph.edge_count(), 0);
}

#[test]
fn json_serialization_roundtrip_and_id_preservation() {
    let mut graph = Graph::new(true);
    let a = graph.add_node("A", 10.0, 20.0);
    let b = graph.add_node("B", 30.0, 40.0);
    let c = graph.add_node("C", 50.0, 60.0);
    graph.remove_node(b).unwrap();
    let e = graph.add_edge(a, c, 7.5).unwrap();

    let metadata = GraphMetadata {
        name: Some("Sample DAG".to_string()),
        description: Some("Phase 1 test graph".to_string()),
    };

    let json = export_graph_json(&graph, metadata.clone()).unwrap();
    let (mut restored, restored_meta) = import_graph_json(&json).unwrap();

    assert_eq!(restored_meta, metadata);
    assert!(restored.directed);
    assert_eq!(restored.node_count(), 2);
    assert_eq!(restored.edge_count(), 1);
    assert!(restored.has_edge(a, c));
    assert_eq!(restored.edge(e).unwrap().weight, 7.5);

    // Next generated IDs must stay strictly above restored IDs.
    let next_n = restored.add_node("New", 0.0, 0.0);
    assert!(next_n.0 > c.0);
}

#[test]
fn json_validation_and_from_parts_errors() {
    let doc = GraphDocument {
        version: SCHEMA_VERSION + 1,
        directed: false,
        metadata: GraphMetadata::default(),
        nodes: vec![],
        edges: vec![],
    };
    assert!(matches!(
        doc.into_graph(),
        Err(SerializationError::UnsupportedVersion { .. })
    ));

    let dup_node = Graph::from_parts(
        false,
        vec![
            Node {
                id: NodeId(1),
                label: "A".to_string(),
                x: 0.0,
                y: 0.0,
            },
            Node {
                id: NodeId(1),
                label: "B".to_string(),
                x: 1.0,
                y: 1.0,
            },
        ],
        vec![],
    );
    assert_eq!(
        dup_node.unwrap_err(),
        GraphError::DuplicateNodeId(NodeId(1))
    );

    let dangling = Graph::from_parts(
        true,
        vec![Node {
            id: NodeId(0),
            label: "A".to_string(),
            x: 0.0,
            y: 0.0,
        }],
        vec![Edge {
            id: EdgeId(0),
            source: NodeId(0),
            target: NodeId(99),
            weight: 1.0,
        }],
    );
    assert_eq!(dangling.unwrap_err(), GraphError::NodeNotFound(NodeId(99)));

    let minimal_json = r#"{"version":1,"directed":false,"nodes":[],"edges":[]}"#;
    let (empty, meta) = import_graph_json(minimal_json).unwrap();
    assert!(empty.is_empty());
    assert_eq!(meta, GraphMetadata::default());
}
