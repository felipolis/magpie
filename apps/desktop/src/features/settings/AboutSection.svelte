<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';

  import SettingRow from '$lib/ui/SettingRow.svelte';
  import SettingsSection from '$lib/ui/SettingsSection.svelte';

  const version = getVersion();
</script>

<SettingsSection title="About">
  <SettingRow
    label="Magpie"
    description="Everything you copy stays on this computer. Open source under the MIT License."
  >
    {#await version then number}
      <span class="version">Version {number}</span>
    {/await}
  </SettingRow>
</SettingsSection>

<style>
  .version {
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
  }
</style>
