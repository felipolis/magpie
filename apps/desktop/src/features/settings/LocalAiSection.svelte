<!--
  Magpie's local AI: one button downloads it, and it is ready when the
  download ends. It stays until the user removes it here; nothing ever
  leaves the computer.
-->
<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import Download from '@lucide/svelte/icons/download';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import Trash2 from '@lucide/svelte/icons/trash-2';

  import { type LocalAi, downloadShare } from '$features/ai/local-ai.svelte';
  import { formatBytes } from '$lib/format/bytes';
  import type { AiStatus } from '$lib/ipc/types';
  import Button from '$lib/ui/Button.svelte';
  import ConfirmDialog from '$lib/ui/ConfirmDialog.svelte';
  import ProgressBar from '$lib/ui/ProgressBar.svelte';
  import SettingRow from '$lib/ui/SettingRow.svelte';
  import SettingsCard from '$lib/ui/SettingsCard.svelte';
  import Spinner from '$lib/ui/Spinner.svelte';

  let { ai }: { ai: LocalAi } = $props();

  const WHAT_IT_DOES =
    'Finds screenshots by the words in them and clips by what they mean, and rewrites or translates text before you paste it. It all runs on this computer: nothing is sent anywhere.';

  let confirmingRemoval = $state(false);

  /** What the user should know about where it stands, if anything. */
  function note(status: AiStatus): string | null {
    switch (status.phase) {
      case 'downloading':
        return status.total === 0
          ? 'Starting the download…'
          : `Downloading ${formatBytes(status.done)} of ${formatBytes(status.total)}. You can close this window.`;
      case 'failed':
        return `It could not start: ${status.error}`;
      case 'ready':
        return status.problem && `One part is not working. ${status.problem}`;
      case 'unavailable':
        return 'It is not available on this computer.';
      case 'off':
      case 'loading':
        return null;
    }
  }
</script>

{#snippet start(label: string, Icon: typeof Download)}
  <Button
    variant="primary"
    onclick={() => {
      void ai.start();
    }}
  >
    <Icon aria-hidden="true" />
    {label}
  </Button>
{/snippet}

{#if ai.status}
  {@const status = ai.status}
  {@const share = downloadShare(status)}
  {@const text = note(status)}
  {@const busy = status.phase === 'downloading' || status.phase === 'loading'}
  {@const broken = status.phase === 'failed' || status.problem !== null}
  {#snippet details()}
    {#if share !== null}
      <ProgressBar value={share} label="Download" />
    {/if}
    {#if text}
      <p class={['note', { broken }]}>{text}</p>
    {/if}
  {/snippet}
  <SettingsCard>
    <SettingRow
      label="Artificial intelligence"
      description={WHAT_IT_DOES}
      below={share !== null || text ? details : undefined}
    >
      {#if status.phase === 'downloading'}
        <Button
          onclick={() => {
            void ai.cancel();
          }}
        >
          Cancel
        </Button>
      {:else if status.phase === 'loading'}
        <span class="state"><Spinner /> Getting ready…</span>
      {:else if broken}
        {@render start('Try again', RotateCw)}
      {:else if status.phase === 'ready'}
        <span class="state ready"><Check aria-hidden="true" /> Ready</span>
      {:else if status.phase === 'off' && status.installed}
        {@render start('Turn on', Sparkles)}
      {:else if status.phase === 'off'}
        {@render start(`Download ${formatBytes(status.downloadSize)}`, Download)}
      {/if}
    </SettingRow>
    {#if status.removalPending}
      <SettingRow
        label="Space on this computer"
        description={`The last ${formatBytes(status.usedBytes)} are freed the next time Magpie starts.`}
      />
    {:else if status.usedBytes > 0 && !busy}
      <SettingRow
        label="Space on this computer"
        description={`It takes ${formatBytes(status.usedBytes)}.`}
      >
        <Button
          variant="danger"
          onclick={() => {
            confirmingRemoval = true;
          }}
        >
          <Trash2 aria-hidden="true" />
          Remove
        </Button>
      </SettingRow>
    {/if}
    {#if ai.error}
      <p class="error" role="alert">{ai.error}</p>
    {/if}
  </SettingsCard>

  <ConfirmDialog
    open={confirmingRemoval}
    title="Remove artificial intelligence?"
    message={`This frees ${formatBytes(status.usedBytes)} and forgets what it found in your clips. Your clips stay, and you can download it again any time.`}
    confirmLabel="Remove"
    onconfirm={() => {
      confirmingRemoval = false;
      void ai.remove();
    }}
    oncancel={() => {
      confirmingRemoval = false;
    }}
  />
{/if}

<style>
  .state {
    --icon-size: var(--size-icon-sm);

    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    padding: var(--space-1-5) var(--space-3);
    border-radius: var(--radius-full);
    background: var(--color-canvas);
    font-weight: var(--weight-bold);
  }

  .ready {
    background: var(--color-mint);
    color: var(--color-on-mint);
  }

  .note {
    color: var(--color-text-muted);
    font-weight: var(--weight-semibold);
  }

  /* Under the progress bar. */
  .note:not(:first-child) {
    margin-top: var(--space-2);
  }

  .note.broken,
  .error {
    color: var(--color-danger);
  }

  .error {
    padding: var(--space-3) var(--space-5);
    font-weight: var(--weight-semibold);
  }
</style>
