<script lang="ts">
  import type { Theme } from '$lib/ipc/types';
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
