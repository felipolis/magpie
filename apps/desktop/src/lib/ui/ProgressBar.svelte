<script lang="ts">
  interface Props {
    /** How much is done, from 0 to 1. */
    value: number;
    /** What is going on, for screen readers. */
    label: string;
  }

  let { value, label }: Props = $props();
</script>

<div
  class="track"
  role="progressbar"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={100}
  aria-valuenow={Math.round(value * 100)}
>
  <span class="bar" style:transform="translateX({(value - 1) * 100}%)"></span>
</div>

<style>
  .track {
    height: var(--size-progress);
    overflow: hidden;
    border-radius: var(--radius-full);
    background: var(--color-canvas);
  }

  .bar {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--color-accent);
    transition: transform var(--duration-normal) var(--ease-standard);
  }
</style>
