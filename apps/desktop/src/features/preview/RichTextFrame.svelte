<script lang="ts">
  import { documentStyle, richTextDocument } from './rich-text-document';

  let { html }: { html: string } = $props();

  const page = $derived(
    richTextDocument(html, documentStyle(getComputedStyle(document.documentElement))),
  );
</script>

<!-- An empty sandbox: no scripts, no forms, no navigation, no same-origin access. -->
<iframe title="Formatted preview" sandbox="" srcdoc={page}></iframe>

<style>
  iframe {
    width: 100%;
    height: 100%;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-document-background);
  }
</style>
