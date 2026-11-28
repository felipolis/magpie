<script lang="ts">
  import SegmentedControl from '$lib/ui/SegmentedControl.svelte';

  import RichTextFrame from './RichTextFrame.svelte';

  interface Props {
    text: string;
    truncated: boolean;
    html: string | null;
  }

  let { text, truncated, html }: Props = $props();

  type View = 'plain' | 'formatted';
  const VIEWS = [
    { value: 'plain', label: 'Plain' },
    { value: 'formatted', label: 'Formatted' },
  ] as const;

  let view = $state<View>('plain');
</script>

<div class="text-preview">
  {#if html}
    <SegmentedControl
      options={VIEWS}
      value={view}
      label="Preview as"
      onchange={(next) => {
        view = next;
      }}
    />
  {/if}
  <div class="content">
    {#if html && view === 'formatted'}
      <RichTextFrame {html} />
    {:else}
      <pre>{text}</pre>
    {/if}
  </div>
  {#if truncated}
    <p class="notice">The preview shows the beginning; copying gives the whole text.</p>
  {/if}
</div>

<style>
  .text-preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    height: 100%;
    min-height: 0;
  }

  .content {
    flex: 1;
    min-height: 0;
  }

  pre {
    height: 100%;
    margin: 0;
    overflow: auto;
    font-family: var(--font-ui);
    font-size: var(--text-lg);
    line-height: var(--leading-normal);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
    cursor: text;
  }

  .notice {
    margin: 0;
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
  }
</style>
