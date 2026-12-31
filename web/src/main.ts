// Web interface entry point.
// Boots the WASM `GraphStudio` bridge, mounts Phase 2 UI panels, and attaches the canvas.

import "./styles/theme.css";
import "./styles/main.css";
import "./styles/canvas.css";
import "./styles/panels.css";

import { StudioBridge } from "./bridge/wasm_loader";
import { mountInspector } from "./ui/inspector";
import { mountPlaybackBar } from "./ui/playback_bar";
import { mountStatusBar } from "./ui/status_bar";
import { mountToolbar } from "./ui/toolbar";

async function bootstrap(): Promise<void> {
  const app = document.getElementById("app");
  if (!app) {
    throw new Error("Missing #app container");
  }

  document.documentElement.dataset.theme = "dark";

  const bridge = await StudioBridge.create();
  bridge.loadSampleGraph();

  const shell = document.createElement("div");
  shell.className = "studio-shell";

  const toolbarEl = document.createElement("header");
  const canvasArea = document.createElement("main");
  canvasArea.className = "studio-canvas-area";

  const canvas = document.createElement("canvas");
  canvas.className = "studio-canvas";
  canvas.tabIndex = 0;
  canvas.setAttribute("aria-label", "Interactive graph editor canvas");

  const emptyHint = document.createElement("div");
  emptyHint.className = "canvas-empty-hint";
  emptyHint.innerHTML = `
    <strong>Empty Canvas</strong>
    <span>Choose the <b>Node (N)</b> tool to click and place nodes, or load the <b>Sample</b> graph.</span>
  `;

  canvasArea.append(canvas, emptyHint);

  const playbackEl = document.createElement("section");
  playbackEl.setAttribute("aria-label", "Algorithm playback controls");
  const inspectorEl = document.createElement("aside");
  const statusEl = document.createElement("footer");

  shell.append(toolbarEl, canvasArea, playbackEl, inspectorEl, statusEl);
  app.replaceChildren(shell);

  mountToolbar(toolbarEl, bridge);
  mountPlaybackBar(playbackEl, bridge);
  mountInspector(inspectorEl, bridge);
  mountStatusBar(statusEl, bridge);

  bridge.events.on("snapshot", (snap) => {
    emptyHint.hidden = snap.node_count > 0;
  });

  bridge.attachCanvas(canvas);
}

bootstrap().catch((err: unknown) => {
  const app = document.getElementById("app");
  if (!app) return;
  const detail = err instanceof Error ? err.message : String(err);
  app.innerHTML = `
    <div class="boot-error">
      <h1>Failed to initialize Graph WASM Studio</h1>
      <p>${escapeHtml(detail)}</p>
    </div>
  `;
});

function escapeHtml(text: string): string {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}
