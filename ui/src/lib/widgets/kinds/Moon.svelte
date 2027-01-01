<script lang="ts">
  import { formatDate, formatNumber, translator } from '../../state/i18n.svelte';
  import { flag, text } from '../config';
  import { daysBetween } from '../data/calendar';
  import { elongation, illumination, litPath, moonPhase, nextPhase } from '../data/moon';
  import { useMinutes } from '../data/now.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    new: ['Neumond', 'New moon'],
    waxingCrescent: ['Zunehmende Sichel', 'Waxing crescent'],
    firstQuarter: ['Erstes Viertel', 'First quarter'],
    waxingGibbous: ['Zunehmender Mond', 'Waxing gibbous'],
    full: ['Vollmond', 'Full moon'],
    waningGibbous: ['Abnehmender Mond', 'Waning gibbous'],
    lastQuarter: ['Letztes Viertel', 'Last quarter'],
    waningCrescent: ['Abnehmende Sichel', 'Waning crescent'],
    lit: ['{n} % beleuchtet', '{n}% lit'],
    today: ['Heute Nacht ist Vollmond', 'The moon is full tonight'],
    tomorrow: ['Morgen ist Vollmond', 'Full moon tomorrow'],
    next: ['Vollmond am {date}', 'Full moon on {date}'],
  });
  const minute = useMinutes();
  /** The moon moves slowly, one look per half hour is enough. */
  const time = $derived(Math.floor(minute.ms / 1_800_000) * 1_800_000);
  const angle = $derived(elongation(time));
  const phase = $derived(moonPhase(angle));
  const south = $derived(text(widget, 'hemisphere') === 'south');
  const upcoming = $derived.by(() => {
    if (phase === 'full') return t('today');
    const full = new Date(nextPhase(time, 180));
    return daysBetween(new Date(time), full) === 1 ? t('tomorrow') : t('next', { date: formatDate(full, { day: 'numeric', month: 'long' }) });
  });
  const uid = $props.id();

  /** The dark seas and some craters: x, y, rx, ry. */
  const seas = [[-22, -26, 20, 16], [8, -34, 11, 9], [22, -20, 13, 11], [30, -2, 9, 12], [-34, 2, 13, 22], [-14, 12, 12, 9], [16, 4, 10, 8], [-4, -10, 7, 5]] as const;
  const craters = [[-6, 48, 6], [18, 34, 3.5], [-26, 34, 3], [4, 26, 2.5], [34, 24, 3], [-38, -30, 2.5], [44, -26, 2]] as const;
</script>

<div class="moon">
  <svg viewBox="-68 -68 136 136" role="img" aria-label="{t(phase)}, {t('lit', { n: Math.round(illumination(angle) * 100) })}">
    <defs>
      <clipPath id="{uid}-lit"><path d={litPath(angle, 60)} /></clipPath>
      <filter id="{uid}-soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="1.6" /></filter>
    </defs>
    <g transform={south ? 'rotate(180)' : undefined}>
      <circle class="dark" r="60" />
      {#snippet surface()}
        <g filter="url(#{uid}-soft)">{#each seas as [cx, cy, rx, ry], i (i)}<ellipse class="sea" {cx} {cy} {rx} {ry} />{/each}</g>
        {#each craters as [cx, cy, r], i (i)}<circle class="crater" {cx} {cy} {r} />{/each}
      {/snippet}
      <g opacity="0.16">{@render surface()}</g>
      <g clip-path="url(#{uid}-lit)">
        <circle class="light" r="60" />
        {@render surface()}
      </g>
    </g>
  </svg>
  {#if flag(widget, 'details')}
    <div class="text">
      <p class="name">{t(phase)}</p>
      <p>{t('lit', { n: formatNumber(illumination(angle) * 100) })}</p>
      <p>{upcoming}</p>
    </div>
  {/if}
</div>

<style>
  .moon { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; padding: var(--pad); --light: color-mix(in srgb, #fff8e6 82%, var(--accent2)); }
  svg { flex: 1; min-height: 0; width: 100%; filter: drop-shadow(0 0 10px rgb(var(--accent2-rgb) / 0.28)); }
  .dark { fill: light-dark(color-mix(in srgb, var(--text) 72%, var(--bg)), color-mix(in srgb, var(--bg) 78%, var(--accent2))); }
  .light { fill: var(--light); }
  .sea { fill: #8f8a86; opacity: 0.42; }
  .crater { fill: #fff; opacity: 0.55; }
  .text { flex: none; text-align: center; font-size: 13px; line-height: 1.4; color: var(--muted); }
  .name { font: 650 17px/1.3 var(--font-display); color: var(--text); }
  @container (min-aspect-ratio: 3/2) {
    .moon { flex-direction: row; justify-content: flex-start; gap: 16px; }
    svg { flex: 0 0 auto; width: calc(100cqh - 2 * var(--pad)); height: 100%; }
    .text { flex: 1; min-width: 0; text-align: left; }
    .name { font-size: clamp(14px, 6cqw, 20px); line-height: 1.15; margin-bottom: 4px; }
  }
  @container (max-width: 200px) { .name { font-size: 15px; } }
  @container (max-height: 190px) and (max-aspect-ratio: 149/100) { .text p:last-child { display: none; } }
  @container (max-width: 240px) and (max-height: 170px) {
    .moon { justify-content: center; }
    .text { display: none; }
  }
</style>
