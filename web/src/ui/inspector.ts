// Right inspector panel (selected node/edge properties and editor defaults).

import type { EdgeDto, NodeDto, RunnerViewDto, StudioSnapshot } from "../bridge/types";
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

  // Section 2: Algorithm Execution Inspector (visible when a trace is loaded)
  const algoSection = document.createElement("section");
  algoSection.className = "inspector-section algo-inspector";
  algoSection.hidden = true;
  const algoTitle = document.createElement("h2");
  algoTitle.className = "inspector-title";
  algoTitle.textContent = "Execution";
  const algoBody = document.createElement("div");
  algoBody.className = "algo-inspector-body";
  algoSection.append(algoTitle, algoBody);

  // Section 3: Editor defaults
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

  // Section 4: Shortcuts summary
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

  container.replaceChildren(algoSection, selSection, defaultsSection, helpSection);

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

  const renderExecution = (exec: RunnerViewDto | null): void => {
    if (!exec) {
      algoSection.hidden = true;
      algoBody.replaceChildren();
      return;
    }

    algoSection.hidden = false;
    const snap = bridge.snapshot;
    const labelFor = (id: number): string =>
      snap.nodes.find((n) => n.id === id)?.label ?? `#${id}`;

    // Header pill (name + complexity)
    const header = document.createElement("div");
    header.className = "algo-header";
    const nameEl = document.createElement("strong");
    nameEl.className = "algo-name";
    nameEl.textContent = exec.algorithm_name;
    const compEl = document.createElement("span");
    compEl.className = "meta-pill";
    compEl.textContent = exec.complexity;
    header.append(nameEl, compEl);

    // Step explanation message
    const msgEl = document.createElement("div");
    msgEl.className = "algo-message";
    if (exec.snapshot.finished) {
      msgEl.classList.add("is-finished");
    }
    msgEl.textContent = exec.snapshot.message;

    // Color legend
    const legend = document.createElement("div");
    legend.className = "algo-legend";
    legend.innerHTML = `
      <span class="legend-item"><i class="legend-dot is-active"></i>Active</span>
      <span class="legend-item"><i class="legend-dot is-queued"></i>Queued</span>
      <span class="legend-item"><i class="legend-dot is-visited"></i>Visited</span>
      <span class="legend-item"><i class="legend-dot is-path"></i>Path</span>
    `;

    const children: HTMLElement[] = [header, msgEl, legend];

    // Auxiliary frontier (Queue / Priority Queue or Stack)
    if (exec.algorithm_id === "dfs") {
      children.push(
        renderChipList(
          "Stack (top → right)",
          exec.snapshot.stack.map(labelFor),
          "empty",
        ),
      );
    } else {
      const title = exec.algorithm_id === "dijkstra" ? "Priority Queue" : "Queue (front → left)";
      children.push(
        renderChipList(
          title,
          exec.snapshot.queue.map(labelFor),
          "empty",
        ),
      );
    }

    // Visit order
    children.push(
      renderChipList(
        "Visit Order",
        exec.snapshot.visit_order.map(labelFor),
        "none yet",
      ),
    );

    // Distance & Parent table
    const nodeIds = snap.nodes.map((n) => n.id);
    if (nodeIds.length > 0) {
      const tableWrap = document.createElement("div");
      tableWrap.className = "algo-table-wrap";
      const table = document.createElement("table");
      table.className = "algo-table";
      const hasDistances = Object.keys(exec.snapshot.distances).length > 0;
      table.innerHTML = hasDistances
        ? `<thead><tr><th>Node</th><th>Dist</th><th>Parent</th></tr></thead>`
        : `<thead><tr><th>Node</th><th>Parent</th></tr></thead>`;
      const tbody = document.createElement("tbody");

      for (const nid of nodeIds) {
        const key = String(nid);
        const tr = document.createElement("tr");
        const state = exec.snapshot.node_states[key];
        if (state && state !== "default") {
          tr.className = `is-${state}`;
        }

        const tdNode = document.createElement("td");
        tdNode.textContent = labelFor(nid);
        tr.appendChild(tdNode);

        if (hasDistances) {
          const tdDist = document.createElement("td");
          const d = exec.snapshot.distances[key];
          tdDist.textContent = d === null || d === undefined ? "∞" : formatNum(d);
          tr.appendChild(tdDist);
        }

        const tdParent = document.createElement("td");
        const p = exec.snapshot.parents[key];
        tdParent.textContent = p === null || p === undefined ? "—" : labelFor(p);
        tr.appendChild(tdParent);

        tbody.appendChild(tr);
      }
      table.appendChild(tbody);
      tableWrap.appendChild(table);
      children.push(tableWrap);
    }

    // Pseudocode with active line highlight
    if (exec.pseudocode.length > 0) {
      const codeTitle = document.createElement("div");
      codeTitle.className = "algo-subtitle";
      codeTitle.textContent = "Pseudocode";
      const pre = document.createElement("div");
      pre.className = "algo-pseudocode";
      exec.pseudocode.forEach((line, idx) => {
        const lineEl = document.createElement("div");
        lineEl.className = "algo-code-line";
        if (exec.snapshot.pseudocode_line === idx) {
          lineEl.classList.add("is-current");
        }
        lineEl.textContent = line;
        pre.appendChild(lineEl);
      });
      children.push(codeTitle, pre);
    }

    algoBody.replaceChildren(...children);
  };

  sync(bridge.snapshot);
  renderExecution(bridge.execution);
  const offSnap = bridge.events.on("snapshot", sync);
  const offExec = bridge.events.on("execution", renderExecution);
  return () => {
    offSnap();
    offExec();
  };
}

function renderChipList(title: string, items: string[], emptyText: string): HTMLDivElement {
  const wrap = document.createElement("div");
  wrap.className = "algo-chips-block";
  const label = document.createElement("div");
  label.className = "algo-subtitle";
  label.textContent = title;
  const list = document.createElement("div");
  list.className = "algo-chips";
  if (items.length === 0) {
    const empty = document.createElement("span");
    empty.className = "algo-chip-empty";
    empty.textContent = emptyText;
    list.appendChild(empty);
  } else {
    for (const item of items) {
      const chip = document.createElement("span");
      chip.className = "algo-chip";
      chip.textContent = item;
      list.appendChild(chip);
    }
  }
  wrap.append(label, list);
  return wrap;
}

function formatNum(value: number): string {
  if (Math.abs(value - Math.round(value)) < 1e-9) {
    return String(Math.round(value));
  }
  return Number(value.toFixed(2)).toString();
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
