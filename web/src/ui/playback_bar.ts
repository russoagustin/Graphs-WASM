// Bottom playback control bar (algorithm selector, start/target, play/pause, step back/forward, speed, timeline).

import type { AlgorithmMetadataDto, RunnerViewDto, StudioSnapshot } from "../bridge/types";
import type { StudioBridge } from "../bridge/wasm_loader";

const SPEED_OPTIONS = [0.25, 0.5, 1, 1.5, 2, 4] as const;

export function mountPlaybackBar(container: HTMLElement, bridge: StudioBridge): () => void {
  container.className = "studio-playback-bar";

  const algorithms: AlgorithmMetadataDto[] = bridge.availableAlgorithms();

  // Left: Algorithm & node parameters
  const setupGroup = document.createElement("div");
  setupGroup.className = "playback-group";

  const algoSelect = document.createElement("select");
  algoSelect.className = "playback-select";
  algoSelect.title = "Select algorithm";
  algoSelect.setAttribute("aria-label", "Algorithm");
  for (const algo of algorithms) {
    const opt = document.createElement("option");
    opt.value = algo.id;
    opt.textContent = algo.id.toUpperCase();
    opt.title = `${algo.name} (${algo.complexity})`;
    algoSelect.appendChild(opt);
  }

  const startSelect = document.createElement("select");
  startSelect.className = "playback-select playback-node-select";
  startSelect.title = "Start node";
  startSelect.setAttribute("aria-label", "Start node");

  const targetSelect = document.createElement("select");
  targetSelect.className = "playback-select playback-node-select";
  targetSelect.title = "Optional target node";
  targetSelect.setAttribute("aria-label", "Target node");

  const runBtn = document.createElement("button");
  runBtn.type = "button";
  runBtn.className = "action-btn is-primary playback-run-btn";
  runBtn.textContent = "Run";
  runBtn.addEventListener("click", () => {
    const algoId = algoSelect.value;
    const startVal = Number(startSelect.value);
    if (!Number.isFinite(startVal) || bridge.snapshot.node_count === 0) {
      bridge.events.emit("error", "Add at least one node before running an algorithm");
      return;
    }
    const targetVal = targetSelect.value === "" ? null : Number(targetSelect.value);
    bridge.runAlgorithm(algoId, startVal, Number.isFinite(targetVal) ? targetVal : null);
  });

  const stopBtn = document.createElement("button");
  stopBtn.type = "button";
  stopBtn.className = "tool-btn";
  stopBtn.textContent = "Clear";
  stopBtn.title = "Clear execution trace and highlights";
  stopBtn.addEventListener("click", () => bridge.stopAlgorithm());

  setupGroup.append(
    makeLabel("Algo"),
    algoSelect,
    makeLabel("Start"),
    startSelect,
    makeLabel("Target"),
    targetSelect,
    runBtn,
    stopBtn,
  );

  // Center: Transport controls + timeline scrubber
  const transportGroup = document.createElement("div");
  transportGroup.className = "playback-group playback-transport";

  const resetBtn = makeIconBtn("⏮", "Reset to initial state (step 0)");
  resetBtn.addEventListener("click", () => bridge.resetExecution());

  const prevBtn = makeIconBtn("◀", "Step backward");
  prevBtn.addEventListener("click", () => bridge.stepBackward());

  const playBtn = makeIconBtn("▶", "Play / Pause");
  playBtn.classList.add("is-play");
  playBtn.addEventListener("click", () => bridge.togglePlayback());

  const nextBtn = makeIconBtn("⏭", "Step forward");
  nextBtn.addEventListener("click", () => bridge.stepForward());

  const scrubber = document.createElement("input");
  scrubber.type = "range";
  scrubber.className = "playback-scrubber";
  scrubber.min = "0";
  scrubber.max = "0";
  scrubber.value = "0";
  scrubber.setAttribute("aria-label", "Execution timeline step");
  scrubber.addEventListener("input", () => {
    bridge.jumpToStep(Number(scrubber.value));
  });

  const counter = document.createElement("span");
  counter.className = "playback-counter";
  counter.textContent = "0 / 0";

  transportGroup.append(resetBtn, prevBtn, playBtn, nextBtn, scrubber, counter);

  // Right: Speed selector
  const speedGroup = document.createElement("div");
  speedGroup.className = "playback-group";

  const speedSelect = document.createElement("select");
  speedSelect.className = "playback-select playback-speed-select";
  speedSelect.title = "Playback speed";
  speedSelect.setAttribute("aria-label", "Playback speed");
  for (const speed of SPEED_OPTIONS) {
    const opt = document.createElement("option");
    opt.value = String(speed);
    opt.textContent = `${speed}×`;
    if (speed === 1) opt.selected = true;
    speedSelect.appendChild(opt);
  }
  speedSelect.addEventListener("change", () => {
    bridge.setPlaybackSpeed(Number(speedSelect.value));
  });

  speedGroup.append(makeLabel("Speed"), speedSelect);

  container.replaceChildren(setupGroup, transportGroup, speedGroup);

  const syncNodes = (snap: StudioSnapshot): void => {
    const prevStart = startSelect.value;
    const prevTarget = targetSelect.value;

    startSelect.replaceChildren();
    targetSelect.replaceChildren();

    const noneOpt = document.createElement("option");
    noneOpt.value = "";
    noneOpt.textContent = "None";
    targetSelect.appendChild(noneOpt);

    for (const node of snap.nodes) {
      const sOpt = document.createElement("option");
      sOpt.value = String(node.id);
      sOpt.textContent = node.label;
      startSelect.appendChild(sOpt);

      const tOpt = document.createElement("option");
      tOpt.value = String(node.id);
      tOpt.textContent = node.label;
      targetSelect.appendChild(tOpt);
    }

    if (snap.nodes.length === 0) {
      const emptyOpt = document.createElement("option");
      emptyOpt.value = "";
      emptyOpt.textContent = "—";
      startSelect.appendChild(emptyOpt);
      runBtn.disabled = true;
    } else {
      runBtn.disabled = false;
      if (snap.nodes.some((n) => String(n.id) === prevStart)) {
        startSelect.value = prevStart;
      } else {
        startSelect.value = String(snap.nodes[0].id);
      }

      if (prevTarget !== "" && snap.nodes.some((n) => String(n.id) === prevTarget)) {
        targetSelect.value = prevTarget;
      } else if (prevTarget === "" && snap.nodes.length > 1) {
        // Default target to None on initial empty state
        targetSelect.value = "";
      }
    }
  };

  const syncExecution = (exec: RunnerViewDto | null): void => {
    const hasTrace = exec !== null;
    stopBtn.disabled = !hasTrace;
    resetBtn.disabled = !hasTrace || exec.cursor === 0;
    prevBtn.disabled = !hasTrace || exec.cursor === 0;
    nextBtn.disabled = !hasTrace || exec.cursor >= exec.total_steps;
    playBtn.disabled = !hasTrace;
    scrubber.disabled = !hasTrace;

    if (!exec) {
      playBtn.textContent = "▶";
      scrubber.max = "0";
      scrubber.value = "0";
      counter.textContent = "0 / 0";
      return;
    }

    playBtn.textContent = exec.playing ? "⏸" : "▶";
    playBtn.classList.toggle("is-playing", exec.playing);
    scrubber.max = String(exec.total_steps);
    scrubber.value = String(exec.cursor);
    counter.textContent = `${exec.cursor} / ${exec.total_steps}`;
    speedSelect.value = String(exec.speed);
  };

  syncNodes(bridge.snapshot);
  syncExecution(bridge.execution);

  const offSnap = bridge.events.on("snapshot", syncNodes);
  const offExec = bridge.events.on("execution", syncExecution);

  return () => {
    offSnap();
    offExec();
  };
}

function makeLabel(text: string): HTMLSpanElement {
  const span = document.createElement("span");
  span.className = "playback-label";
  span.textContent = text;
  return span;
}

function makeIconBtn(symbol: string, title: string): HTMLButtonElement {
  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "playback-icon-btn";
  btn.textContent = symbol;
  btn.title = title;
  btn.setAttribute("aria-label", title);
  return btn;
}
