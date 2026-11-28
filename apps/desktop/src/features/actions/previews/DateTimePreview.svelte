<script lang="ts">
  import { formatRelativeTime } from '$lib/format/relative-time';

  import { parseDateTime, toIso, toLocal, toUnixSeconds, toUtc } from '../convert/date-time';
  import ValueList from './ValueList.svelte';

  interface Props {
    text: string;
    now: number;
  }

  let { text, now }: Props = $props();

  const date = $derived(parseDateTime(text));
</script>

{#if date}
  <ValueList
    values={[
      { label: 'Here', value: toLocal(date) },
      { label: 'UTC', value: toUtc(date) },
      { label: 'ISO 8601', value: toIso(date) },
      { label: 'Unix time', value: toUnixSeconds(date) },
      { label: 'From now', value: formatRelativeTime(date.getTime(), now) },
    ]}
  />
{/if}
