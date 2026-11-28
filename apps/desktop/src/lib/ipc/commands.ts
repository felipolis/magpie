/**
 * Typed calls to the commands in `src-tauri/src/commands`. A failed command
 * rejects with the error message the Rust side produced.
 */
import { invoke } from '@tauri-apps/api/core';

import type {
  ClipDetail,
  ClipId,
  ClipQuery,
  ClipSummary,
  Settings,
  SettingsView,
  SourceSummary,
} from './types';

export function listClips(query: ClipQuery): Promise<ClipSummary[]> {
  return invoke('list_clips', { query });
}

export function getClip(id: ClipId): Promise<ClipDetail> {
  return invoke('get_clip', { id });
}

/** Puts a clip back on the clipboard; the popup hides itself afterwards. */
export function copyClip(id: ClipId, plainText: boolean): Promise<void> {
  return invoke('copy_clip', { id, plainText });
}

/**
 * Puts a clip on the clipboard and pastes it into the application the user
 * was in; the popup hides itself afterwards.
 */
export function pasteClip(id: ClipId, plainText: boolean): Promise<void> {
  return invoke('paste_clip', { id, plainText });
}

export function setClipPinned(id: ClipId, pinned: boolean): Promise<void> {
  return invoke('set_clip_pinned', { id, pinned });
}

export function deleteClip(id: ClipId): Promise<void> {
  return invoke('delete_clip', { id });
}

/** Removes every unpinned clip, resolving to how many were removed. */
export function clearHistory(): Promise<number> {
  return invoke('clear_history');
}

export function getSettings(): Promise<SettingsView> {
  return invoke('get_settings');
}

export function updateSettings(settings: Settings): Promise<SettingsView> {
  return invoke('update_settings', { settings });
}

export function setLaunchAtLogin(enabled: boolean): Promise<SettingsView> {
  return invoke('set_launch_at_login', { enabled });
}

export function listSources(): Promise<SourceSummary[]> {
  return invoke('list_sources');
}

export function hidePopup(): Promise<void> {
  return invoke('hide_popup');
}

export function openSettings(): Promise<void> {
  return invoke('open_settings');
}

/** Opens the popup from the widget, or closes it when it is already open. */
export function togglePopup(): Promise<void> {
  return invoke('toggle_popup');
}

/** Shows the widget's menu at the pointer. */
export function openWidgetMenu(): Promise<void> {
  return invoke('open_widget_menu');
}
