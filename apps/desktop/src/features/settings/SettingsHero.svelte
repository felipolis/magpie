<!-- The banner that opens a page of the settings. -->
<script lang="ts">
  import type { SettingsPage } from './sections';

  let { page }: { page: SettingsPage } = $props();
</script>

<header
  data-theme="light"
  style:--tile="var(--color-{page.tone})"
  style:--ink="var(--color-on-{page.tone})"
>
  <div>
    <h1>{page.title}</h1>
    <p>{page.summary}</p>
  </div>
  <img src={page.scene} alt="" draggable="false" />
</header>

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    height: var(--size-settings-hero);
    padding: 0 var(--space-8);
    border-radius: var(--radius-2xl);
    background: var(--tile);
    color: var(--ink);
  }

  h1 {
    margin-bottom: var(--space-1-5);
    color: var(--color-plumage);
    font-size: var(--text-3xl);
  }

  p {
    font-size: var(--text-lg);
    font-weight: var(--weight-semibold);
  }

  img {
    width: var(--size-settings-scene);
    height: var(--size-settings-scene);
    object-fit: contain;
  }
</style>
