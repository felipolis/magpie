<!-- Tells the user a newer version is ready, in the popup. -->
<script lang="ts">
  import Button from '$lib/ui/Button.svelte';
  import Notice from '$lib/ui/Notice.svelte';

  import type { UpdateStatus } from './update-status.svelte';

  let { status }: { status: UpdateStatus } = $props();
</script>

{#if status.available}
  <Notice tone="mint">
    Magpie {status.available.version} is ready to install.
    {#snippet action()}
      <Button
        variant="primary"
        size="small"
        disabled={status.phase === 'installing'}
        onclick={() => {
          void status.install();
        }}
      >
        {status.phase === 'installing' ? 'Updating…' : 'Restart to update'}
      </Button>
    {/snippet}
  </Notice>
{/if}
