<!--
  The local AI features. Each downloads its models only when turned on, and
  deletes them when turned off; nothing ever leaves the computer.
-->
<script lang="ts">
  import type { AiFeature, AiFeatureStatus } from '$lib/ipc/types';
  import { formatBytes } from '$lib/format/bytes';
  import SettingRow from '$lib/ui/SettingRow.svelte';
  import SettingsSection from '$lib/ui/SettingsSection.svelte';
  import Switch from '$lib/ui/Switch.svelte';
  import { type AiFeatures, downloadShare } from '$features/ai/ai-features.svelte';

  let { features }: { features: AiFeatures } = $props();

  interface FeatureRow {
    feature: AiFeature;
    label: string;
    description: string;
  }

  const ROWS: readonly FeatureRow[] = [
    {
      feature: 'imageText',
      label: 'Search text in images',
      description: 'Reads the text in copied images and screenshots, so searching finds them.',
    },
    {
      feature: 'meaning',
      label: 'Search by meaning',
      description:
        'Finds clips about what you type, even in other words or another language, images included.',
    },
  ];

  /** What a feature is doing, in words, after its description. */
  function phaseNote(status: AiFeatureStatus): string {
    switch (status.phase) {
      case 'off':
        return `Downloads ${formatBytes(status.downloadSize)} once, then works offline.`;
      case 'downloading':
        return status.total === 0
          ? 'Starting the download…'
          : `Downloading ${formatBytes(status.done)} of ${formatBytes(status.total)}…`;
      case 'loading':
        return 'Getting ready…';
      case 'ready':
        return 'On. Clips are indexed in the background.';
      case 'failed':
        return `It could not start: ${status.error}`;
      case 'unavailable':
        return 'Not available on this computer.';
    }
  }
</script>

{#if features.status}
  {@const status = features.status}
  <SettingsSection title="Smart search">
    {#each ROWS as row (row.feature)}
      {@const current = status[row.feature]}
      {@const share = downloadShare(current)}
      <SettingRow label={row.label} description={`${row.description} ${phaseNote(current)}`}>
        <Switch
          checked={features.on(row.feature)}
          disabled={current.phase === 'unavailable'}
          label={row.label}
          onchange={(enabled) => {
            void features.set(row.feature, enabled);
          }}
        />
        {#snippet below()}
          {#if share !== null}
            <progress max="1" value={share} aria-label="{row.label}: download"></progress>
          {/if}
        {/snippet}
      </SettingRow>
    {/each}
    {#if features.error}
      <p class="error" role="alert">{features.error}</p>
    {/if}
    <SettingRow
      label="Private by design"
      description="The models run on this computer. Your clips are never sent anywhere, and secrets are never indexed."
    />
  </SettingsSection>
{/if}

<style>
  progress {
    width: 100%;
    height: var(--size-progress);
    border: none;
    border-radius: var(--radius-full);
    background: var(--color-surface-sunken);
    accent-color: var(--color-accent);
  }

  progress::-webkit-progress-bar {
    border-radius: var(--radius-full);
    background: var(--color-surface-sunken);
  }

  progress::-webkit-progress-value {
    border-radius: var(--radius-full);
    background: var(--color-accent);
  }

  .error {
    margin: 0;
    padding: 0 var(--space-4) var(--space-3);
    color: var(--color-danger);
    font-size: var(--text-sm);
  }
</style>
