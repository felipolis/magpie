import type { UnlistenFn } from '@tauri-apps/api/event';

import type { AiCapability, AiStatus } from '$lib/ipc/types';

/** The commands and event local AI needs; the real ones come from `$lib/ipc`. */
export interface LocalAiApi {
  getAiStatus(): Promise<AiStatus>;
  setAiEnabled(enabled: boolean): Promise<AiStatus>;
  setAiGpu(enabled: boolean): Promise<AiStatus>;
  deleteAiFiles(): Promise<AiStatus>;
  onAiStatusChanged(handler: (status: AiStatus) => void): Promise<UnlistenFn>;
}

/** Magpie's local AI as one window sees it, kept current by events. */
export class LocalAi {
  status = $state<AiStatus | null>(null);
  error = $state<string | null>(null);

  readonly #api: LocalAiApi;
  /** Counts the changes heard, so an older answer never replaces a newer one. */
  #changes = 0;

  constructor(api: LocalAiApi) {
    this.#api = api;
  }

  /** Whether it is on: downloading, getting ready, ready or failed. */
  get on(): boolean {
    const phase = this.status?.phase;
    return phase !== undefined && phase !== 'off' && phase !== 'unavailable';
  }

  /** Whether one of its parts works right now. */
  ready(capability: AiCapability): boolean {
    return this.status?.ready[capability] ?? false;
  }

  /** Reads the status and follows its changes; returns the unsubscriber. */
  async watch(): Promise<UnlistenFn> {
    const unlisten = await this.#api.onAiStatusChanged((status) => {
      this.#changes += 1;
      this.status = status;
    });
    const before = this.#changes;
    const status = await this.#api.getAiStatus();
    // A change heard meanwhile is newer than this answer.
    if (this.#changes === before) {
      this.status = status;
    }
    return unlisten;
  }

  async setEnabled(enabled: boolean): Promise<void> {
    await this.#attempt(() => this.#api.setAiEnabled(enabled));
  }

  /** Lets its assistant use the graphics card or not. */
  async setGpu(enabled: boolean): Promise<void> {
    await this.#attempt(() => this.#api.setAiGpu(enabled));
  }

  /** Turns it off and deletes its files. */
  async deleteFiles(): Promise<void> {
    await this.#attempt(() => this.#api.deleteAiFiles());
  }

  async #attempt(command: () => Promise<AiStatus>): Promise<void> {
    try {
      this.error = null;
      this.status = await command();
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error);
    }
  }
}

/** How far a download has come, from 0 to 1, or `null` when not downloading. */
export function downloadShare(status: AiStatus): number | null {
  if (status.phase !== 'downloading' || status.total === 0) {
    return null;
  }
  return status.done / status.total;
}
