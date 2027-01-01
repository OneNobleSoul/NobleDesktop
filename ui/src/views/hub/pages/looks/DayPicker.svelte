<script lang="ts">
  import { formatDate, translator } from '$lib/state/i18n.svelte';

  /** 1 is Monday, 7 is Sunday. An empty list means every day. */
  interface Props { days: number[]; onchange: (days: number[]) => void }
  let { days, onchange }: Props = $props();
  const t = translator({ label: ['Wochentage', 'Weekdays'] });

  const all = [1, 2, 3, 4, 5, 6, 7];
  // 2024-01-01 was a Monday.
  const name = (day: number, weekday: 'short' | 'long') => formatDate(new Date(2024, 0, day), { weekday });

  function toggle(day: number): void {
    const now = days.length ? days : all;
    const next = now.includes(day) ? now.filter((d) => d !== day) : [...now, day].sort();
    onchange(next.length === 7 || next.length === 0 ? [] : next);
  }
</script>

<div role="group" aria-label={t('label')}>
  {#each all as day (day)}
    <button type="button" aria-pressed={!days.length || days.includes(day)} aria-label={name(day, 'long')} onclick={() => toggle(day)}>{name(day, 'short').slice(0, 2)}</button>
  {/each}
</div>

<style>
  div { display: flex; gap: 2px; }
  button { width: 30px; height: 28px; padding: 0; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 12.5px; font-weight: 600; }
  button:hover { background: var(--hover); }
  button[aria-pressed='true'] { background: rgb(var(--accent-rgb) / 0.2); color: var(--text); }
</style>
