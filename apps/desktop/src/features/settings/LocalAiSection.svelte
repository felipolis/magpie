<!--
  Magpie's local AI, as one switch. It downloads its models once, when
  turned on, and keeps them until the user deletes them here; nothing ever
  leaves the computer.
-->
<script lang="ts">
  import Trash2 from '@lucide/svelte/icons/trash-2';

  import type { AiStatus } from '$lib/ipc/types';
  import { formatBytes } from '$lib/format/bytes';
  import Button from '$lib/ui/Button.svelte';
  import ConfirmDialog from '$lib/ui/ConfirmDialog.svelte';
  import SettingRow from '$lib/ui/SettingRow.svelte';
  import SettingsSection from '$lib/ui/SettingsSection.svelte';
  import Switch from '$lib/ui/Switch.svelte';
  import { type LocalAi, downloadShare } from '$features/ai/local-ai.svelte';

  let { ai }: { ai: LocalAi } = $props();

  const LABEL = 'Artificial intelligence';
  const WHAT_IT_DOES =
    'Find screenshots by the words in them and clips by what they mean, in your language or another, and rewrite, shorten or translate text before you paste it. It all runs on this computer: nothing is sent anywhere.';
  const GPU_LABEL = 'Use the graphics card';
  const GPU_NOTE =
    'Describing, reading and rewriting run several times faster on a graphics card. Without one, or with this off, the processor does the work.';

  let confirmingDelete = $state(false);

  /** What it is doing, in words, after what it does. */
  function phaseNote(status: AiStatus): string {
    switch (status.phase) {
      case 'off':
        return status.installed
          ? 'Its files are already here, so it is ready right away.'
          : `It downloads about ${formatBytes(status.downloadSize)} once.`;
      case 'downloading':
        return status.total === 0
          ? 'Starting the download…'
          : `Downloading ${formatBytes(status.done)} of ${formatBytes(status.total)}…`;
      case 'loading':
        return 'Getting ready…';
      case 'ready':
        return status.problem ? `On, but one part did not start. ${status.problem}` : 'On.';
      case 'failed':
        return `It could not start: ${status.error}`;
      case 'unavailable':
        return 'It is not available on this computer.';
    }
  }
</script>

{#if ai.status}
  {@const status = ai.status}
  {@const share = downloadShare(status)}
  <SettingsSection title={LABEL}>
    <SettingRow label={LABEL} description={`${WHAT_IT_DOES} ${phaseNote(status)}`}>
      <Switch
        checked={ai.on}
        disabled={status.phase === 'unavailable'}
        label={LABEL}
        onchange={(enabled) => {
          void ai.setEnabled(enabled);
        }}
      />
      {#snippet below()}
        {#if share !== null}
          <progress max="1" value={share} aria-label="Download"></progress>
        {/if}
      {/snippet}
    </SettingRow>
    {#if status.phase !== 'unavailable'}
      <SettingRow label={GPU_LABEL} description={GPU_NOTE}>
        <Switch
          checked={status.gpu}
          label={GPU_LABEL}
          onchange={(enabled) => {
            void ai.setGpu(enabled);
          }}
        />
      </SettingRow>
    {/if}
    {#if status.removalPending}
      <SettingRow
        label="Space on this computer"
        description={`The last ${formatBytes(status.usedBytes)} of its files are freed the next time Magpie starts.`}
      />
    {:else if status.usedBytes > 0}
      <SettingRow
        label="Space on this computer"
        description={`Its files take ${formatBytes(status.usedBytes)}. Delete them to free the space; turning it on again downloads them back.`}
      >
        <Button
          variant="danger"
          onclick={() => {
            confirmingDelete = true;
          }}
        >
          <Trash2 aria-hidden="true" />
          Delete files
        </Button>
      </SettingRow>
    {/if}
    {#if ai.error}
      <p class="error" role="alert">{ai.error}</p>
    {/if}
  </SettingsSection>

  <ConfirmDialog
    open={confirmingDelete}
    title="Delete the AI files?"
    message={`Artificial intelligence turns off and its ${formatBytes(status.usedBytes)} of files are deleted. What it found in your clips is forgotten; your clips stay.`}
    confirmLabel="Delete files"
    onconfirm={() => {
      confirmingDelete = false;
      void ai.deleteFiles();
    }}
    oncancel={() => {
      confirmingDelete = false;
    }}
  />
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
