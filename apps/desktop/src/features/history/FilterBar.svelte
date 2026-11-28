<script lang="ts">
  import Check from '@lucide/svelte/icons/check';

  import type { ClipFilter } from '$lib/ipc/types';
  import { primaryModifierLabel } from '$lib/platform';

  import { FILTERS } from './filters';

  interface Props {
    value: ClipFilter;
    onchange: (filter: ClipFilter) => void;
  }

  let { value, onchange }: Props = $props();
</script>

<div class="filters" role="radiogroup" aria-label="Show">
  {#each FILTERS as filter, index (filter.value)}
    <button
      type="button"
      role="radio"
      tabindex="-1"
      aria-checked={filter.value === value}
      title="{filter.label} ({primaryModifierLabel} {index + 1})"
      onclick={() => {
        onchange(filter.value);
      }}
    >
      {#if filter.value === value}<Check aria-hidden="true" />{/if}
      {filter.label}
    </button>
  {/each}
</div>

<style>
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1-5);
  }

  button {
    --icon-size: var(--size-icon-sm);
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    height: var(--size-control-sm);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-border-strong);
    border-radius: var(--radius-full);
    background: transparent;
    color: var(--color-text-muted);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      border-color var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard);
  }

  button:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  button[aria-checked='true'] {
    padding-left: var(--space-2);
    border-color: var(--color-accent);
    background: var(--color-accent-soft);
    color: var(--color-accent);
  }
</style>
