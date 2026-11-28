<script lang="ts">
  import { primaryModifierLabel } from '$lib/platform';
  import Kbd from '$lib/ui/Kbd.svelte';

  const HINTS = [
    { keys: ['↑', '↓'], label: 'Move' },
    { keys: ['↵'], label: 'Copy' },
    { keys: ['Shift', '↵'], label: 'Plain text' },
    { keys: [primaryModifierLabel, 'P'], label: 'Pin' },
    { keys: [primaryModifierLabel, '⌫'], label: 'Delete' },
    { keys: ['Esc'], label: 'Close' },
  ];
</script>

<ul class="hints" aria-label="Keyboard shortcuts">
  {#each HINTS as hint (hint.label)}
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
    gap: var(--space-1) var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  span {
    margin-left: var(--space-0-5);
  }
</style>
