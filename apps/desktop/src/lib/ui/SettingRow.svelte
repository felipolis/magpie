<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    description?: string;
    /** Content under the label row, spanning the full width. */
    below?: Snippet | undefined;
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
    padding: var(--space-4) var(--space-5);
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
    font-size: var(--text-lg);
    font-weight: var(--weight-bold);
  }

  .description {
    color: var(--color-text-muted);
    line-height: var(--leading-normal);
  }

  .control {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-2);
  }
</style>
