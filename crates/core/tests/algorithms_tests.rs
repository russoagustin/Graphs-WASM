//! Integration tests for algorithms (`BFS`, `DFS`, `Dijkstra`) and execution traces (`Runner`).

use graph_studio_core::algorithms::{catalog, run_algorithm, AlgorithmError, AlgorithmParams};
use graph_studio_core::execution::{EdgeState, NodeState, Runner};
use graph_studio_core::structures::graph::{Graph, NodeId};

fn sample_weighted_graph() -> (Graph, NodeId, NodeId, NodeId, NodeId, NodeId, NodeId) {
    let mut graph = Graph::new(true);
    let a = graph.add_node("A", 0.0, 0.0);
    let b = graph.add_node("B", 1.0, -1.0);
    let c = graph.add_node("C", 1.0, 1.0);
    let d = graph.add_node("D", 2.0, -1.0);
    let e = graph.add_node("E", 2.0, 1.0);
    let f = graph.add_node("F", 3.0, 0.0);

    graph.add_edge(a, b, 4.0).unwrap();
    graph.add_edge(a, c, 2.0).unwrap();
    graph.add_edge(b, c, 1.0).unwrap();
    graph.add_edge(b, d, 5.0).unwrap();
    graph.add_edge(c, d, 8.0).unwrap();
    graph.add_edge(c, e, 10.0).unwrap();
    graph.add_edge(d, e, 2.0).unwrap();
    graph.add_edge(d, f, 6.0).unwrap();
    graph.add_edge(e, f, 3.0).unwrap();

    (graph, a, b, c, d, e, f)
}

#[test]
fn catalog_lists_phase_3_algorithms() {
    let ids: Vec<String> = catalog().into_iter().map(|m| m.id).collect();
    assert_eq!(ids, vec!["bfs", "dfs", "dijkstra"]);
}

#[test]
fn bfs_explores_levels_and_reconstructs_fewest_edge_path() {
    let (graph, a, b, c, d, e, f) = sample_weighted_graph();
    let trace = run_algorithm(
        "bfs",
        &graph,
        &AlgorithmParams {
            start: a,
            target: None,
        },
    )
    .unwrap();

    let mut runner = Runner::new();
    runner.load(trace);
    while runner.step_forward() {}
    let snap = runner.current_snapshot().unwrap();

    assert!(snap.finished);
    assert_eq!(snap.visit_order, vec![a, b, c, d, e, f]);
    assert_eq!(snap.distances.get(&a), Some(&Some(0.0)));
    assert_eq!(snap.distances.get(&b), Some(&Some(1.0)));
    assert_eq!(snap.distances.get(&c), Some(&Some(1.0)));
    assert_eq!(snap.distances.get(&d), Some(&Some(2.0)));
    assert_eq!(snap.distances.get(&e), Some(&Some(2.0)));
    assert_eq!(snap.distances.get(&f), Some(&Some(3.0)));

    // Run with target F and verify path nodes are marked as Path.
    let target_trace = run_algorithm(
        "bfs",
        &graph,
        &AlgorithmParams {
            start: a,
            target: Some(f),
        },
    )
    .unwrap();
    runner.load(target_trace);
    runner.jump_to(runner.total_steps());
    let target_snap = runner.current_snapshot().unwrap();
    assert_eq!(target_snap.node_states.get(&a), Some(&NodeState::Path));
    assert_eq!(target_snap.node_states.get(&f), Some(&NodeState::Path));
    assert!(target_snap
        .edge_states
        .values()
        .any(|s| *s == EdgeState::Path));
}

#[test]
fn dfs_traverses_depth_first_deterministically() {
    let (graph, a, b, c, d, e, f) = sample_weighted_graph();
    let trace = run_algorithm(
        "dfs",
        &graph,
        &AlgorithmParams {
            start: a,
            target: None,
        },
    )
    .unwrap();

    let mut runner = Runner::new();
    runner.load(trace);
    runner.jump_to(runner.total_steps());
    let snap = runner.current_snapshot().unwrap();

    assert!(snap.finished);
    assert_eq!(snap.visit_order, vec![a, b, c, d, e, f]);
    assert!(snap.stack.is_empty());
}

#[test]
fn dijkstra_finds_shortest_weighted_path() {
    let (graph, a, b, c, d, e, f) = sample_weighted_graph();
    let trace = run_algorithm(
        "dijkstra",
        &graph,
        &AlgorithmParams {
            start: a,
            target: Some(f),
        },
    )
    .unwrap();

    let mut runner = Runner::new();
    runner.load(trace);
    runner.jump_to(runner.total_steps());
    let snap = runner.current_snapshot().unwrap();

    // A -> B (4) -> D (9) -> E (11) -> F (14)
    assert_eq!(snap.distances.get(&a), Some(&Some(0.0)));
    assert_eq!(snap.distances.get(&c), Some(&Some(2.0)));
    assert_eq!(snap.distances.get(&b), Some(&Some(4.0)));
    assert_eq!(snap.distances.get(&d), Some(&Some(9.0)));
    assert_eq!(snap.distances.get(&e), Some(&Some(11.0)));
    assert_eq!(snap.distances.get(&f), Some(&Some(14.0)));
    assert_eq!(snap.node_states.get(&a), Some(&NodeState::Path));
    assert_eq!(snap.node_states.get(&b), Some(&NodeState::Path));
    assert_eq!(snap.node_states.get(&d), Some(&NodeState::Path));
    assert_eq!(snap.node_states.get(&e), Some(&NodeState::Path));
    assert_eq!(snap.node_states.get(&f), Some(&NodeState::Path));
}

#[test]
fn dijkstra_rejects_negative_weights() {
    let mut graph = Graph::new(true);
    let a = graph.add_node("A", 0.0, 0.0);
    let b = graph.add_node("B", 1.0, 0.0);
    let e = graph.add_edge(a, b, -3.0).unwrap();

    let err = run_algorithm(
        "dijkstra",
        &graph,
        &AlgorithmParams {
            start: a,
            target: Some(b),
        },
    )
    .unwrap_err();

    assert_eq!(
        err,
        AlgorithmError::NegativeEdgeWeight {
            edge: e,
            weight: -3.0
        }
    );
}

#[test]
fn runner_supports_forward_backward_jump_reset_and_speed() {
    let (graph, a, ..) = sample_weighted_graph();
    let trace = run_algorithm(
        "bfs",
        &graph,
        &AlgorithmParams {
            start: a,
            target: None,
        },
    )
    .unwrap();
    let total = trace.steps.len();
    assert!(total > 3);

    let mut runner = Runner::new();
    runner.load(trace);
    assert_eq!(runner.cursor(), 0);
    assert!(runner.is_at_start());
    assert!(!runner.step_backward());

    assert!(runner.step_forward());
    assert_eq!(runner.cursor(), 1);
    assert!(runner.step_backward());
    assert_eq!(runner.cursor(), 0);

    assert!(runner.jump_to(3));
    assert_eq!(runner.cursor(), 3);
    assert!(runner.jump_to(usize::MAX));
    assert_eq!(runner.cursor(), total);
    assert!(runner.is_at_end());

    assert!(runner.reset());
    assert_eq!(runner.cursor(), 0);
    assert!(!runner.is_playing());

    assert!(runner.set_speed(10.0));
    assert_eq!(runner.speed(), 4.0);
    assert!(runner.set_speed(0.1));
    assert_eq!(runner.speed(), 0.25);
    assert!(!runner.set_speed(f64::NAN));
}

#[test]
fn execution_snapshot_round_trips_through_json() {
    let (graph, a, ..) = sample_weighted_graph();
    let trace = run_algorithm(
        "dijkstra",
        &graph,
        &AlgorithmParams {
            start: a,
            target: None,
        },
    )
    .unwrap();

    let mut runner = Runner::new();
    runner.load(trace);
    runner.jump_to(runner.total_steps());
    let view = runner.view().unwrap();

    let json = serde_json::to_string(&view).unwrap();
    let restored: graph_studio_core::execution::RunnerView =
        serde_json::from_str(&json).unwrap();
    assert_eq!(restored, view);
}
