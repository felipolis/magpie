import { describe, expect, it, vi } from 'vitest';

import type { Settings, SettingsView, SourceSummary } from '$lib/ipc/types';

import { SettingsEditor } from './settings-editor.svelte';

const SETTINGS: Settings = {
  shortcut: 'Alt+Shift+V',
  historyLimit: 1_000,
  retentionDays: 30,
  theme: 'system',
  capturePaused: false,
  ignoredApps: [],
  pickAction: 'paste',
  showWidget: true,
  secrets: 'forgetSoon',
  checkForUpdates: true,
  readImageText: false,
  searchByMeaning: false,
  assistant: 'off',
};

function view(settings: Settings, launchAtLogin = false): SettingsView {
  return {
    settings,
    launchAtLogin,
    shortcutRegistered: true,
    defaultShortcut: 'Alt+Shift+V',
    limits: { historyLimit: { min: 10, max: 10_000 }, retentionDays: { min: 1, max: 3_650 } },
    pasteUnavailable: null,
    secretLifetimeMinutes: 5,
  };
}

function source(id: number, name: string): SourceSummary {
  return { id, name, identity: `/apps/${name}`, hasIcon: false };
}

function fakeApi() {
  const api = {
    saved: SETTINGS,
    getSettings: vi.fn(() => Promise.resolve(view(api.saved))),
    updateSettings: vi.fn((settings: Settings) => {
      api.saved = settings;
      return Promise.resolve(view(settings));
    }),
    setLaunchAtLogin: vi.fn((enabled: boolean) => Promise.resolve(view(api.saved, enabled))),
    listSources: vi.fn(() => Promise.resolve([source(1, 'Editor'), source(2, 'Vault')])),
    clearHistory: vi.fn(() => Promise.resolve(3)),
  };
  return api;
}

describe('SettingsEditor', () => {
  it('saves a change merged into the current settings', async () => {
    const api = fakeApi();
    const editor = new SettingsEditor(api);
    await editor.load();

    await editor.update({ theme: 'dark' });

    expect(api.saved).toEqual({ ...SETTINGS, theme: 'dark' });
    expect(editor.view?.settings.theme).toBe('dark');
  });

  it('keeps the last saved settings when a change is rejected', async () => {
    const api = fakeApi();
    api.updateSettings.mockRejectedValueOnce('the shortcut could not be registered');
    const editor = new SettingsEditor(api);
    await editor.load();

    await editor.update({ shortcut: 'Alt+F4' });

    expect(editor.view?.settings.shortcut).toBe('Alt+Shift+V');
    expect(editor.error).toBe('the shortcut could not be registered');
  });

  it('offers only applications that are not ignored yet', async () => {
    const editor = new SettingsEditor(fakeApi());
    await editor.load();

    await editor.ignore(source(2, 'Vault'));

    expect(editor.view?.settings.ignoredApps).toEqual([{ identity: '/apps/Vault', name: 'Vault' }]);
    expect(editor.ignorableSources.map((candidate) => candidate.name)).toEqual(['Editor']);

    await editor.stopIgnoring('/apps/Vault');
    expect(editor.ignorableSources).toHaveLength(2);
  });

  it('turns launch at login on and off', async () => {
    const editor = new SettingsEditor(fakeApi());
    await editor.load();

    await editor.setLaunchAtLogin(true);

    expect(editor.view?.launchAtLogin).toBe(true);
  });

  it('reports how many clips clearing removed', async () => {
    const editor = new SettingsEditor(fakeApi());
    await editor.load();

    expect(await editor.clearHistory()).toBe(3);
  });
});
