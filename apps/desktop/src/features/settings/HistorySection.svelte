<script lang="ts">
  import Button from '$lib/ui/Button.svelte';
  import ConfirmDialog from '$lib/ui/ConfirmDialog.svelte';
  import Select from '$lib/ui/Select.svelte';
  import SettingRow from '$lib/ui/SettingRow.svelte';
  import SettingsSection from '$lib/ui/SettingsSection.svelte';

  import { FOREVER, historyLimitChoices, retentionChoices, retentionFromChoice } from './choices';
  import type { SettingsEditor } from './settings-editor.svelte';

  let { editor }: { editor: SettingsEditor } = $props();

  let confirming = $state(false);
  let cleared = $state<number | null>(null);

  async function clear(): Promise<void> {
    confirming = false;
    cleared = (await editor.clearHistory()) ?? null;
  }
</script>

{#if editor.view}
  {@const view = editor.view}
  <SettingsSection title="History">
    <SettingRow label="Keep up to" description="The oldest clips make room for new ones.">
      <Select
        label="Keep up to"
        options={historyLimitChoices(view.settings.historyLimit, view.limits.historyLimit)}
        value={String(view.settings.historyLimit)}
        onchange={(value) => {
          void editor.update({ historyLimit: Number(value) });
        }}
      />
    </SettingRow>
    <SettingRow label="Keep clips for" description="Pinned clips are always kept.">
      <Select
        label="Keep clips for"
        options={retentionChoices(view.settings.retentionDays, view.limits.retentionDays)}
        value={view.settings.retentionDays === null ? FOREVER : String(view.settings.retentionDays)}
        onchange={(value) => {
          void editor.update({ retentionDays: retentionFromChoice(value) });
        }}
      />
    </SettingRow>
    <SettingRow
      label="Clear history"
      description={cleared === null
        ? 'Removes every clip except the pinned ones.'
        : `Removed ${String(cleared)} ${cleared === 1 ? 'clip' : 'clips'}.`}
    >
      <Button
        variant="danger"
        onclick={() => {
          confirming = true;
        }}
      >
        Clear…
      </Button>
    </SettingRow>
  </SettingsSection>

  <ConfirmDialog
    open={confirming}
    title="Clear your history?"
    message="Every clip except the pinned ones will be removed. This cannot be undone."
    confirmLabel="Clear history"
    onconfirm={() => {
      void clear();
    }}
    oncancel={() => {
      confirming = false;
    }}
  />
{/if}
