// Top toolbar (editing tools, directed/undirected toggle, view controls, JSON import/export, theme).

import { TOOLS, type StudioSnapshot, type ToolId } from "../bridge/types";
import type { StudioBridge } from "../bridge/wasm_loader";

export function mountToolbar(container: HTMLElement, bridge: StudioBridge): () => void {
  container.className = "studio-toolbar";

  // Left: Brand + editing tools
  const left = document.createElement("div");
  left.className = "toolbar-group";

  const brand = document.createElement("div");
  brand.className = "toolbar-brand";
  brand.innerHTML = `<span class="toolbar-brand-dot"></span><span>Graph WASM Studio</span>`;
  left.appendChild(brand);

  const toolButtons = new Map<ToolId, HTMLButtonElement>();
  for (const tool of TOOLS) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "tool-btn";
    btn.dataset.tool = tool.id;
    btn.title = `${tool.label} (${tool.shortcut}) — ${tool.hint}`;
    btn.innerHTML = `<span>${tool.label}</span><kbd class="shortcut-kbd">${tool.shortcut}</kbd>`;
    btn.addEventListener("click", () => bridge.setTool(tool.id));
    toolButtons.set(tool.id, btn);
    left.appendChild(btn);
  }

  // Center: Graph mode + data actions
  const center = document.createElement("div");
  center.className = "toolbar-group";

  const directedBtn = makeButton("Directed", "Toggle directed / undirected edges");
  directedBtn.addEventListener("click", () => bridge.setDirected(!bridge.snapshot.directed));

  const sampleBtn = makeButton("Sample", "Load sample weighted graph");
  sampleBtn.addEventListener("click", () => bridge.loadSampleGraph());

  const clearBtn = makeButton("Clear", "Remove all nodes and edges");
  clearBtn.classList.add("is-danger");
  clearBtn.addEventListener("click", () => bridge.clearGraph());

  const fileInput = document.createElement("input");
  fileInput.type = "file";
  fileInput.accept = "application/json,.json";
  fileInput.hidden = true;
  fileInput.addEventListener("change", () => {
    const file = fileInput.files?.[0];
    if (!file) return;
    file.text().then((text) => {
      bridge.importJson(text);
      fileInput.value = "";
    });
  });

  const importBtn = makeButton("Import", "Import graph from JSON file");
  importBtn.addEventListener("click", () => fileInput.click());

  const exportBtn = makeButton("Export", "Download graph as JSON");
  exportBtn.addEventListener("click", () => {
    const json = bridge.exportJson(true);
    if (!json) return;
    const blob = new Blob([json], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "graph.json";
    a.click();
    URL.revokeObjectURL(url);
    bridge.events.emit("status", "Exported graph.json");
  });

  center.append(
    directedBtn,
    makeDivider(),
    sampleBtn,
    importBtn,
    exportBtn,
    clearBtn,
    fileInput,
  );

  // Right: Camera + Theme
  const right = document.createElement("div");
  right.className = "toolbar-group";

  const zoomOutBtn = makeButton("−", "Zoom out");
  zoomOutBtn.addEventListener("click", () => bridge.zoomOut());

  const zoomInBtn = makeButton("+", "Zoom in");
  zoomInBtn.addEventListener("click", () => bridge.zoomIn());

  const fitBtn = makeButton("Fit", "Fit graph to viewport");
  fitBtn.addEventListener("click", () => bridge.fitView());

  const resetBtn = makeButton("100%", "Reset view to origin");
  resetBtn.addEventListener("click", () => bridge.resetView());

  const themeBtn = makeButton("Light", "Toggle light / dark theme");
  themeBtn.addEventListener("click", () => {
    bridge.setTheme(bridge.snapshot.theme === "dark" ? "light" : "dark");
  });

  right.append(zoomOutBtn, zoomInBtn, fitBtn, resetBtn, makeDivider(), themeBtn);

  container.replaceChildren(left, center, right);

  const sync = (snap: StudioSnapshot): void => {
    for (const [id, btn] of toolButtons) {
      btn.classList.toggle("is-active", snap.tool === id);
    }
    directedBtn.textContent = snap.directed ? "Directed" : "Undirected";
    directedBtn.classList.toggle("is-active", snap.directed);
    themeBtn.textContent = snap.theme === "dark" ? "Light" : "Dark";
  };

  sync(bridge.snapshot);
  return bridge.events.on("snapshot", sync);
}

function makeButton(label: string, title: string): HTMLButtonElement {
  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "tool-btn";
  btn.textContent = label;
  btn.title = title;
  return btn;
}

function makeDivider(): HTMLSpanElement {
  const div = document.createElement("span");
  div.className = "toolbar-divider";
  return div;
}
