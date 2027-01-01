<script lang="ts">
  // Day of a note in words. A click opens the calendar of the browser.
  import CalendarDays from '@lucide/svelte/icons/calendar-days';
  import X from '@lucide/svelte/icons/x';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import { parseDay } from '$lib/widgets/data/calendar';

  interface Props { day: string; onchange: (day: string) => void }
  let { day, onchange }: Props = $props();
  const t = translator({ choose: ['Tag wählen', 'Choose a day'], change: ['{day}, Tag ändern', '{day}, change day'], clear: ['Tag entfernen', 'Remove day'] });

  let input: HTMLInputElement;
  const date = $derived(parseDay(day));
  const other = $derived(date && date.getFullYear() !== new Date().getFullYear() ? ({ year: 'numeric' } as const) : {});
  const name = $derived(date ? formatDate(date, { weekday: 'short', day: 'numeric', month: 'short', ...other }) : '');
</script>

<span>
  <input bind:this={input} type="date" value={day} min="1970-01-01" max="9999-12-31" tabindex="-1" aria-hidden="true" onchange={(e) => e.currentTarget.validity.valid && onchange(e.currentTarget.value)} />
  <button type="button" class={{ set: name }} aria-label={name ? t('change', { day: name }) : t('choose')} onclick={() => input.showPicker()}><CalendarDays />{name || t('choose')}</button>
  {#if name}<button type="button" class="clear" aria-label={t('clear')} title={t('clear')} onclick={() => onchange('')}><X /></button>{/if}
</span>

<style>
  span { position: relative; display: inline-flex; border-radius: inherit; }
  input { position: absolute; inset: auto auto 0 0; width: 1px; height: 1px; padding: 0; border: 0; opacity: 0; pointer-events: none; }
  button { display: inline-flex; align-items: center; gap: 7px; padding: 0 var(--pad-x); border: 0; border-radius: inherit; background: transparent; color: var(--muted); font-weight: 600; white-space: nowrap; }
  button:hover { color: var(--text); }
  .set { padding-right: 6px; }
  .clear { padding: 0 8px 0 2px; opacity: 0.7; }
  .clear:hover { opacity: 1; }
  button :global(svg) { width: 14px; height: 14px; }
  .clear :global(svg) { width: 13px; height: 13px; }
</style>
