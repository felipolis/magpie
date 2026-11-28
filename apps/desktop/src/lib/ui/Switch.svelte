<script lang="ts">
  interface Props {
    checked: boolean;
    /** Read by screen readers; the visible label sits next to the switch. */
    label: string;
    disabled?: boolean;
    onchange: (checked: boolean) => void;
  }

  let { checked, label, disabled = false, onchange }: Props = $props();
</script>

<button
  class="switch"
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  onclick={() => {
    onchange(!checked);
  }}
>
  <span class="thumb"></span>
</button>

<style>
  .switch {
    position: relative;
    flex: none;
    width: var(--size-switch-width);
    height: var(--size-switch-height);
    padding: 0;
    border: var(--border-width) solid var(--color-border-strong);
    border-radius: var(--radius-full);
    background: var(--color-surface-sunken);
    transition:
      background-color var(--duration-normal) var(--ease-standard),
      border-color var(--duration-normal) var(--ease-standard);
  }

  .thumb {
    position: absolute;
    inset-block: var(--space-0-5);
    left: var(--space-0-5);
    aspect-ratio: 1;
    border-radius: var(--radius-full);
    background: var(--color-text-subtle);
    transition:
      translate var(--duration-normal) var(--ease-standard),
      background-color var(--duration-normal) var(--ease-standard);
  }

  .switch[aria-checked='true'] {
    border-color: var(--color-accent);
    background: var(--color-accent);
  }

  .switch[aria-checked='true'] .thumb {
    /* The distance between the two thumb positions: track width minus height. */
    translate: calc(var(--size-switch-width) - var(--size-switch-height)) 0;
    background: var(--color-accent-text);
  }

  .switch:disabled {
    opacity: var(--opacity-disabled);
  }
</style>
