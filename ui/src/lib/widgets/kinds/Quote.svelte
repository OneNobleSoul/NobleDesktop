<script lang="ts">
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import IconButton from '../../components/IconButton.svelte';
  import { locale, translator } from '../../state/i18n.svelte';
  import { text } from '../config';
  import { isoDay, parseDay } from '../data/calendar';
  import { useMinutes } from '../data/now.svelte';
  import { lineOfDay, linesOf } from '../data/quote';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({ another: ['Anderer Spruch', 'Another line'] });
  const minute = useMinutes();
  const lines = $derived(linesOf(text(widget, 'lines'), locale.current));
  const today = $derived(isoDay(new Date(minute.ms)));
  /** Lines skipped today. */
  let skipped = $state({ day: '', count: 0 });
  const line = $derived(lineOfDay(lines, parseDay(today)!, skipped.day === today ? skipped.count : 0));
  /** Font size at which the letters fill the area, in percent of the width. The style also keeps the longest word in one piece. */
  const fill = $derived.by(() => {
    const edge = 2 * Math.min(26, Math.max(13, Math.min(widget.w, widget.h) * 0.1));
    const area = Math.max(1, widget.w - edge) * Math.max(1, widget.h - edge);
    return (Math.sqrt((area / Math.max(14, line.length)) * 1.05) / widget.w) * 100;
  });
  const another = () => (skipped = { day: today, count: (skipped.day === today ? skipped.count : 0) + 1 });
</script>

<div class={['quote', text(widget, 'style')]}>
  <blockquote style:--fill="{fill}cqw" style:--word={Math.max(5, ...line.split(/\s+/).map((word) => word.length))}>
    {#key line}<p>{line}</p>{/key}
  </blockquote>
  {#if lines.length > 1}<div class="more"><IconButton size={28} label={t('another')} onclick={another}><RefreshCw /></IconButton></div>{/if}
</div>

<style>
  .quote { position: absolute; inset: 0; display: grid; align-items: center; padding: var(--pad); }
  blockquote {
    --w: calc(100cqw - 2 * var(--pad));
    --h: calc(100cqh - 2 * var(--pad));
    margin: 0; min-width: 0; max-height: var(--h); overflow-y: auto;
    font: 620 14px/1.18 var(--font-display); letter-spacing: -0.015em; text-wrap: balance; overflow-wrap: break-word;
    font-size: clamp(13px, min(var(--w) / (var(--word) * 0.6), var(--fill), var(--h) / 1.3), 76px);
  }
  p { animation: appear 0.5s ease-out; }
  @keyframes appear { from { opacity: 0; translate: 0 6px; } }
  .bar blockquote { padding-left: 0.55em; border-left: 0.16em solid var(--accent); }
  .center { text-align: center; }
  .more { position: absolute; right: 6px; bottom: 6px; border-radius: 9px; background: rgb(var(--surface-rgb) / 0.7); opacity: 0; transition: opacity 0.2s; }
  .quote:hover .more, .more:focus-within { opacity: 1; }
</style>
