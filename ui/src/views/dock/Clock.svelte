<script lang="ts">
  import { formatDate } from '$lib/state/i18n.svelte';

  interface Props {
    vertical: boolean;
    /** What a click opens. */
    label: string;
    /** Without it the clock only shows the time. */
    onclick?: () => void;
  }
  let { vertical, label, onclick }: Props = $props();
  let now = $state(new Date());

  $effect(() => {
    // One timer per minute, set again each time so it stays on the full minute after sleep.
    let timer: ReturnType<typeof setTimeout>;
    const tick = () => {
      now = new Date();
      timer = setTimeout(tick, 60_020 - (Date.now() % 60_000));
    };
    tick();
    const wake = () => {
      if (document.hidden) return;
      clearTimeout(timer);
      tick();
    };
    document.addEventListener('visibilitychange', wake);
    return () => {
      clearTimeout(timer);
      document.removeEventListener('visibilitychange', wake);
    };
  });

  const time = $derived(formatDate(now, { hour: '2-digit', minute: '2-digit' }));
  const day = $derived(formatDate(now, { weekday: 'short', day: 'numeric', month: 'short' }).replace(/[.,]/g, ''));
  const full = $derived(formatDate(now, { dateStyle: 'full' }));
</script>

{#snippet face()}
  <time class={{ vertical }} datetime={now.toISOString()}>
    {#if vertical}
      {#each time.split(':') as part, i (i)}<b>{part}</b>{/each}
      <span>{formatDate(now, { weekday: 'short' }).replace('.', '')} {formatDate(now, { day: 'numeric' })}</span>
    {:else}
      <b>{time}</b>
      <span>{day}</span>
    {/if}
  </time>
{/snippet}

{#if onclick}
  <button type="button" data-slot data-label={full} aria-label="{time}, {full}, {label}" {onclick}>{@render face()}</button>
{:else}
  <span data-slot data-label={full}>{@render face()}</span>
{/if}

<style>
  button { position: relative; flex: none; padding: 0; border: 0; border-radius: calc(var(--icon) * 0.26); background: transparent; color: inherit; transition: background 0.15s; }
  /* The gap to the screen edge belongs to the button, so it is hit without aiming. */
  button::after { content: ''; position: absolute; inset: 0; margin: var(--reach-out); }
  button:hover { background: rgb(var(--text-rgb) / 0.07); }
  button:focus-visible { outline-offset: -4px; }
  time { display: grid; align-content: center; gap: 2px; padding: 0 10px; height: var(--across); text-align: right; white-space: nowrap; }
  b { font: 650 17px/1.1 var(--font-display); font-variant-numeric: tabular-nums; }
  time span { font-size: 12px; line-height: 1.2; opacity: 0.78; }
  .vertical { height: auto; width: var(--along); padding: 8px 0; text-align: center; gap: 0; }
  .vertical span { margin-top: 4px; font-size: 11.5px; }
</style>
