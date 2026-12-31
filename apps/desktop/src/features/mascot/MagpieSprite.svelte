<!--
  The magpie, drawn in its current pose, as tall as `--bird-size`. Frames swap like a flip-book while
  the layers around them add motion: a slow breath, a hop when the pointer
  arrives, a flutter while the wings are open, a dip on every peck.
-->
<script lang="ts">
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import type { Pose } from '@magpie/sprite';

  import blink from '$brand/magpie/blink.webp';
  import idle from '$brand/magpie/idle.webp';
  import peck from '$brand/magpie/peck.webp';
  import tilt from '$brand/magpie/tilt.webp';
  import wings from '$brand/magpie/wings.webp';

  let { pose, collected }: { pose: Pose; collected: number } = $props();

  const FRAMES: Readonly<Record<Pose, string>> = { idle, blink, tilt, wings, peck };
</script>

<div class="sprite" data-pose={pose}>
  <div class="hop">
    <div class="breath">
      <div class="action">
        {#each Object.entries(FRAMES) as [framePose, src] (framePose)}
          <img class="frame" class:shown={framePose === pose} {src} alt="" draggable="false" />
        {/each}
      </div>
    </div>
  </div>
  {#if collected > 0}
    {#key collected}
      <span class="sparkle"><Sparkles /></span>
    {/key}
  {/if}
</div>

<style>
  .sprite {
    position: relative;
    width: var(--bird-size);
    height: var(--bird-size);
    filter: var(--bird-halo) var(--bird-shadow);
  }

  .hop,
  .breath,
  .action {
    width: 100%;
    height: 100%;
  }

  /* The bird stands on its feet, so it breathes and dips from the bottom. */
  .breath,
  .action {
    transform-origin: 50% 100%;
  }

  .breath {
    animation: breathe var(--bird-breathe-duration) ease-in-out infinite;
  }

  .sprite:hover .hop {
    animation: hop var(--bird-hop-duration) var(--ease-standard);
  }

  [data-pose='wings'] .action {
    animation: flutter var(--bird-flutter-duration) ease-in-out infinite alternate;
  }

  [data-pose='peck'] .action {
    animation: peck var(--bird-peck-duration) ease-in-out infinite alternate;
  }

  .frame {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    visibility: hidden;
  }

  .frame.shown {
    visibility: visible;
  }

  .sparkle {
    --icon-size: var(--size-sparkle);

    /* Bursts just ahead of the beak in the pecking pose. */
    position: absolute;
    right: 0;
    bottom: 8%;
    color: var(--color-gold);
    opacity: 0;
    animation: sparkle var(--bird-sparkle-duration) var(--ease-standard);
  }

  @keyframes breathe {
    50% {
      transform: scale(var(--bird-breathe-scale));
    }
  }

  @keyframes hop {
    40% {
      transform: translateY(calc(-1 * var(--bird-hop-height)));
    }
  }

  @keyframes flutter {
    to {
      transform: translateY(calc(-1 * var(--bird-flutter-lift)));
    }
  }

  @keyframes peck {
    to {
      transform: translateY(var(--bird-peck-dip)) rotate(var(--bird-peck-tilt));
    }
  }

  @keyframes sparkle {
    from {
      transform: scale(0.4);
    }

    20% {
      opacity: 1;
      transform: scale(1);
    }

    to {
      opacity: 0;
      transform: translateY(calc(-1 * var(--bird-sparkle-rise))) scale(1.1);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .breath,
    .sprite:hover .hop,
    [data-pose='wings'] .action,
    [data-pose='peck'] .action {
      animation: none;
    }
  }
</style>
