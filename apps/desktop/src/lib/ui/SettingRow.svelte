<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    description?: string;
    /** Content under the label row, spanning the full width. */
    below?: Snippet;
    children?: Snippet;
  }

  let { label, description, below, children }: Props = $props();
</script>

<div class="row">
  <div class="main">
    <div class="text">
      <span class="label">{label}</span>
      {#if description}
        <span class="description">{description}</span>
      {/if}
    </div>
    {#if children}
      <div class="control">{@render children()}</div>
    {/if}
  </div>
  {#if below}
    <div class="below">{@render below()}</div>
  {/if}
</div>

<style>
  .row {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
  }

  .main {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: var(--space-0-5);
    max-width: var(--size-settings-label);
  }

  .label {
    font-weight: var(--weight-medium);
  }

  .description {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
  }

  .control {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-2);
  }
</style>
