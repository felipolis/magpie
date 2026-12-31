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
      data-kind={filter.tint}
      title="{filter.label} ({primaryModifierLabel} {index + 1})"
      onclick={() => {
        onchange(filter.value);
      }}
    >
      <filter.icon aria-hidden="true" />
      {filter.label}
    </button>
  {/each}
</div>

<style>
  .filters {
    display: flex;
    flex: none;
    gap: var(--space-1);
  }

  /* Each filter wears the colors of the clips it shows. */
  button {
    --icon-size: var(--size-icon-sm);

    display: inline-flex;
    flex: 1 1 auto;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    height: var(--size-control-sm);
    padding: 0 var(--space-1-5);
    border: none;
    border-radius: var(--radius-full);
    background: var(--kind-tile, var(--color-accent-soft));
    color: var(--kind-ink, var(--color-accent));
    font-size: var(--text-sm);
    font-weight: var(--weight-bold);
    white-space: nowrap;
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard),
      transform var(--duration-normal) var(--ease-spring);
  }

  button:hover {
    transform: translateY(calc(-1 * var(--border-width)));
  }

  button:active {
    transform: scale(0.95);
  }

  button[aria-checked='true'] {
    background: var(--color-primary);
    color: var(--color-on-primary);
  }
</style>
