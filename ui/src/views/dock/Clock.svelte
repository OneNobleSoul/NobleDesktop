<script lang="ts">
  import { formatDate } from '$lib/state/i18n.svelte';

  let { vertical }: { vertical: boolean } = $props();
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

<time class={{ vertical }} datetime={now.toISOString()} title={full}>
  {#if vertical}
    {#each time.split(':') as part, i (i)}<b>{part}</b>{/each}
    <span>{formatDate(now, { weekday: 'short' }).replace('.', '')} {formatDate(now, { day: 'numeric' })}</span>
  {:else}
    <b>{time}</b>
    <span>{day}</span>
  {/if}
</time>

<style>
  time { display: grid; align-content: center; gap: 2px; padding: 0 10px; height: var(--across); text-align: right; white-space: nowrap; }
  b { font: 650 17px/1.1 var(--font-display); font-variant-numeric: tabular-nums; }
  span { font-size: 12px; line-height: 1.2; opacity: 0.78; }
  .vertical { height: auto; width: var(--along); padding: 8px 0; text-align: center; gap: 0; }
  .vertical span { margin-top: 4px; font-size: 11.5px; }
</style>
