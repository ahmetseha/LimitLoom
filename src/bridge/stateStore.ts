import { CONTRACT_VERSION, type ViewState } from "./contract";
import type { Gateway, Unsubscribe } from "./gateway";

/**
 * Mirrors the state of the core. Every message is a complete state, so a missed one is
 * repaired by the next. Older revisions are ignored, whatever order they arrive in.
 */
export class StateStore {
  private readonly listeners = new Set<() => void>();
  private unsubscribe: Unsubscribe | undefined;
  private closed = false;

  private constructor(
    private current: ViewState,
    /** `performance.now()` when `current` arrived. */
    private arrived: number,
  ) {}

  static async connect(gateway: Gateway): Promise<StateStore> {
    // Subscribing first means nothing published during the request can be lost.
    let newest: ViewState | undefined;
    let store: StateStore | undefined;
    const unsubscribe = await gateway.onState((state) => {
      if (store) store.accept(state);
      else if (!newest || state.revision > newest.revision) newest = state;
    });
    try {
      const initial = await gateway.getState();
      if (initial.contractVersion !== CONTRACT_VERSION) {
        throw new Error("The user interface and the core have different versions.");
      }
      const latest = newest && newest.revision > initial.revision ? newest : initial;
      store = new StateStore(latest, performance.now());
      store.unsubscribe = unsubscribe;
      return store;
    } catch (error) {
      unsubscribe();
      throw error;
    }
  }

  readonly get = () => this.current;

  /** Elapsed time of the running measurement, continued from the last message. */
  elapsedMs(): number {
    const { phase, elapsedMs } = this.current.measurement;
    return phase === "running" ? elapsedMs + performance.now() - this.arrived : elapsedMs;
  }

  readonly subscribe = (listener: () => void): Unsubscribe => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  close() {
    this.closed = true;
    this.listeners.clear();
    this.unsubscribe?.();
  }

  private accept(state: ViewState) {
    if (this.closed || state.revision <= this.current.revision) return;
    this.current = state;
    this.arrived = performance.now();
    for (const listener of this.listeners) listener();
  }
}
