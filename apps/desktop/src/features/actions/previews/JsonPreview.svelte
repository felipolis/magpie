<script lang="ts">
  import CircleAlert from '@lucide/svelte/icons/circle-alert';

  import { formatJson, jsonProblem } from '../convert/json';
  import CodePreview from './CodePreview.svelte';

  let { text }: { text: string } = $props();

  const problem = $derived(jsonProblem(text));
</script>

{#if problem}
  <p class="problem" role="status">
    <CircleAlert aria-hidden="true" />
    {problem.line === null
      ? 'This JSON is not valid.'
      : `This JSON breaks on line ${String(problem.line)}.`}
  </p>
  <CodePreview {text} language="json" />
{:else}
  <CodePreview text={formatJson(text)} language="json" />
{/if}

<style>
  .problem {
    --icon-size: var(--size-icon-sm);
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0 0 var(--space-3);
    color: var(--color-danger);
    font-size: var(--text-sm);
  }
</style>
