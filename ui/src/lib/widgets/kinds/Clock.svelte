<script lang="ts">
  import { formatDate, locale } from '../../state/i18n.svelte';
  import { flag, text } from '../config';
  import { useMinutes, useSeconds } from '../data/now.svelte';
  import { spokenTime, timeParts } from '../data/time';
  import DotTime from '../parts/DotTime.svelte';
  import { fit } from '../parts/fit';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const minute = useMinutes();

  const style = $derived(text(widget, 'style'));
  const withSeconds = $derived(flag(widget, 'seconds') && style !== 'words');
  const second = useSeconds(() => withSeconds);
  const hour12 = $derived(flag(widget, 'hour12'));
  const withDate = $derived(flag(widget, 'date'));
  const now = $derived(new Date(withSeconds ? second.ms : minute.ms));
  const parts = $derived(timeParts(now.getHours(), now.getMinutes(), now.getSeconds(), hour12));
  const spoken = $derived(spokenTime(now.getHours(), now.getMinutes(), locale.current));
  const label = $derived(formatDate(now, { hour: 'numeric', minute: '2-digit', hour12 }));
  const dayPart = $derived((now.getHours() * 60 + now.getMinutes()) / 1440);
  const aside = $derived(withSeconds || hour12);
  /** Side by side, or below each other in a tall widget. */
  const dotLines = $derived.by(() => {
    const groups = [parts.hours.padStart(2), parts.minutes, ...(withSeconds ? [parts.seconds] : [])];
    return widget.w / widget.h < 1.15 ? groups : [groups.join(':')];
  });
  const hours = Array.from({ length: 25 }, (_, i) => i);
</script>

{#snippet date(lead = '')}
  {#if withDate || lead}
    <p class="date">{#if lead}<i>{lead}</i>{/if} {#if withDate}<b>{formatDate(now, { weekday: 'long' })}</b> <span>{formatDate(now, { day: 'numeric', month: 'long' })}</span>{/if}</p>
  {/if}
{/snippet}

{#snippet small()}
  {#if aside}
    <span class="aside">
      {#if hour12}<span>{parts.suffix}</span>{/if}
      {#if withSeconds}<span class="sec">{parts.seconds}</span>{/if}
    </span>
  {/if}
{/snippet}

<div class={['clock', style, { dated: withDate || (style === 'dots' && hour12) }]}>
  {#if style === 'stacked'}
    <time class="time" datetime="{parts.hours}:{parts.minutes}" aria-label={label} {@attach fit('00')}>
      <span>{parts.hours}</span>
      <span class="minutes">{parts.minutes}</span>
    </time>
    <div class="beside">{@render small()}{@render date()}</div>
  {:else if style === 'words'}
    <time class="spoken" datetime="{parts.hours}:{parts.minutes}" aria-label={label}>
      <span class="lead" {@attach fit(locale.current === 'de' ? 'fünf nach halb' : 'twenty-five past')}>{spoken.lead}</span>
      <span class="hour" {@attach fit(locale.current === 'de' ? 'sieben' : 'twelve')}>{spoken.hour}</span>
    </time>
    {@render date()}
  {:else if style === 'dots'}
    <time class="matrix" datetime="{parts.hours}:{parts.minutes}" aria-label={label}>
      <DotTime lines={dotLines} accent={withSeconds ? 2 : 0} />
    </time>
    {@render date(parts.suffix)}
  {:else}
    <time class="time" datetime="{parts.hours}:{parts.minutes}" aria-label={label} {@attach fit(aside ? '00:00 0' : '00:00')}>
      {parts.hours}<i {@attach fit(':')}>:</i>{parts.minutes}{@render small()}
    </time>
    {#if style === 'ruler'}
      <div class="scale" aria-hidden="true">
        {#each hours as h (h)}<i class={{ long: h % 6 === 0, past: h / 24 <= dayPart }}></i>{/each}
        <b style:left="{dayPart * 100}%"></b>
      </div>
    {/if}
    {@render date()}
  {/if}
</div>

<style>
  .clock {
    --room: calc(100cqw - 2 * var(--pad));
    --below: 0px;
    position: absolute; inset: 0; padding: var(--pad);
    display: flex; flex-direction: column; justify-content: center; gap: min(5cqh, 14px);
  }
  .dated { --below: calc(min(5cqh, 14px) + min(max(13px, 9.5cqh), 7cqw, 26px) * 1.2); }
  .time {
    font: 640 100px/0.78 var(--font-display);
    font-size: min(var(--room) / var(--em, 2.6), (100cqh - 2 * var(--pad) - var(--below)) / 0.8);
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.035em;
    white-space: nowrap;
    margin-left: -0.03em;
  }
  /* The colon of a monospaced font is as wide as a digit, so its sides are pulled in. */
  .time i { font-style: normal; font-weight: 460; opacity: 0.6; margin: 0 min(0.02em, (0.4 - var(--em, 0.3)) * 0.5em); position: relative; top: -0.06em; }
  .aside { position: relative; display: inline-block; width: 0.42em; height: 0.7em; margin-left: 0.1em; }
  .aside span { position: absolute; left: 0; top: 0; font-size: 0.3em; line-height: 0.74; letter-spacing: -0.01em; font-weight: 600; color: var(--accent); }
  .aside .sec { top: auto; bottom: 0; }
  .date { font-size: min(max(13px, 9.5cqh), 7cqw, 26px); line-height: 1.2; white-space: nowrap; color: var(--muted); }
  .date b { color: var(--text); font-weight: 650; }

  .date i { font-style: normal; font-weight: 650; color: var(--accent); }
  @container (max-width: 280px) { .date i ~ b { display: none; } }

  .matrix :global(svg) { width: min(var(--room), (100cqh - 2 * var(--pad) - var(--below)) * var(--ratio)); }
  .dots { align-items: center; }

  .scale { position: relative; display: flex; justify-content: space-between; align-items: flex-end; height: max(10px, 9cqh); }
  .scale i { width: 1.5px; height: 45%; border-radius: 1px; background: var(--text); opacity: 0.25; }
  .scale .long { height: 80%; }
  .scale .past { opacity: 0.8; }
  .scale b { position: absolute; bottom: 0; width: 4px; height: 100%; margin-left: -2px; border-radius: 2px; background: var(--accent); }
  .ruler { --ruled: calc(max(10px, 9cqh) + min(5cqh, 14px)); }
  .ruler .time { font-size: min(var(--room) / var(--em, 2.6), (100cqh - 2 * var(--pad) - var(--below) - var(--ruled)) / 0.8); }

  .stacked .time { display: grid; font-size: min(var(--room) / var(--em, 1.2), (100cqh - 2 * var(--pad) - var(--below)) / 1.62); line-height: 0.81; font-weight: 700; }
  .minutes { color: var(--accent); }
  .beside { display: flex; align-items: flex-end; gap: 10px; }
  .beside .aside { display: flex; gap: 8px; width: auto; height: auto; margin: 0; font: 640 min(max(13px, 9.5cqh), 26px)/1.2 var(--font-display); font-variant-numeric: tabular-nums; }
  .beside .aside span { position: static; font-size: 1em; line-height: 1.2; }

  .words { justify-content: space-between; }
  .words:not(.dated) { justify-content: center; }
  .spoken { display: grid; font-family: var(--font-display); }
  .spoken span { white-space: nowrap; letter-spacing: -0.03em; }
  .lead { font-size: min(var(--room) / var(--em, 7), 22cqh); font-weight: 450; line-height: 1.05; color: var(--muted); }
  .hour { font-size: min(var(--room) / var(--em, 3.2), 40cqh); font-weight: 680; line-height: 1; margin-left: -0.03em; }

  @container (min-aspect-ratio: 13/10) {
    .stacked { --below: 0px; flex-direction: row; justify-content: flex-start; gap: 7cqw; }
    .stacked .time { font-size: min(var(--room) * 0.5 / var(--em, 1.2), (100cqh - 2 * var(--pad)) / 1.62); }
    .beside { flex-direction: column; align-items: flex-start; justify-content: space-between; padding: 0.4em 0; }
    .beside:not(:has(.aside)) { justify-content: flex-end; }
    .beside .date b { display: block; }
  }
  @container (max-aspect-ratio: 13/10) { .beside:has(.aside) .date b { display: none; } }
  @container (max-height: 96px) {
    .date { display: none; }
    .dated { --below: 0px; }
  }
</style>
