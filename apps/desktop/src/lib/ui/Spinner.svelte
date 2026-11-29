<script lang="ts">
  import LoaderCircle from '@lucide/svelte/icons/loader-circle';
</script>

<!-- Decorative: whatever shows it also says in words that work is going on. -->
<span class="spinner" aria-hidden="true">
  <LoaderCircle />
</span>

<style>
  .spinner {
    display: inline-flex;
    flex: none;
    animation: spin var(--duration-spin) linear infinite;
  }

  @keyframes spin {
    to {
      rotate: 1turn;
    }
  }
</style>
