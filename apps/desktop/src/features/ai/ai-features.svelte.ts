import type { UnlistenFn } from '@tauri-apps/api/event';

import type { AiFeature, AiFeatureStatus, AiStatus } from '$lib/ipc/types';

/** The commands and event the AI features need; the real ones come from `$lib/ipc`. */
export interface AiApi {
  getAiStatus(): Promise<AiStatus>;
  setAiFeature(feature: AiFeature, enabled: boolean): Promise<AiStatus>;
  onAiStatusChanged(handler: (status: AiStatus) => void): Promise<UnlistenFn>;
}

/** The local AI features as one window sees them, kept current by events. */
export class AiFeatures {
  status = $state<AiStatus | null>(null);
  error = $state<string | null>(null);

  readonly #api: AiApi;

  constructor(api: AiApi) {
    this.#api = api;
  }

  /** Whether a feature's models are open and working. */
  ready(feature: AiFeature): boolean {
    return this.status?.[feature].phase === 'ready';
  }

  /** Whether a feature is on: downloading, opening, ready or failed. */
  on(feature: AiFeature): boolean {
    const phase = this.status?.[feature].phase;
    return phase !== undefined && phase !== 'off' && phase !== 'unavailable';
  }

  /** Reads the status and follows its changes; returns the unsubscriber. */
  async watch(): Promise<UnlistenFn> {
    const unlisten = await this.#api.onAiStatusChanged((status) => {
      this.status = status;
    });
    this.status = await this.#api.getAiStatus();
    return unlisten;
  }

  async set(feature: AiFeature, enabled: boolean): Promise<void> {
    try {
      this.error = null;
      this.status = await this.#api.setAiFeature(feature, enabled);
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error);
    }
  }
}

/** How far a download has come, from 0 to 1, or `null` when not downloading. */
export function downloadShare(status: AiFeatureStatus): number | null {
  if (status.phase !== 'downloading' || status.total === 0) {
    return null;
  }
  return status.done / status.total;
}
