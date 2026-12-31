<!-- The settings' pages, as a bar floating over the bottom of the window. -->
<script lang="ts">
  import { PAGES, type SectionId } from './sections';

  interface Props {
    value: SectionId;
    /** The id of the panel the tabs switch. */
    panelId: string;
    onchange: (value: SectionId) => void;
  }

  let { value, panelId, onchange }: Props = $props();

  let bar = $state<HTMLDivElement>();

  /** Arrows, Home and End move between tabs, as the tabs pattern asks. */
  function handleKeydown(event: KeyboardEvent): void {
    const current = PAGES.findIndex((page) => page.id === value);
    const target = {
      ArrowRight: (current + 1) % PAGES.length,
      ArrowLeft: (current - 1 + PAGES.length) % PAGES.length,
      Home: 0,
      End: PAGES.length - 1,
    }[event.key];
    const page = target === undefined ? undefined : PAGES[target];
    if (page && target !== undefined) {
      event.preventDefault();
      onchange(page.id);
      bar?.querySelectorAll('button')[target]?.focus();
    }
  }
</script>

<div class="tabs" role="tablist" aria-label="Settings" bind:this={bar}>
  {#each PAGES as page (page.id)}
    <button
      type="button"
      role="tab"
      id="tab-{page.id}"
      aria-selected={page.id === value}
      aria-controls={panelId}
      tabindex={page.id === value ? 0 : -1}
      onkeydown={handleKeydown}
      onclick={() => {
        onchange(page.id);
      }}
    >
      <page.icon aria-hidden="true" />
      {page.tab}
    </button>
  {/each}
</div>

<style>
  .tabs {
    display: flex;
    gap: var(--space-1);
    padding: var(--space-1-5);
    border-radius: var(--radius-xl);
    background: var(--color-surface);
    box-shadow:
      0 0 0 var(--border-width) var(--color-line),
      var(--shadow-float);
  }

  button {
    --icon-size: var(--size-icon-md);

    display: grid;
    justify-items: center;
    gap: var(--space-0-5);
    min-width: var(--size-tab);
    padding: var(--space-2) var(--space-3);
    border: none;
    border-radius: var(--radius-lg);
    background: transparent;
    color: var(--color-text-muted);
    font-size: var(--text-xs);
    font-weight: var(--weight-bold);
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard);
  }

  button:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  button[aria-selected='true'] {
    background: var(--color-primary);
    color: var(--color-on-primary);
  }
</style>
