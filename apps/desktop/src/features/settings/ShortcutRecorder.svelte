<script lang="ts">
  import { isMac } from '$lib/platform';
  import Button from '$lib/ui/Button.svelte';
  import Kbd from '$lib/ui/Kbd.svelte';

  import { acceleratorFromPress, acceleratorKeys } from './accelerator';

  interface Props {
    shortcut: string;
    defaultShortcut: string;
    onchange: (shortcut: string) => void;
  }

  let { shortcut, defaultShortcut, onchange }: Props = $props();

  let recording = $state(false);

  function handleKeydown(event: KeyboardEvent): void {
    if (!recording) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Escape') {
      recording = false;
      return;
    }
    const recorded = acceleratorFromPress(event);
    if (recorded) {
      recording = false;
      onchange(recorded);
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="recorder" aria-live="polite">
  {#if recording}
    <span class="prompt">Press the new shortcut… <span class="hint">(Esc cancels)</span></span>
  {:else}
    <span class="keys">
      {#each acceleratorKeys(shortcut, isMac) as key, index (index)}<Kbd>{key}</Kbd>{/each}
    </span>
  {/if}
  <Button
    onclick={() => {
      recording = !recording;
    }}
  >
    {recording ? 'Cancel' : 'Change'}
  </Button>
  {#if !recording && shortcut !== defaultShortcut}
    <Button
      variant="ghost"
      onclick={() => {
        onchange(defaultShortcut);
      }}
    >
      Reset
    </Button>
  {/if}
</div>

<style>
  .recorder {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .keys {
    display: inline-flex;
    gap: var(--space-1);
  }

  .prompt {
    color: var(--color-accent);
    font-weight: var(--weight-semibold);
  }

  .hint {
    color: var(--color-text-subtle);
  }
</style>
