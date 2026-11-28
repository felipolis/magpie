<script lang="ts">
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
      {filter.label}
    </button>
  {/each}
</div>

<style>
  .filters {
    display: flex;
    gap: var(--space-1);
  }

  button {
    height: var(--size-control-sm);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-full);
    background: transparent;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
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
    border-color: var(--color-accent);
    background: var(--color-accent-soft);
    color: var(--color-accent);
    font-weight: var(--weight-medium);
  }
</style>
