<script lang="ts">
  import type { FocusState } from '$lib/types';

  let { focus }: { focus: FocusState } = $props();
  let now = $state(Date.now());

  $effect(() => {
    if (!focus.running) return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });

  const left = $derived(focus.running ? Math.max(0, focus.endsAt - now) : focus.remainingMs);
  const share = $derived(focus.totalMs ? left / focus.totalMs : 0);
  const LENGTH = 2 * Math.PI * 20;
</script>

<span class={['ring', { rest: focus.phase !== 'work', paused: !focus.running }]}>
  <svg viewBox="0 0 48 48" aria-hidden="true">
    <circle cx="24" cy="24" r="20" />
    <circle cx="24" cy="24" r="20" class="left" stroke-dasharray={LENGTH} stroke-dashoffset={LENGTH * (1 - share)} transform="rotate(-90 24 24)" />
  </svg>
  <b>{left < 60_000 ? Math.ceil(left / 1000) : Math.ceil(left / 60_000)}</b>
</span>

<style>
  .ring { --ring: var(--accent); display: grid; place-items: center; width: 100%; height: 100%; }
  .rest { --ring: var(--accent2); }
  svg, b { grid-area: 1 / 1; }
  svg { width: 100%; height: 100%; }
  circle { fill: none; stroke: currentColor; stroke-width: 4; opacity: 0.18; }
  .left { stroke: var(--ring); stroke-linecap: round; opacity: 1; }
  b { font: 700 calc(var(--icon) * 0.34) / 1 var(--font-display); font-variant-numeric: tabular-nums; }
  .paused .left { stroke-dasharray: 3 5.976; stroke-dashoffset: 0; stroke-linecap: butt; }
  .paused b { opacity: 0.6; }
</style>
