<script lang="ts">
  import type { PickAction, Theme } from '$lib/ipc/types';
  import { primaryModifierLabel } from '$lib/platform';
  import SegmentedControl from '$lib/ui/SegmentedControl.svelte';
  import SettingRow from '$lib/ui/SettingRow.svelte';
  import SettingsSection from '$lib/ui/SettingsSection.svelte';
  import Switch from '$lib/ui/Switch.svelte';

  import type { SettingsEditor } from './settings-editor.svelte';
  import ShortcutRecorder from './ShortcutRecorder.svelte';

  let { editor }: { editor: SettingsEditor } = $props();

  const THEMES: readonly { value: Theme; label: string }[] = [
    { value: 'system', label: 'System' },
    { value: 'light', label: 'Light' },
    { value: 'dark', label: 'Dark' },
  ];

  const PICK_ACTIONS: readonly { value: PickAction; label: string }[] = [
    { value: 'paste', label: 'Paste it' },
    { value: 'copy', label: 'Only copy it' },
  ];
</script>

{#if editor.view}
  {@const view = editor.view}
  <SettingsSection title="General">
    <SettingRow
      label="Open Magpie"
      description={view.shortcutRegistered
        ? 'Shows your history from any application.'
        : 'Another application is using this shortcut. Choose a different one.'}
    >
      <ShortcutRecorder
        shortcut={view.settings.shortcut}
        defaultShortcut={view.defaultShortcut}
        onchange={(shortcut) => {
          void editor.update({ shortcut });
        }}
      />
    </SettingRow>
    <SettingRow
      label="When you pick a clip"
      description={view.pasteUnavailable ??
        `Paste puts it straight into the app you were using. The other action is always ${primaryModifierLabel} + Enter away.`}
    >
      <SegmentedControl
        options={PICK_ACTIONS}
        value={view.settings.pickAction}
        label="When you pick a clip"
        onchange={(pickAction) => {
          void editor.update({ pickAction });
        }}
      />
    </SettingRow>
    <SettingRow
      label="Show the magpie on screen"
      description="Click the bird to open your history without leaving the app you are typing in."
    >
      <Switch
        checked={view.settings.showWidget}
        label="Show the magpie on screen"
        onchange={(showWidget) => {
          void editor.update({ showWidget });
        }}
      />
    </SettingRow>
    <SettingRow label="Start at login" description="Magpie waits quietly in the tray.">
      <Switch
        checked={view.launchAtLogin}
        label="Start at login"
        onchange={(enabled) => {
          void editor.setLaunchAtLogin(enabled);
        }}
      />
    </SettingRow>
    <SettingRow label="Appearance">
      <SegmentedControl
        options={THEMES}
        value={view.settings.theme}
        label="Appearance"
        onchange={(theme) => {
          void editor.update({ theme });
        }}
      />
    </SettingRow>
  </SettingsSection>
{/if}
