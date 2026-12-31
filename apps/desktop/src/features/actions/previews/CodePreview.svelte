<script lang="ts">
  import { highlight, type HighlightLanguage } from './highlight';

  interface Props {
    text: string;
    /** The language, when known; otherwise the best fit is detected. */
    language?: HighlightLanguage;
  }

  let { text, language }: Props = $props();

  const highlighted = $derived(highlight(text, language));
</script>

<div class="code">
  {#if highlighted.language && !language}
    <p class="language">{highlighted.language}</p>
  {/if}
  <!-- highlight.js escapes the text; the markup only adds token spans. -->
  <!-- eslint-disable-next-line svelte/no-at-html-tags -->
  <pre><code>{@html highlighted.html}</code></pre>
</div>

<style>
  .code {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
  }

  .language {
    align-self: flex-start;
    padding: var(--space-0-5) var(--space-2);
    border-radius: var(--radius-full);
    background: var(--color-accent-soft);
    color: var(--color-accent);
    font-size: var(--text-xs);
    font-weight: var(--weight-bold);
  }

  pre {
    flex: 1;
    min-height: 0;
    margin: 0;
    padding: var(--space-4);
    overflow: auto;
    border-radius: var(--radius-lg);
    background: var(--color-surface-sunken);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
    user-select: text;
    cursor: text;
  }

  code {
    font-family: inherit;
  }

  pre :global(.hljs-keyword),
  pre :global(.hljs-built_in),
  pre :global(.hljs-literal),
  pre :global(.hljs-type) {
    color: var(--color-code-keyword);
  }

  pre :global(.hljs-string),
  pre :global(.hljs-regexp) {
    color: var(--color-code-string);
  }

  pre :global(.hljs-number),
  pre :global(.hljs-symbol) {
    color: var(--color-code-number);
  }

  pre :global(.hljs-comment),
  pre :global(.hljs-meta) {
    color: var(--color-code-comment);
    font-style: italic;
  }

  pre :global(.hljs-title),
  pre :global(.hljs-section),
  pre :global(.hljs-name) {
    color: var(--color-code-title);
  }

  pre :global(.hljs-attr),
  pre :global(.hljs-attribute),
  pre :global(.hljs-property),
  pre :global(.hljs-variable) {
    color: var(--color-code-attribute);
  }
</style>
