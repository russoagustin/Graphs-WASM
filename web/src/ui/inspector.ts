// Right inspector panel (selected node/edge properties and editor defaults).

import type { EdgeDto, NodeDto, StudioSnapshot } from "../bridge/types";
import type { StudioBridge } from "../bridge/wasm_loader";

export function mountInspector(container: HTMLElement, bridge: StudioBridge): () => void {
  container.className = "studio-inspector";

  // Section 1: Selected element properties
  const selSection = document.createElement("section");
  selSection.className = "inspector-section";
  const selTitle = document.createElement("h2");
  selTitle.className = "inspector-title";
  selTitle.textContent = "Selection";
  const selBody = document.createElement("div");
  selBody.style.display = "flex";
  selBody.style.flexDirection = "column";
  selBody.style.gap = "8px";
  selSection.append(selTitle, selBody);

  // Section 2: Editor defaults
  const defaultsSection = document.createElement("section");
  defaultsSection.className = "inspector-section";
  const defaultsTitle = document.createElement("h2");
  defaultsTitle.className = "inspector-title";
  defaultsTitle.textContent = "Edge Defaults";
  const weightField = document.createElement("div");
  weightField.className = "field";
  const weightLabel = document.createElement("label");
  weightLabel.htmlFor = "default-edge-weight";
  weightLabel.textContent = "New edge weight";
  const weightInput = document.createElement("input");
  weightInput.id = "default-edge-weight";
  weightInput.type = "number";
  weightInput.step = "any";
  weightInput.value = String(bridge.snapshot.default_edge_weight);
  weightInput.addEventListener("change", () => {
    const val = Number(weightInput.value);
    if (Number.isFinite(val)) {
      bridge.setDefaultEdgeWeight(val);
    } else {
      weightInput.value = String(bridge.snapshot.default_edge_weight);
    }
  });
  weightField.append(weightLabel, weightInput);
  defaultsSection.append(defaultsTitle, weightField);

  // Section 3: Shortcuts summary
  const helpSection = document.createElement("section");
  helpSection.className = "inspector-section";
  helpSection.innerHTML = `
    <h2 class="inspector-title">Shortcuts</h2>
    <p class="inspector-empty">
      <kbd class="shortcut-kbd">V</kbd> Select &nbsp;
      <kbd class="shortcut-kbd">N</kbd> Node &nbsp;
      <kbd class="shortcut-kbd">E</kbd> Edge<br />
      <kbd class="shortcut-kbd">M</kbd> Move &nbsp;
      <kbd class="shortcut-kbd">X</kbd> Delete &nbsp;
      <kbd class="shortcut-kbd">H</kbd> Pan<br />
      Hold <kbd class="shortcut-kbd">Space</kbd> or middle-drag to pan. Scroll to zoom.
    </p>
  `;

  container.replaceChildren(selSection, defaultsSection, helpSection);

  let renderedSelectionKey = "";

  const renderNodeForm = (node: NodeDto): void => {
    const idBadge = document.createElement("div");
    idBadge.className = "meta-pill";
    idBadge.textContent = `Node #${node.id}`;

    const labelInput = makeInput("node-label", "text", node.label);
    const xInput = makeInput("node-x", "number", String(round1(node.x)));
    xInput.step = "any";
    const yInput = makeInput("node-y", "number", String(round1(node.y)));
    yInput.step = "any";

    const commit = (): void => {
      const x = Number(xInput.value);
      const y = Number(yInput.value);
      if (!Number.isFinite(x) || !Number.isFinite(y)) return;
      bridge.updateNode(node.id, labelInput.value.trim() || node.label, x, y);
    };

    labelInput.addEventListener("change", commit);
    xInput.addEventListener("change", commit);
    yInput.addEventListener("change", commit);

    const row = document.createElement("div");
    row.className = "field-row";
    row.append(wrapField("X", xInput), wrapField("Y", yInput));

    const delBtn = document.createElement("button");
    delBtn.type = "button";
    delBtn.className = "action-btn is-danger";
    delBtn.textContent = "Delete Node";
    delBtn.addEventListener("click", () => bridge.deleteSelected());

    selBody.replaceChildren(idBadge, wrapField("Label", labelInput), row, delBtn);
  };

  const renderEdgeForm = (edge: EdgeDto, snap: StudioSnapshot): void => {
    const srcLabel = snap.nodes.find((n) => n.id === edge.source)?.label ?? String(edge.source);
    const dstLabel = snap.nodes.find((n) => n.id === edge.target)?.label ?? String(edge.target);
    const arrow = snap.directed ? "→" : "—";

    const idBadge = document.createElement("div");
    idBadge.className = "meta-pill";
    idBadge.textContent = `Edge #${edge.id} · ${srcLabel} ${arrow} ${dstLabel}`;

    const weightEd = makeInput("edge-weight", "number", String(edge.weight));
    weightEd.step = "any";
    weightEd.addEventListener("change", () => {
      const val = Number(weightEd.value);
      if (Number.isFinite(val)) {
        bridge.setEdgeWeight(edge.id, val);
      }
    });

    const delBtn = document.createElement("button");
    delBtn.type = "button";
    delBtn.className = "action-btn is-danger";
    delBtn.textContent = "Delete Edge";
    delBtn.addEventListener("click", () => bridge.deleteSelected());

    selBody.replaceChildren(idBadge, wrapField("Weight", weightEd), delBtn);
  };

  const sync = (snap: StudioSnapshot): void => {
    if (document.activeElement !== weightInput) {
      weightInput.value = String(snap.default_edge_weight);
    }

    if (snap.selection.kind === "none") {
      if (renderedSelectionKey !== "none") {
        renderedSelectionKey = "none";
        const p = document.createElement("p");
        p.className = "inspector-empty";
        p.textContent = "Select a node or edge on the canvas to inspect and edit its properties.";
        selBody.replaceChildren(p);
      }
      return;
    }

    if (snap.selection.kind === "node") {
      const selectedId = snap.selection.id;
      const node = snap.nodes.find((n) => n.id === selectedId);
      if (!node) return;
      const key = `node:${node.id}`;
      if (renderedSelectionKey !== key) {
        renderedSelectionKey = key;
        renderNodeForm(node);
      } else {
        // Keep inputs fresh during drags without interrupting typing.
        const labelEl = selBody.querySelector<HTMLInputElement>("#node-label");
        const xEl = selBody.querySelector<HTMLInputElement>("#node-x");
        const yEl = selBody.querySelector<HTMLInputElement>("#node-y");
        if (labelEl && document.activeElement !== labelEl) labelEl.value = node.label;
        if (xEl && document.activeElement !== xEl) xEl.value = String(round1(node.x));
        if (yEl && document.activeElement !== yEl) yEl.value = String(round1(node.y));
      }
      return;
    }

    const selectedEdgeId = snap.selection.id;
    const edge = snap.edges.find((e) => e.id === selectedEdgeId);
    if (!edge) return;
    const key = `edge:${edge.id}:${snap.directed ? "d" : "u"}`;
    if (renderedSelectionKey !== key) {
      renderedSelectionKey = key;
      renderEdgeForm(edge, snap);
    } else {
      const wEl = selBody.querySelector<HTMLInputElement>("#edge-weight");
      if (wEl && document.activeElement !== wEl) wEl.value = String(edge.weight);
    }
  };

  sync(bridge.snapshot);
  return bridge.events.on("snapshot", sync);
}

function makeInput(id: string, type: string, value: string): HTMLInputElement {
  const input = document.createElement("input");
  input.id = id;
  input.type = type;
  input.value = value;
  return input;
}

function wrapField(labelText: string, input: HTMLInputElement): HTMLDivElement {
  const field = document.createElement("div");
  field.className = "field";
  const label = document.createElement("label");
  label.htmlFor = input.id;
  label.textContent = labelText;
  field.append(label, input);
  return field;
}

function round1(value: number): number {
  return Math.round(value * 10) / 10;
}
