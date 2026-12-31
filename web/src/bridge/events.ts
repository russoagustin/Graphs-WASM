// Event subscription and dispatch between the TypeScript UI and the WASM engine.

import type { RunnerViewDto, StudioSnapshot } from "./types";

export interface StudioEventMap {
  snapshot: StudioSnapshot;
  execution: RunnerViewDto | null;
  status: string;
  error: string;
}

type Listener<T> = (payload: T) => void;

export class StudioEventBus {
  private listeners: { [K in keyof StudioEventMap]: Set<Listener<StudioEventMap[K]>> } = {
    snapshot: new Set(),
    execution: new Set(),
    status: new Set(),
    error: new Set(),
  };

  on<K extends keyof StudioEventMap>(event: K, listener: Listener<StudioEventMap[K]>): () => void {
    this.listeners[event].add(listener);
    return () => {
      this.listeners[event].delete(listener);
    };
  }

  emit<K extends keyof StudioEventMap>(event: K, payload: StudioEventMap[K]): void {
    for (const listener of this.listeners[event]) {
      listener(payload);
    }
  }
}
