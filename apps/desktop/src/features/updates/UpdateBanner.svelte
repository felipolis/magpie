<!-- Tells the user a newer version is ready, in the popup. -->
<script lang="ts">
  import Button from '$lib/ui/Button.svelte';

  import type { UpdateStatus } from './update-status.svelte';

  let { status }: { status: UpdateStatus } = $props();
</script>

{#if status.available}
  <div class="update" role="status">
    <span>Magpie {status.available.version} is ready to install.</span>
    <Button
      variant="ghost"
      disabled={status.phase === 'installing'}
      onclick={() => {
        void status.install();
      }}
    >
      {status.phase === 'installing' ? 'Updating…' : 'Restart to update'}
    </Button>
  </div>
{/if}

<style>
  .update {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-1) var(--space-2) var(--space-1) var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--color-accent-soft);
  }
</style>
