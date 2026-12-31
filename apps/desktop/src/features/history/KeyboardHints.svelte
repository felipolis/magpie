<script lang="ts">
  import type { PickAction } from '$lib/ipc/types';
  import { primaryModifierLabel } from '$lib/platform';
  import Kbd from '$lib/ui/Kbd.svelte';

  import { pickActionPresentation } from './pick-action';

  interface Props {
    primaryAction: PickAction;
    alternateAction: PickAction | null;
  }

  let { primaryAction, alternateAction }: Props = $props();

  interface Hint {
    keys: string[];
    label: string;
  }

  const hints = $derived<Hint[]>([
    { keys: ['↑', '↓'], label: 'Move' },
    { keys: ['↵'], label: pickActionPresentation(primaryAction).label },
    ...(alternateAction
      ? [
          {
            keys: [primaryModifierLabel, '↵'],
            label: pickActionPresentation(alternateAction).label,
          },
        ]
      : []),
    { keys: ['Shift', '↵'], label: 'Plain text' },
    { keys: [primaryModifierLabel, 'E'], label: 'Edit' },
    { keys: [primaryModifierLabel, 'P'], label: 'Pin' },
    { keys: [primaryModifierLabel, '⌫'], label: 'Delete' },
    { keys: ['Esc'], label: 'Close' },
  ]);
</script>

<ul class="hints" aria-label="Keyboard shortcuts">
  {#each hints as hint (hint.label)}
    <li>
      {#each hint.keys as key (key)}<Kbd>{key}</Kbd>{/each}
      <span>{hint.label}</span>
    </li>
  {/each}
</ul>

<style>
  .hints {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--space-1) var(--space-5);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
  }

  span {
    margin-left: var(--space-0-5);
  }
</style>
