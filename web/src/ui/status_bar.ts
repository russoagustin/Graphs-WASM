// Status bar (zoom, node/edge counts, active tool, help messages, and errors).

import { TOOLS, type StudioSnapshot } from "../bridge/types";
import type { StudioBridge } from "../bridge/wasm_loader";

export function mountStatusBar(container: HTMLElement, bridge: StudioBridge): () => void {
  container.className = "studio-status-bar";

  const left = document.createElement("div");
  left.className = "status-group";

  const message = document.createElement("span");
  message.className = "status-message";
  left.appendChild(message);

  const right = document.createElement("div");
  right.className = "status-group";

  const counts = document.createElement("span");
  counts.className = "status-pill";

  const zoom = document.createElement("span");
  zoom.className = "status-pill";

  const mode = document.createElement("span");
  mode.className = "status-pill";

  right.append(mode, counts, zoom);
  container.replaceChildren(left, right);

  let transientTimer: number | null = null;
  let showingTransient = false;

  const setTransient = (text: string, isError: boolean): void => {
    if (transientTimer !== null) {
      window.clearTimeout(transientTimer);
    }
    showingTransient = true;
    message.textContent = text;
    message.classList.toggle("is-error", isError);
    transientTimer = window.setTimeout(() => {
      showingTransient = false;
      message.classList.remove("is-error");
      sync(bridge.snapshot);
    }, isError ? 5000 : 2600);
  };

  const sync = (snap: StudioSnapshot): void => {
    counts.textContent = `${snap.node_count} nodes · ${snap.edge_count} edges`;
    zoom.textContent = `${Math.round(snap.zoom * 100)}%`;
    mode.textContent = snap.directed ? "Directed" : "Undirected";

    if (!showingTransient) {
      const toolMeta = TOOLS.find((t) => t.id === snap.tool);
      message.textContent = toolMeta ? `${toolMeta.label}: ${toolMeta.hint}` : "";
    }
  };

  sync(bridge.snapshot);

  const offSnap = bridge.events.on("snapshot", sync);
  const offStatus = bridge.events.on("status", (text) => setTransient(text, false));
  const offError = bridge.events.on("error", (text) => setTransient(`Error: ${text}`, true));

  return () => {
    if (transientTimer !== null) {
      window.clearTimeout(transientTimer);
    }
    offSnap();
    offStatus();
    offError();
  };
}
