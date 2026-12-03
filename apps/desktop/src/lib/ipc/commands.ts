/**
 * Typed calls to the commands in `src-tauri/src/commands`. A failed command
 * rejects with the error message the Rust side produced.
 */
import { invoke } from '@tauri-apps/api/core';

import type {
  AiStatus,
  AvailableUpdate,
  ClipDetail,
  ClipFilter,
  ClipId,
  ClipQuery,
  ClipSummary,
  MeaningMatches,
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

/** Puts a text prepared in the popup on the clipboard; the popup hides. */
export function copyText(text: string): Promise<void> {
  return invoke('copy_text', { text });
}

/** Puts a text prepared in the popup on the clipboard and pastes it. */
export function pasteText(text: string): Promise<void> {
  return invoke('paste_text', { text });
}

/** Opens a web page, an email or a phone call in its default app. */
export function openUrl(url: string): Promise<void> {
  return invoke('open_url', { url });
}

/** Shows a file or folder in the system's file manager. */
export function revealPath(path: string): Promise<void> {
  return invoke('reveal_path', { path });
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

export function getAiStatus(): Promise<AiStatus> {
  return invoke('get_ai_status');
}

/** Turns local AI on (downloading what it needs once) or off (keeping its files). */
export function setAiEnabled(enabled: boolean): Promise<AiStatus> {
  return invoke('set_ai_enabled', { enabled });
}

/** Lets local AI's assistant use the graphics card or not. */
export function setAiGpu(enabled: boolean): Promise<AiStatus> {
  return invoke('set_ai_gpu', { enabled });
}

/** Turns local AI off and deletes its files, freeing the space. */
export function deleteAiFiles(): Promise<AiStatus> {
  return invoke('delete_ai_files');
}

/** A text rewritten by the assistant as the instruction says. */
export function assist(instruction: string, text: string): Promise<string> {
  return invoke('assist', { instruction, text });
}

/** What a search finds through its English translation and by meaning. */
export function searchByMeaning(search: string, filter: ClipFilter): Promise<MeaningMatches> {
  return invoke('search_by_meaning', { search, filter });
}

/** The newer version found so far, if any. */
export function getUpdate(): Promise<AvailableUpdate | null> {
  return invoke('get_update');
}

/** Looks for a newer version now. */
export function checkForUpdate(): Promise<AvailableUpdate | null> {
  return invoke('check_for_update');
}

/** Installs the newer version and restarts Magpie into it. */
export function installUpdate(): Promise<void> {
  return invoke('install_update');
}

/** Shows the widget's menu at the pointer. */
export function openWidgetMenu(): Promise<void> {
  return invoke('open_widget_menu');
}
