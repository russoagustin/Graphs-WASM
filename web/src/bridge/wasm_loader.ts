// Loader and typed bridge for the WebAssembly package compiled into `src/pkg/` by `wasm-pack`.

import initWasm, { GraphStudio } from "@pkg/graph_studio_wasm";
import { StudioEventBus } from "./events";
import type { EventOutcome, StudioSnapshot, ThemeId, ToolId } from "./types";

let wasmInitPromise: Promise<void> | null = null;

async function ensureWasmInitialized(): Promise<void> {
  if (!wasmInitPromise) {
    wasmInitPromise = initWasm().then(() => undefined);
  }
  return wasmInitPromise;
}

function isEditableElement(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  const tag = target.tagName;
  return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || target.isContentEditable;
}

/**
 * Typed controller wrapping the WASM `GraphStudio` singleton, `<canvas>` events,
 * and HiDPI `ResizeObserver` management.
 */
export class StudioBridge {
  public readonly events = new StudioEventBus();
  private readonly studio: GraphStudio;
  private canvas: HTMLCanvasElement | null = null;
  private resizeObserver: ResizeObserver | null = null;
  private cleanupListeners: (() => void) | null = null;
  private currentSnapshot: StudioSnapshot;
  private isDragging = false;

  private constructor(studio: GraphStudio) {
    this.studio = studio;
    this.currentSnapshot = this.readSnapshot();
  }

  static async create(): Promise<StudioBridge> {
    await ensureWasmInitialized();
    const studio = new GraphStudio();
    return new StudioBridge(studio);
  }

  get snapshot(): StudioSnapshot {
    return this.currentSnapshot;
  }

  attachCanvas(canvas: HTMLCanvasElement): void {
    this.detachCanvas();
    this.canvas = canvas;

    const rect = canvas.getBoundingClientRect();
    const dpr = window.devicePixelRatio || 1;
    this.studio.attach_canvas(canvas, rect.width || 800, rect.height || 600, dpr);
    this.syncSnapshot();
    this.syncCursorAttributes();

    const localCoords = (ev: MouseEvent | WheelEvent): [number, number] => {
      const r = canvas.getBoundingClientRect();
      return [ev.clientX - r.left, ev.clientY - r.top];
    };

    const onPointerDown = (ev: PointerEvent): void => {
      canvas.focus();
      if (ev.button === 1) {
        ev.preventDefault();
      }
      canvas.setPointerCapture(ev.pointerId);
      this.isDragging = true;
      const [x, y] = localCoords(ev);
      const outcome = this.studio.pointer_down(x, y, ev.button) as EventOutcome;
      this.handleOutcome(outcome);
    };

    const onPointerMove = (ev: PointerEvent): void => {
      const [x, y] = localCoords(ev);
      const outcome = this.studio.pointer_move(x, y) as EventOutcome;
      this.handleOutcome(outcome);
    };

    const onPointerUp = (ev: PointerEvent): void => {
      if (canvas.hasPointerCapture(ev.pointerId)) {
        canvas.releasePointerCapture(ev.pointerId);
      }
      this.isDragging = false;
      const outcome = this.studio.pointer_up(ev.button) as EventOutcome;
      this.handleOutcome(outcome);
    };

    const onPointerLeave = (): void => {
      this.isDragging = false;
      const outcome = this.studio.pointer_leave() as EventOutcome;
      this.handleOutcome(outcome);
    };

    const onWheel = (ev: WheelEvent): void => {
      ev.preventDefault();
      const [x, y] = localCoords(ev);
      const outcome = this.studio.wheel(x, y, ev.deltaY) as EventOutcome;
      this.handleOutcome(outcome);
    };

    const onKeyDown = (ev: KeyboardEvent): void => {
      if (isEditableElement(ev.target) || ev.ctrlKey || ev.metaKey || ev.altKey) {
        return;
      }
      if (ev.key === " " || ev.key === "Backspace" || ev.key === "Delete") {
        ev.preventDefault();
      }
      const outcome = this.studio.key_down(ev.key) as EventOutcome;
      if (outcome.needs_redraw || outcome.tool_changed || outcome.graph_changed) {
        this.handleOutcome(outcome);
      }
      this.syncCursorAttributes();
    };

    const onKeyUp = (ev: KeyboardEvent): void => {
      if (ev.key === " ") {
        const outcome = this.studio.key_up(ev.key) as EventOutcome;
        this.handleOutcome(outcome);
        this.syncCursorAttributes();
      }
    };

    const onContextMenu = (ev: MouseEvent): void => {
      ev.preventDefault();
    };

    canvas.addEventListener("pointerdown", onPointerDown);
    canvas.addEventListener("pointermove", onPointerMove);
    canvas.addEventListener("pointerup", onPointerUp);
    canvas.addEventListener("pointercancel", onPointerUp);
    canvas.addEventListener("pointerleave", onPointerLeave);
    canvas.addEventListener("wheel", onWheel, { passive: false });
    canvas.addEventListener("contextmenu", onContextMenu);
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("keyup", onKeyUp);

    const observer = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      const { width, height } = entry.contentRect;
      if (width <= 0 || height <= 0) return;
      try {
        this.studio.resize(width, height, window.devicePixelRatio || 1);
      } catch (err) {
        this.reportError(err);
      }
    });
    observer.observe(canvas);
    this.resizeObserver = observer;

    this.cleanupListeners = () => {
      canvas.removeEventListener("pointerdown", onPointerDown);
      canvas.removeEventListener("pointermove", onPointerMove);
      canvas.removeEventListener("pointerup", onPointerUp);
      canvas.removeEventListener("pointercancel", onPointerUp);
      canvas.removeEventListener("pointerleave", onPointerLeave);
      canvas.removeEventListener("wheel", onWheel);
      canvas.removeEventListener("contextmenu", onContextMenu);
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
    };
  }

  detachCanvas(): void {
    this.resizeObserver?.disconnect();
    this.resizeObserver = null;
    this.cleanupListeners?.();
    this.cleanupListeners = null;
    this.canvas = null;
  }

  setTool(tool: ToolId): void {
    this.run(() => this.studio.set_tool(tool));
  }

  setTheme(theme: ThemeId): void {
    this.run(() => {
      this.studio.set_theme(theme);
      document.documentElement.dataset.theme = theme;
    });
  }

  setDirected(directed: boolean): void {
    this.run(() => {
      this.studio.set_directed(directed);
      this.events.emit("status", directed ? "Switched to directed graph" : "Switched to undirected graph");
    });
  }

  setDefaultEdgeWeight(weight: number): void {
    this.run(() => this.studio.set_default_edge_weight(weight));
  }

  updateNode(id: number, label: string, x: number, y: number): void {
    this.run(() => this.studio.update_node(id, label, x, y));
  }

  setEdgeWeight(id: number, weight: number): void {
    this.run(() => this.studio.set_edge_weight(id, weight));
  }

  deleteSelected(): void {
    this.run(() => {
      if (this.studio.delete_selected()) {
        this.events.emit("status", "Deleted selected element");
      }
    });
  }

  clearGraph(): void {
    this.run(() => {
      this.studio.clear_graph();
      this.events.emit("status", "Cleared graph");
    });
  }

  loadSampleGraph(): void {
    this.run(() => {
      this.studio.load_sample_graph();
      this.events.emit("status", "Loaded sample weighted graph");
    });
  }

  zoomIn(): void {
    this.run(() => this.studio.zoom_in());
  }

  zoomOut(): void {
    this.run(() => this.studio.zoom_out());
  }

  resetView(): void {
    this.run(() => this.studio.reset_view());
  }

  fitView(): void {
    this.run(() => this.studio.fit_view());
  }

  exportJson(pretty = true): string | null {
    try {
      return this.studio.export_json(pretty);
    } catch (err) {
      this.reportError(err);
      return null;
    }
  }

  importJson(json: string): boolean {
    try {
      this.studio.import_json(json);
      this.syncSnapshot();
      this.events.emit("status", "Imported graph JSON");
      return true;
    } catch (err) {
      this.reportError(err);
      return false;
    }
  }

  dispose(): void {
    this.detachCanvas();
    this.studio.free();
  }

  private run(action: () => void): void {
    try {
      action();
      this.syncSnapshot();
      this.syncCursorAttributes();
    } catch (err) {
      this.reportError(err);
    }
  }

  private handleOutcome(outcome: EventOutcome): void {
    if (
      outcome.graph_changed ||
      outcome.selection_changed ||
      outcome.camera_changed ||
      outcome.tool_changed
    ) {
      this.syncSnapshot();
    }
    this.syncCursorAttributes();
  }

  private syncSnapshot(): void {
    this.currentSnapshot = this.readSnapshot();
    this.events.emit("snapshot", this.currentSnapshot);
  }

  private readSnapshot(): StudioSnapshot {
    return this.studio.get_snapshot() as StudioSnapshot;
  }

  private syncCursorAttributes(): void {
    if (!this.canvas) return;
    this.canvas.dataset.tool = this.currentSnapshot.tool;
    this.canvas.dataset.dragging = this.isDragging ? "true" : "false";
    this.canvas.dataset.panning = this.currentSnapshot.is_panning ? "true" : "false";
  }

  private reportError(err: unknown): void {
    const message = err instanceof Error ? err.message : String(err);
    this.events.emit("error", message);
  }
}
