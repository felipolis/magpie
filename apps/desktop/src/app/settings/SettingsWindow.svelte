<script lang="ts">
  import { onMount } from 'svelte';

  import AboutSection from '$features/settings/AboutSection.svelte';
  import GeneralSection from '$features/settings/GeneralSection.svelte';
  import HistorySection from '$features/settings/HistorySection.svelte';
  import PrivacySection from '$features/settings/PrivacySection.svelte';
  import { SettingsEditor } from '$features/settings/settings-editor.svelte';
  import {
    clearHistory,
    getSettings,
    listSources,
    setLaunchAtLogin,
    updateSettings,
  } from '$lib/ipc/commands';
  import { onHistoryChanged, onSettingsChanged } from '$lib/ipc/events';
  import { applyTheme, followSystemTheme } from '$lib/theme';

  const editor = new SettingsEditor({
    getSettings,
    updateSettings,
    setLaunchAtLogin,
    listSources,
    clearHistory,
  });

  $effect(() => {
    if (editor.view) {
      applyTheme(editor.view.settings.theme);
    }
  });

  onMount(() => {
    const stopFollowingTheme = followSystemTheme();
    // Another window (or the tray) may change settings or the history.
    const subscriptions = [
      onSettingsChanged(() => void editor.load()),
      onHistoryChanged(() => void editor.load()),
    ];
    void editor.load();

    return () => {
      stopFollowingTheme();
      for (const subscription of subscriptions) {
        void subscription.then((unlisten) => {
          unlisten();
        });
      }
    };
  });
</script>

<main>
  <h1>Settings</h1>
  {#if editor.error}
    <p class="error" role="alert">{editor.error}</p>
  {/if}
  <GeneralSection {editor} />
  <HistorySection {editor} />
  <PrivacySection {editor} />
  <AboutSection />
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    min-height: 100vh;
    padding: var(--space-6);
    overflow-y: auto;
  }

  h1 {
    margin: 0;
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
  }

  .error {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }
</style>
