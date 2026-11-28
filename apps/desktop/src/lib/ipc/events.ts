/**
 * Events the Rust side emits; the names mirror `src-tauri/src/events.rs`.
 */
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import type { AiStatus, AvailableUpdate, Settings } from './types';

export function onHistoryChanged(handler: () => void): Promise<UnlistenFn> {
  return listen('history-changed', () => {
    handler();
  });
}

export function onSettingsChanged(handler: (settings: Settings) => void): Promise<UnlistenFn> {
  return listen<Settings>('settings-changed', (event) => {
    handler(event.payload);
  });
}

export function onPopupShown(handler: () => void): Promise<UnlistenFn> {
  return listen('popup-shown', () => {
    handler();
  });
}

/** A local AI feature changed phase or download progress. */
export function onAiStatusChanged(handler: (status: AiStatus) => void): Promise<UnlistenFn> {
  return listen<AiStatus>('ai-status-changed', (event) => {
    handler(event.payload);
  });
}

/** A newer version of Magpie was found. */
export function onUpdateAvailable(handler: (update: AvailableUpdate) => void): Promise<UnlistenFn> {
  return listen<AvailableUpdate>('update-available', (event) => {
    handler(event.payload);
  });
}

/** A copy was just recorded in the history. */
export function onClipRecorded(handler: () => void): Promise<UnlistenFn> {
  return listen('clip-recorded', () => {
    handler();
  });
}
