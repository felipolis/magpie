<script lang="ts">
  import X from '@lucide/svelte/icons/x';

  import type { SecretHandling } from '$lib/ipc/types';
  import IconButton from '$lib/ui/IconButton.svelte';
  import SegmentedControl from '$lib/ui/SegmentedControl.svelte';
  import Select from '$lib/ui/Select.svelte';
  import SettingRow from '$lib/ui/SettingRow.svelte';
  import SettingsSection from '$lib/ui/SettingsSection.svelte';
  import Switch from '$lib/ui/Switch.svelte';

  import type { SettingsEditor } from './settings-editor.svelte';

  let { editor }: { editor: SettingsEditor } = $props();

  /** The menu's first entry, which only prompts a choice. */
  const PROMPT = '';
  const ENCRYPTED =
    "Your history is encrypted on this computer, with a key kept in your system's credential store.";
  const UNENCRYPTED =
    'Your history is saved unencrypted: this system has no credential store to keep its key in. Install one, such as GNOME Keyring, and restart Magpie to encrypt it.';

  function secretChoices(minutes: number): readonly { value: SecretHandling; label: string }[] {
    return [
      { value: 'forgetSoon', label: `Forget after ${String(minutes)} min` },
      { value: 'dontSave', label: "Don't save" },
      { value: 'keep', label: 'Keep' },
    ];
  }
</script>

{#if editor.view}
  {@const view = editor.view}
  <SettingsSection title="Privacy">
    <SettingRow
      label="Pause capturing"
      description="While paused, nothing you copy is saved. Also in the tray menu."
    >
      <Switch
        checked={view.settings.capturePaused}
        label="Pause capturing"
        onchange={(capturePaused) => {
          void editor.update({ capturePaused });
        }}
      />
    </SettingRow>
    <SettingRow
      label="Ignored applications"
      description="Copies from these applications are never saved."
    >
      {#if editor.ignorableSources.length > 0}
        <Select
          label="Ignore an application"
          value={PROMPT}
          options={[
            { value: PROMPT, label: 'Add application…' },
            ...editor.ignorableSources.map((source) => ({
              value: source.identity,
              label: source.name,
            })),
          ]}
          onchange={(identity) => {
            const source = editor.ignorableSources.find(
              (candidate) => candidate.identity === identity,
            );
            if (source) {
              void editor.ignore(source);
            }
          }}
        />
      {/if}
      {#snippet below()}
        {#if view.settings.ignoredApps.length === 0}
          <p class="empty">
            None yet. Applications appear in the menu once you copy something from them.
          </p>
        {:else}
          <ul class="apps">
            {#each view.settings.ignoredApps as app (app.identity)}
              <li>
                <span class="name">{app.name}</span>
                <span class="identity">{app.identity}</span>
                <IconButton
                  label="Stop ignoring {app.name}"
                  onclick={() => {
                    void editor.stopIgnoring(app.identity);
                  }}
                >
                  <X />
                </IconButton>
              </li>
            {/each}
          </ul>
        {/if}
      {/snippet}
    </SettingRow>
    <SettingRow
      label="Secrets you copy"
      description="Passwords, API keys, tokens, card numbers and CPFs stay hidden in the history. Pinned ones are always kept."
    >
      <SegmentedControl
        options={secretChoices(view.secretLifetimeMinutes)}
        value={view.settings.secrets}
        label="Secrets you copy"
        onchange={(secrets) => {
          void editor.update({ secrets });
        }}
      />
    </SettingRow>
    <SettingRow
      label="Password managers"
      description="Copies that password managers mark as private are never saved, whatever these settings say."
    />
    <SettingRow label="Encryption" description={view.historyEncrypted ? ENCRYPTED : UNENCRYPTED} />
  </SettingsSection>
{/if}

<style>
  .empty {
    margin: 0;
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
  }

  .apps {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-left: var(--space-3);
    border-radius: var(--radius-md);
    background: var(--color-surface-sunken);
  }

  .name {
    flex: none;
    font-weight: var(--weight-medium);
  }

  .identity {
    flex: 1;
    overflow: hidden;
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
