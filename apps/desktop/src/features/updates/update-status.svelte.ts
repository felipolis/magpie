import type { UnlistenFn } from '@tauri-apps/api/event';

import type { AvailableUpdate } from '$lib/ipc/types';

/** The commands and event the update status needs; the real ones come from `$lib/ipc`. */
export interface UpdateApi {
  getUpdate(): Promise<AvailableUpdate | null>;
  checkForUpdate(): Promise<AvailableUpdate | null>;
  installUpdate(): Promise<void>;
  onUpdateAvailable(handler: (update: AvailableUpdate) => void): Promise<UnlistenFn>;
}

/** Where looking for, or installing, a newer version stands. */
type UpdatePhase = 'idle' | 'checking' | 'upToDate' | 'installing';

/**
 * A newer version of Magpie as one window sees it: found by the background
 * check or by asking, then installed when the user says so.
 */
export class UpdateStatus {
  available = $state<AvailableUpdate | null>(null);
  phase = $state<UpdatePhase>('idle');
  error = $state<string | null>(null);

  readonly #api: UpdateApi;

  constructor(api: UpdateApi) {
    this.#api = api;
  }

  /** Reads what is known and follows new findings; returns the unsubscriber. */
  async watch(): Promise<UnlistenFn> {
    const unlisten = await this.#api.onUpdateAvailable((update) => {
      this.available = update;
    });
    this.available = await this.#api.getUpdate();
    return unlisten;
  }

  async check(): Promise<void> {
    this.phase = 'checking';
    const found = await this.#attempt(() => this.#api.checkForUpdate());
    if (found !== undefined) {
      this.available = found;
    }
    this.phase = found === null ? 'upToDate' : 'idle';
  }

  /** Installs the newer version; Magpie restarts into it. */
  async install(): Promise<void> {
    this.phase = 'installing';
    await this.#attempt(() => this.#api.installUpdate());
    this.phase = 'idle';
  }

  async #attempt<T>(command: () => Promise<T>): Promise<T | undefined> {
    try {
      this.error = null;
      return await command();
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error);
      return undefined;
    }
  }
}
