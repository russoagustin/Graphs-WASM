//! Visual palette and per-state styles for nodes/edges.
//!
//! Color tokens are kept synchronized with `web/src/styles/theme.css`.

use crate::error::StudioError;
use serde::{Deserialize, Serialize};

/// Supported UI/canvas color themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeKind {
    Light,
    #[default]
    Dark,
}

impl ThemeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn parse(value: &str) -> Result<Self, StudioError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            _ => Err(StudioError::InvalidTheme(value.to_string())),
        }
    }
}

/// Visual state for a rendered node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NodeVisualState {
    #[default]
    Default,
    Hovered,
    Selected,
    EdgeDraftSource,
    Queued,
    Active,
    Visited,
    Path,
}

/// Visual state for a rendered edge (extended in Phase 3 for algorithm playback).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EdgeVisualState {
    #[default]
    Default,
    Hovered,
    Selected,
    Active,
    Visited,
    Path,
}

/// Style properties for a node state.
#[derive(Debug, Clone, Copy)]
pub struct NodeStyle {
    pub fill: &'static str,
    pub stroke: &'static str,
    pub text: &'static str,
    pub halo: Option<&'static str>,
    pub stroke_width: f64,
}

/// Style properties for an edge state.
#[derive(Debug, Clone, Copy)]
pub struct EdgeStyle {
    pub stroke: &'static str,
    pub width: f64,
    pub badge_bg: &'static str,
    pub badge_border: &'static str,
    pub badge_text: &'static str,
}

/// Complete rendering palette for the interactive canvas.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub kind: ThemeKind,
    pub canvas_bg: &'static str,
    pub grid_minor: &'static str,
    pub grid_major: &'static str,
    pub axis_line: &'static str,
    pub draft_edge: &'static str,
    pub node_default: NodeStyle,
    pub node_hovered: NodeStyle,
    pub node_selected: NodeStyle,
    pub node_draft_source: NodeStyle,
    pub node_queued: NodeStyle,
    pub node_active: NodeStyle,
    pub node_visited: NodeStyle,
    pub node_path: NodeStyle,
    pub edge_default: EdgeStyle,
    pub edge_hovered: EdgeStyle,
    pub edge_selected: EdgeStyle,
    pub edge_active: EdgeStyle,
    pub edge_visited: EdgeStyle,
    pub edge_path: EdgeStyle,
}

impl Theme {
    /// Returns the palette matching `kind`.
    pub fn for_kind(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Light => Self::light(),
            ThemeKind::Dark => Self::dark(),
        }
    }

    /// Returns the style tokens for a node visual state.
    pub fn node_style(&self, state: NodeVisualState) -> NodeStyle {
        match state {
            NodeVisualState::Default => self.node_default,
            NodeVisualState::Hovered => self.node_hovered,
            NodeVisualState::Selected => self.node_selected,
            NodeVisualState::EdgeDraftSource => self.node_draft_source,
            NodeVisualState::Queued => self.node_queued,
            NodeVisualState::Active => self.node_active,
            NodeVisualState::Visited => self.node_visited,
            NodeVisualState::Path => self.node_path,
        }
    }

    /// Returns the style tokens for an edge visual state.
    pub fn edge_style(&self, state: EdgeVisualState) -> EdgeStyle {
        match state {
            EdgeVisualState::Default => self.edge_default,
            EdgeVisualState::Hovered => self.edge_hovered,
            EdgeVisualState::Selected => self.edge_selected,
            EdgeVisualState::Active => self.edge_active,
            EdgeVisualState::Visited => self.edge_visited,
            EdgeVisualState::Path => self.edge_path,
        }
    }

    /// Dark studio palette (synchronized with `[data-theme="dark"]` in `theme.css`).
    pub const fn dark() -> Self {
        Self {
            kind: ThemeKind::Dark,
            canvas_bg: "#0f141c",
            grid_minor: "rgba(148, 163, 184, 0.08)",
            grid_major: "rgba(148, 163, 184, 0.16)",
            axis_line: "rgba(96, 165, 250, 0.18)",
            draft_edge: "#38bdf8",
            node_default: NodeStyle {
                fill: "#1e293b",
                stroke: "#64748b",
                text: "#f1f5f9",
                halo: None,
                stroke_width: 2.0,
            },
            node_hovered: NodeStyle {
                fill: "#26354a",
                stroke: "#93c5fd",
                text: "#f8fafc",
                halo: Some("rgba(56, 189, 248, 0.18)"),
                stroke_width: 2.5,
            },
            node_selected: NodeStyle {
                fill: "#1d4ed8",
                stroke: "#93c5fd",
                text: "#ffffff",
                halo: Some("rgba(59, 130, 246, 0.34)"),
                stroke_width: 3.0,
            },
            node_draft_source: NodeStyle {
                fill: "#0369a1",
                stroke: "#38bdf8",
                text: "#ffffff",
                halo: Some("rgba(56, 189, 248, 0.36)"),
                stroke_width: 3.0,
            },
            node_queued: NodeStyle {
                fill: "#312e81",
                stroke: "#a5b4fc",
                text: "#eef2ff",
                halo: Some("rgba(129, 140, 248, 0.24)"),
                stroke_width: 2.5,
            },
            node_active: NodeStyle {
                fill: "#d97706",
                stroke: "#fde68a",
                text: "#ffffff",
                halo: Some("rgba(245, 158, 11, 0.32)"),
                stroke_width: 3.0,
            },
            node_visited: NodeStyle {
                fill: "#0f766e",
                stroke: "#5eead4",
                text: "#f0fdfa",
                halo: None,
                stroke_width: 2.25,
            },
            node_path: NodeStyle {
                fill: "#15803d",
                stroke: "#86efac",
                text: "#ffffff",
                halo: Some("rgba(34, 197, 94, 0.32)"),
                stroke_width: 3.0,
            },
            edge_default: EdgeStyle {
                stroke: "#64748b",
                width: 2.0,
                badge_bg: "#111827",
                badge_border: "#334155",
                badge_text: "#cbd5e1",
            },
            edge_hovered: EdgeStyle {
                stroke: "#93c5fd",
                width: 2.6,
                badge_bg: "#172554",
                badge_border: "#60a5fa",
                badge_text: "#eff6ff",
            },
            edge_selected: EdgeStyle {
                stroke: "#38bdf8",
                width: 3.2,
                badge_bg: "#0c4a6e",
                badge_border: "#38bdf8",
                badge_text: "#f0f9ff",
            },
            edge_active: EdgeStyle {
                stroke: "#f59e0b",
                width: 3.2,
                badge_bg: "#451a03",
                badge_border: "#f59e0b",
                badge_text: "#fef3c7",
            },
            edge_visited: EdgeStyle {
                stroke: "#14b8a6",
                width: 2.6,
                badge_bg: "#042f2e",
                badge_border: "#2dd4bf",
                badge_text: "#ccfbf1",
            },
            edge_path: EdgeStyle {
                stroke: "#22c55e",
                width: 3.5,
                badge_bg: "#052e16",
                badge_border: "#4ade80",
                badge_text: "#dcfce7",
            },
        }
    }

    /// Light palette (synchronized with `[data-theme="light"]` in `theme.css`).
    pub const fn light() -> Self {
        Self {
            kind: ThemeKind::Light,
            canvas_bg: "#f8fafc",
            grid_minor: "rgba(100, 116, 139, 0.12)",
            grid_major: "rgba(100, 116, 139, 0.22)",
            axis_line: "rgba(37, 99, 235, 0.2)",
            draft_edge: "#0284c7",
            node_default: NodeStyle {
                fill: "#ffffff",
                stroke: "#475569",
                text: "#0f172a",
                halo: None,
                stroke_width: 2.0,
            },
            node_hovered: NodeStyle {
                fill: "#eff6ff",
                stroke: "#2563eb",
                text: "#0f172a",
                halo: Some("rgba(37, 99, 235, 0.16)"),
                stroke_width: 2.5,
            },
            node_selected: NodeStyle {
                fill: "#2563eb",
                stroke: "#1d4ed8",
                text: "#ffffff",
                halo: Some("rgba(37, 99, 235, 0.28)"),
                stroke_width: 3.0,
            },
            node_draft_source: NodeStyle {
                fill: "#0284c7",
                stroke: "#0369a1",
                text: "#ffffff",
                halo: Some("rgba(2, 132, 199, 0.28)"),
                stroke_width: 3.0,
            },
            node_queued: NodeStyle {
                fill: "#e0e7ff",
                stroke: "#4f46e5",
                text: "#312e81",
                halo: Some("rgba(79, 70, 229, 0.2)"),
                stroke_width: 2.5,
            },
            node_active: NodeStyle {
                fill: "#f59e0b",
                stroke: "#b45309",
                text: "#ffffff",
                halo: Some("rgba(245, 158, 11, 0.28)"),
                stroke_width: 3.0,
            },
            node_visited: NodeStyle {
                fill: "#ccfbf1",
                stroke: "#0f766e",
                text: "#134e4a",
                halo: None,
                stroke_width: 2.25,
            },
            node_path: NodeStyle {
                fill: "#16a34a",
                stroke: "#15803d",
                text: "#ffffff",
                halo: Some("rgba(22, 163, 74, 0.28)"),
                stroke_width: 3.0,
            },
            edge_default: EdgeStyle {
                stroke: "#64748b",
                width: 2.0,
                badge_bg: "#ffffff",
                badge_border: "#cbd5e1",
                badge_text: "#334155",
            },
            edge_hovered: EdgeStyle {
                stroke: "#2563eb",
                width: 2.6,
                badge_bg: "#eff6ff",
                badge_border: "#60a5fa",
                badge_text: "#1e3a8a",
            },
            edge_selected: EdgeStyle {
                stroke: "#0284c7",
                width: 3.2,
                badge_bg: "#e0f2fe",
                badge_border: "#0284c7",
                badge_text: "#0c4a6e",
            },
            edge_active: EdgeStyle {
                stroke: "#d97706",
                width: 3.2,
                badge_bg: "#fffbeb",
                badge_border: "#f59e0b",
                badge_text: "#92400e",
            },
            edge_visited: EdgeStyle {
                stroke: "#0d9488",
                width: 2.6,
                badge_bg: "#f0fdfa",
                badge_border: "#14b8a6",
                badge_text: "#115e59",
            },
            edge_path: EdgeStyle {
                stroke: "#16a34a",
                width: 3.5,
                badge_bg: "#f0fdf4",
                badge_border: "#22c55e",
                badge_text: "#166534",
            },
        }
    }
}
