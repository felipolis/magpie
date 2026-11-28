<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  interface Props extends HTMLButtonAttributes {
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
    children: Snippet;
  }

  let { variant = 'secondary', type = 'button', children, ...rest }: Props = $props();
</script>

<button class="button {variant}" {type} {...rest}>
  {@render children()}
</button>

<style>
  .button {
    --icon-size: var(--size-icon-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1-5);
    height: var(--size-control);
    padding: 0 var(--space-3);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-md);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    white-space: nowrap;
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      border-color var(--duration-fast) var(--ease-standard);
  }

  .button:disabled {
    opacity: var(--opacity-disabled);
  }

  .primary {
    background: var(--color-accent);
    color: var(--color-accent-text);
  }

  .primary:hover:not(:disabled) {
    background: var(--color-accent-hover);
  }

  .secondary {
    background: var(--color-surface);
    border-color: var(--color-border-strong);
    box-shadow: var(--shadow-sm);
  }

  .secondary:hover:not(:disabled) {
    background: var(--color-surface-sunken);
  }

  .ghost {
    background: transparent;
    color: var(--color-text-muted);
  }

  .ghost:hover:not(:disabled) {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .danger {
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }

  .danger:hover:not(:disabled) {
    background: var(--color-danger);
    color: var(--color-accent-text);
  }

  .button:active:not(:disabled) {
    translate: 0 var(--press-offset);
  }
</style>
