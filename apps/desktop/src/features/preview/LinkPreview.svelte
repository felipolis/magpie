<script lang="ts">
  let { url }: { url: string } = $props();

  const address = $derived(url.trim());
  const host = $derived(hostOf(address));

  function hostOf(value: string): string | null {
    try {
      return new URL(value).host;
    } catch {
      return null;
    }
  }
</script>

<div class="link-preview">
  {#if host}
    <p class="host">{host}</p>
  {/if}
  <p class="url">{address}</p>
</div>

<style>
  .link-preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
    user-select: text;
    cursor: text;
  }

  .host {
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
    line-height: var(--leading-tight);
  }

  .url {
    color: var(--color-accent);
    font-size: var(--text-md);
  }
</style>
