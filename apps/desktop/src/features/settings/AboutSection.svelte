<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';

  import Button from '$lib/ui/Button.svelte';
  import SettingRow from '$lib/ui/SettingRow.svelte';
  import SettingsCard from '$lib/ui/SettingsCard.svelte';
  import Switch from '$lib/ui/Switch.svelte';
  import type { UpdateStatus } from '$features/updates/update-status.svelte';

  import type { SettingsEditor } from './settings-editor.svelte';

  let { editor, updates }: { editor: SettingsEditor; updates: UpdateStatus } = $props();

  const version = getVersion();

  const updateDescription = $derived.by(() => {
    if (updates.error) {
      return `Could not look for updates: ${updates.error}`;
    }
    if (updates.available) {
      return `Magpie ${updates.available.version} is ready. Installing it restarts Magpie.`;
    }
    return updates.phase === 'upToDate'
      ? 'You have the latest version.'
      : 'New versions are signed and come from Magpie’s releases on GitHub.';
  });
</script>

<SettingsCard>
  <SettingRow
    label="Magpie"
    description="Everything you copy stays on this computer. Open source under the MIT License."
  >
    {#await version then number}
      <span class="version">Version {number}</span>
    {/await}
  </SettingRow>
  <SettingRow label="Updates" description={updateDescription}>
    {#if updates.available}
      <Button
        variant="primary"
        disabled={updates.phase === 'installing'}
        onclick={() => {
          void updates.install();
        }}
      >
        {updates.phase === 'installing' ? 'Updating…' : 'Restart to update'}
      </Button>
    {:else}
      <Button
        disabled={updates.phase === 'checking'}
        onclick={() => {
          void updates.check();
        }}
      >
        {updates.phase === 'checking' ? 'Looking…' : 'Check now'}
      </Button>
    {/if}
  </SettingRow>
  {#if editor.view}
    <SettingRow
      label="Look for updates automatically"
      description="A few times a day Magpie asks GitHub for its latest version. Nothing about you or your clips is sent."
    >
      <Switch
        checked={editor.view.settings.checkForUpdates}
        label="Look for updates automatically"
        onchange={(checkForUpdates) => {
          void editor.update({ checkForUpdates });
        }}
      />
    </SettingRow>
  {/if}
</SettingsCard>

<style>
  .version {
    padding: var(--space-1) var(--space-3);
    border-radius: var(--radius-full);
    background: var(--color-accent-soft);
    color: var(--color-accent);
    font-size: var(--text-sm);
    font-weight: var(--weight-bold);
  }
</style>
