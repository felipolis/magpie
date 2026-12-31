<script lang="ts">
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
</script>

<kbd>{@render children()}</kbd>

<style>
  kbd {
    display: inline-block;
    min-width: var(--size-icon-lg);
    padding: 0 var(--space-1-5) var(--space-0-5);
    border-radius: var(--radius-sm);
    background: var(--color-surface);
    box-shadow:
      inset 0 calc(-1 * var(--space-0-5)) 0 var(--color-line-strong),
      inset 0 0 0 var(--hairline) var(--color-line-strong);
    color: var(--color-text-muted);
    font-family: var(--font-body);
    font-size: var(--text-xs);
    font-weight: var(--weight-bold);
    line-height: var(--leading-normal);
    text-align: center;
  }
</style>
