<!--
  The local AI features. Each downloads its models only when turned on, and
  deletes them when turned off; nothing ever leaves the computer.
-->
<script lang="ts">
  import type { AiFeature, AiFeatureStatus, AssistantChoice } from '$lib/ipc/types';
  import { formatBytes } from '$lib/format/bytes';
  import SegmentedControl from '$lib/ui/SegmentedControl.svelte';
  import SettingRow from '$lib/ui/SettingRow.svelte';
  import SettingsSection from '$lib/ui/SettingsSection.svelte';
  import Switch from '$lib/ui/Switch.svelte';
  import { type AiFeatures, downloadShare } from '$features/ai/ai-features.svelte';

  let { features }: { features: AiFeatures } = $props();

  interface FeatureRow {
    feature: AiFeature;
    label: string;
    description: string;
    /** What the feature does once it is on. */
    ready: string;
  }

  const INDEXED = 'On. Clips are indexed in the background.';

  const ROWS: readonly FeatureRow[] = [
    {
      feature: 'imageText',
      label: 'Search text in images',
      description: 'Reads the text in copied images and screenshots, so searching finds them.',
      ready: INDEXED,
    },
    {
      feature: 'meaning',
      label: 'Search by meaning',
      description:
        'Finds clips about what you type, even in other words or another language, images included.',
      ready: INDEXED,
    },
  ];

  const ASSISTANT = {
    label: 'Assistant',
    description:
      'Rewrites, shortens and translates text in Edit before pasting, and describes copied images so searching finds them. Standard writes better; Light needs less memory.',
    ready: 'On. Find it in Edit before pasting; images are described in the background.',
  };

  /** The assistant model that is on, as the settings name it. */
  const assistantChoice = $derived<AssistantChoice>(
    features.on('assistant') ? 'standard' : features.on('assistantLight') ? 'light' : 'off',
  );

  function chooseAssistant(choice: AssistantChoice): void {
    if (choice === 'standard') {
      void features.set('assistant', true);
    } else if (choice === 'light') {
      void features.set('assistantLight', true);
    } else {
      void features.set(assistantChoice === 'light' ? 'assistantLight' : 'assistant', false);
    }
  }

  /** What a feature is doing, in words, after its description. */
  function phaseNote(status: AiFeatureStatus, ready: string): string {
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
        return ready;
      case 'failed':
        return `It could not start: ${status.error}`;
      case 'unavailable':
        return 'Not available on this computer.';
    }
  }
</script>

{#if features.status}
  {@const status = features.status}
  {@const assistant = status[assistantChoice === 'light' ? 'assistantLight' : 'assistant']}
  {@const assistantShare = downloadShare(assistant)}
  <SettingsSection title="Local AI">
    {#each ROWS as row (row.feature)}
      {@const current = status[row.feature]}
      {@const share = downloadShare(current)}
      <SettingRow
        label={row.label}
        description={`${row.description} ${phaseNote(current, row.ready)}`}
      >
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
    <SettingRow
      label={ASSISTANT.label}
      description={assistantChoice === 'off'
        ? ASSISTANT.description
        : `${ASSISTANT.description} ${phaseNote(assistant, ASSISTANT.ready)}`}
    >
      {#if assistant.phase === 'unavailable'}
        <span class="unavailable">Not available on this computer</span>
      {:else}
        <SegmentedControl
          options={[
            { value: 'off', label: 'Off' },
            { value: 'light', label: `Light · ${formatBytes(status.assistantLight.downloadSize)}` },
            {
              value: 'standard',
              label: `Standard · ${formatBytes(status.assistant.downloadSize)}`,
            },
          ]}
          value={assistantChoice}
          label={ASSISTANT.label}
          onchange={chooseAssistant}
        />
      {/if}
      {#snippet below()}
        {#if assistantShare !== null}
          <progress max="1" value={assistantShare} aria-label="Assistant: download"></progress>
        {/if}
      {/snippet}
    </SettingRow>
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

  .unavailable {
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
  }

  .error {
    margin: 0;
    padding: 0 var(--space-4) var(--space-3);
    color: var(--color-danger);
    font-size: var(--text-sm);
  }
</style>
