/**
 * Events the Rust side emits; the names mirror `src-tauri/src/events.rs`.
 */
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import type { Settings } from './types';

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

/** A copy was just recorded in the history. */
export function onClipRecorded(handler: () => void): Promise<UnlistenFn> {
  return listen('clip-recorded', () => {
    handler();
  });
}
