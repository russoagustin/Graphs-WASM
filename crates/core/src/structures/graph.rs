//! Representación de grafos (dirigidos, no dirigidos, ponderados, multigrafos).
//!
//! TODO: Definir tipos para identificadores de nodos/aristas (`NodeId`, `EdgeId`),
//! atributos visuales/metadatos, lista de adyacencia y operaciones CRUD.


pub struct NodeId(pub u32);

pub struct EdgeId(pub u32);

pub struct Node {
    pub id: NodeId,
    pub label: String,
    pub x: f64,
    pub y: f64,
}

pub struct Edge{
    pub id: EdgeId,
    pub source: NodeId,
    pub target: NodeId,
    pub wight: f64,
}

pub struct Graph {
    pub directed: bool,
    nodes: HashMap<NodeId, Node>,
    edges: HashMap<EdgeId, Edge>,
    adjacency: HashMap<NodeId, Vec<EdgeId>>
    nex_node_id: u32,
    next_edge_id: u32,
}
