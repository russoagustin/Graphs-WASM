// TypeScript contracts mirroring DTOs serialized from Rust (`graph-studio-core` / `wasm`).

export type ToolId = "select" | "add_node" | "add_edge" | "move" | "delete" | "pan";

export type ThemeId = "dark" | "light";

export interface NodeDto {
  id: number;
  label: string;
  x: number;
  y: number;
}

export interface EdgeDto {
  id: number;
  source: number;
  target: number;
  weight: number;
}

export interface GraphMetadataDto {
  name?: string | null;
  description?: string | null;
}

export type SelectionDto =
  | { kind: "none" }
  | { kind: "node"; id: number }
  | { kind: "edge"; id: number };

export interface StudioSnapshot {
  directed: boolean;
  metadata: GraphMetadataDto;
  nodes: NodeDto[];
  edges: EdgeDto[];
  node_count: number;
  edge_count: number;
  selection: SelectionDto;
  tool: ToolId;
  theme: ThemeId;
  default_edge_weight: number;
  zoom: number;
  pan_x: number;
  pan_y: number;
  is_panning: boolean;
}

export interface EventOutcome {
  needs_redraw: boolean;
  graph_changed: boolean;
  selection_changed: boolean;
  camera_changed: boolean;
  tool_changed: boolean;
}

export interface ToolMeta {
  id: ToolId;
  label: string;
  shortcut: string;
  hint: string;
}

export const TOOLS: readonly ToolMeta[] = [
  {
    id: "select",
    label: "Select",
    shortcut: "V",
    hint: "Click node/edge to select, drag node to reposition, Del to delete.",
  },
  {
    id: "add_node",
    label: "Node",
    shortcut: "N",
    hint: "Click anywhere on the canvas to create a new node.",
  },
  {
    id: "add_edge",
    label: "Edge",
    shortcut: "E",
    hint: "Click source node, then click target node (same node creates self-loop).",
  },
  {
    id: "move",
    label: "Move",
    shortcut: "M",
    hint: "Drag a node to move it, or drag empty canvas to pan.",
  },
  {
    id: "delete",
    label: "Delete",
    shortcut: "X",
    hint: "Click any node or edge to delete it immediately.",
  },
  {
    id: "pan",
    label: "Pan",
    shortcut: "H",
    hint: "Drag canvas to pan. Scroll to zoom. Hold Space anytime to pan.",
  },
] as const;
