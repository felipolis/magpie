<!--
  The magpie at work, on a round of candy color. The bird is black, so it
  always stands on a bright color, never straight on a dark window.
-->
<script lang="ts">
  import type { Tone } from './tone';

  interface Props {
    image: string;
    tone: Tone;
    /** Sways while something is going on. */
    lively?: boolean;
  }

  let { image, tone, lively = false }: Props = $props();
</script>

<span class="scene" class:lively style:--tile="var(--color-{tone})">
  <img src={image} alt="" draggable="false" />
</span>

<style>
  .scene {
    display: grid;
    flex: none;
    place-items: center;
    width: var(--size-scene);
    height: var(--size-scene);
    border-radius: var(--radius-full);
    background: var(--tile);
  }

  img {
    width: 78%;
    height: 78%;
    object-fit: contain;
  }

  .lively img {
    animation: sway var(--duration-pulse) ease-in-out infinite;
  }

  @keyframes sway {
    25% {
      transform: rotate(-4deg);
    }

    75% {
      transform: rotate(4deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .lively img {
      animation: none;
    }
  }
</style>
