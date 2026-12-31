<!-- The shape of a few clips, while the history is read. -->
<script lang="ts">
  let { rows }: { rows: number } = $props();
</script>

{#each { length: rows }, index (index)}
  <div class="row" aria-hidden="true">
    <span class="skeleton visual"></span>
    <span class="text">
      <span class="skeleton title"></span>
      <span class="skeleton meta"></span>
    </span>
  </div>
{/each}

<style>
  .row {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2-5);
  }

  .visual {
    width: var(--size-clip-visual);
    height: var(--size-clip-visual);
    border-radius: var(--radius-md);
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-2);
  }

  .title,
  .meta {
    width: 70%;
    height: var(--space-3);
    border-radius: var(--radius-full);
  }

  .meta {
    width: 40%;
  }
</style>
