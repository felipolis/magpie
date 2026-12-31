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
    gap: var(--space-1-5);
  }

  p {
    overflow-wrap: anywhere;
    user-select: text;
    cursor: text;
  }

  .host {
    font-family: var(--font-display);
    font-size: var(--text-2xl);
    line-height: var(--leading-display);
  }

  .url {
    color: var(--color-accent);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }
</style>
