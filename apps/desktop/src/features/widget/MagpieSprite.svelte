<!--
  The magpie, drawn in its current pose. Frames swap like a flip-book while
  the layers around them add motion: a slow breath, a hop when the pointer
  arrives, a flutter while the wings are open, a dip on every peck.
-->
<script lang="ts">
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import type { Pose } from '@magpie/sprite';

  import blink from '$brand/magpie/blink.png';
  import idle from '$brand/magpie/idle.png';
  import peck from '$brand/magpie/peck.png';
  import tilt from '$brand/magpie/tilt.png';
  import wings from '$brand/magpie/wings.png';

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
    width: var(--size-widget-bird);
    height: var(--size-widget-bird);
    filter: var(--widget-halo) var(--widget-shadow);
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
    animation: breathe var(--widget-breathe-duration) ease-in-out infinite;
  }

  .sprite:hover .hop {
    animation: hop var(--widget-hop-duration) var(--ease-standard);
  }

  [data-pose='wings'] .action {
    animation: flutter var(--widget-flutter-duration) ease-in-out infinite alternate;
  }

  [data-pose='peck'] .action {
    animation: peck var(--widget-peck-duration) ease-in-out infinite alternate;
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
    --icon-size: var(--size-widget-sparkle);

    /* Bursts just ahead of the beak in the pecking pose. */
    position: absolute;
    right: 0;
    bottom: 8%;
    color: var(--sheen-teal);
    opacity: 0;
    animation: sparkle var(--widget-sparkle-duration) var(--ease-standard);
  }

  @keyframes breathe {
    50% {
      transform: scale(var(--widget-breathe-scale));
    }
  }

  @keyframes hop {
    40% {
      transform: translateY(calc(-1 * var(--widget-hop-height)));
    }
  }

  @keyframes flutter {
    to {
      transform: translateY(calc(-1 * var(--widget-flutter-lift)));
    }
  }

  @keyframes peck {
    to {
      transform: translateY(var(--widget-peck-dip)) rotate(var(--widget-peck-tilt));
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
      transform: translateY(calc(-1 * var(--widget-sparkle-rise))) scale(1.1);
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
