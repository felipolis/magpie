<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  interface Props extends HTMLButtonAttributes {
    /** Read by screen readers and shown as a tooltip. */
    label: string;
    /** Marks a toggle that is on. */
    active?: boolean;
    tone?: 'neutral' | 'danger';
    size?: 'small' | 'medium';
    children: Snippet;
  }

  let {
    label,
    active = false,
    tone = 'neutral',
    size = 'medium',
    children,
    ...rest
  }: Props = $props();
</script>

<button
  class="icon-button {tone} {size}"
  class:active
  type="button"
  aria-label={label}
  title={label}
  {...rest}
>
  {@render children()}
</button>

<style>
  .icon-button {
    --icon-size: var(--size-icon);

    display: inline-grid;
    flex: none;
    place-items: center;
    width: var(--size-control);
    height: var(--size-control);
    padding: 0;
    border: none;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--color-text-muted);
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard),
      transform var(--duration-normal) var(--ease-spring);
  }

  .small {
    width: var(--size-control-sm);
    height: var(--size-control-sm);
  }

  .icon-button:hover:not(:disabled) {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .icon-button:active:not(:disabled) {
    background: var(--color-pressed);
    transform: scale(0.9);
  }

  .active,
  .active:hover:not(:disabled) {
    background: var(--color-rose);
    color: var(--color-on-rose);
  }

  .danger:hover:not(:disabled) {
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }

  .icon-button:disabled {
    opacity: var(--opacity-disabled);
  }
</style>
