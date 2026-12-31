<!--
  A menu of options drawn by the app, so it looks the same on every system.
  It follows the listbox pattern: arrows move, Enter chooses, Escape closes.
-->
<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';

  interface Option {
    value: string;
    label: string;
  }

  interface Props {
    options: readonly Option[];
    /** The chosen option, or null to show the placeholder. */
    value: string | null;
    placeholder?: string;
    /** Read by screen readers; the visible label sits next to the menu. */
    label: string;
    onchange: (value: string) => void;
  }

  let { options, value, placeholder = '', label, onchange }: Props = $props();

  const id = $props.id();

  let root = $state<HTMLSpanElement>();
  let list = $state<HTMLUListElement>();
  let open = $state(false);
  /** Whether the list opens over the button, for want of space under it. */
  let above = $state(false);
  let active = $state(0);

  const chosen = $derived(options.find((option) => option.value === value));

  $effect(() => {
    if (open) {
      list?.children[active]?.scrollIntoView({ block: 'nearest' });
    }
  });

  function show(): void {
    active = Math.max(
      0,
      options.findIndex((option) => option.value === value),
    );
    const box = root?.getBoundingClientRect();
    above = box !== undefined && box.top > window.innerHeight - box.bottom;
    open = true;
  }

  function choose(index: number): void {
    const option = options[index];
    open = false;
    if (option && option.value !== value) {
      onchange(option.value);
    }
  }

  function handleKeydown(event: KeyboardEvent): void {
    if (!open) {
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        event.preventDefault();
        show();
      }
      return;
    }
    switch (event.key) {
      case 'ArrowDown':
        active = Math.min(active + 1, options.length - 1);
        break;
      case 'ArrowUp':
        active = Math.max(active - 1, 0);
        break;
      case 'Home':
        active = 0;
        break;
      case 'End':
        active = options.length - 1;
        break;
      case 'Enter':
      case ' ':
        choose(active);
        break;
      case 'Escape':
        open = false;
        break;
      case 'Tab':
        open = false;
        return;
      default:
        return;
    }
    event.preventDefault();
    event.stopPropagation();
  }

  function closeOutside(event: PointerEvent): void {
    if (event.target instanceof Node && !root?.contains(event.target)) {
      open = false;
    }
  }
</script>

<svelte:window onpointerdown={closeOutside} />

<span class="select" bind:this={root}>
  <button
    type="button"
    role="combobox"
    aria-label={label}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-controls="{id}-list"
    aria-activedescendant={open ? `${id}-${String(active)}` : undefined}
    onkeydown={handleKeydown}
    onclick={() => {
      if (open) {
        open = false;
      } else {
        show();
      }
    }}
  >
    {chosen?.label ?? placeholder}
    <span class="chevron" class:open><ChevronDown aria-hidden="true" /></span>
  </button>
  {#if open}
    <ul id="{id}-list" class:above role="listbox" aria-label={label} bind:this={list}>
      {#each options as option, index (option.value)}
        <!-- The keyboard reaches the options through the button, which keeps the focus. -->
        <li
          id="{id}-{index}"
          class:active={index === active}
          role="option"
          aria-selected={option.value === value}
          onpointermove={() => {
            active = index;
          }}
          onpointerup={() => {
            choose(index);
          }}
        >
          {option.label}
          {#if option.value === value}<Check aria-hidden="true" />{/if}
        </li>
      {/each}
    </ul>
  {/if}
</span>

<style>
  .select {
    --icon-size: var(--size-icon-sm);

    position: relative;
    display: inline-flex;
  }

  button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    height: var(--size-control);
    padding: 0 var(--space-3) 0 var(--space-4);
    border: none;
    border-radius: var(--radius-md);
    background: var(--color-canvas);
    font-weight: var(--weight-bold);
    white-space: nowrap;
    transition: background-color var(--duration-fast) var(--ease-standard);
  }

  button:hover {
    background: var(--color-accent-soft);
  }

  .chevron {
    display: inline-flex;
    color: var(--color-text-muted);
    transition: transform var(--duration-normal) var(--ease-standard);
  }

  .chevron.open {
    transform: rotate(180deg);
  }

  ul {
    position: absolute;
    z-index: 2;
    top: calc(100% + var(--space-1));
    right: 0;
    min-width: 100%;
    max-height: var(--size-options-height);
    margin: 0;
    padding: var(--space-1-5);
    overflow-y: auto;
    border-radius: var(--radius-lg);
    background: var(--color-surface);
    box-shadow:
      0 0 0 var(--border-width) var(--color-line),
      var(--shadow-float);
    list-style: none;
    animation: appear var(--duration-fast) var(--ease-standard);
  }

  ul.above {
    top: auto;
    bottom: calc(100% + var(--space-1));
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    font-weight: var(--weight-semibold);
    white-space: nowrap;
  }

  li.active {
    background: var(--color-accent-soft);
  }

  li[aria-selected='true'] {
    color: var(--color-accent);
  }
</style>
