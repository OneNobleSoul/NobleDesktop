<script lang="ts">
  // Sleeve for music without artwork: a record in the colours of the look, different for each title.
  let { seed }: { seed: string } = $props();
  const n = $derived([...seed].reduce((sum, c) => (sum * 33 + c.charCodeAt(0)) >>> 0, 5381));
  const turn = $derived(n % 360);
  const shift = $derived(18 + (n % 5) * 6);
</script>

<svg viewBox="0 0 100 100" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
  <rect width="100" height="100" class="sleeve" />
  <g transform="rotate({turn} 50 50)">
    <rect x="-40" y={50 - shift} width="180" height={shift} class="stripe" />
    <rect x="-40" y="50" width="180" height={shift / 2} class="stripe second" />
  </g>
</svg>
<svg class="disc" viewBox="9 9 82 82" aria-hidden="true">
  <circle cx="50" cy="50" r="34" class="vinyl" />
  {#each [30, 26, 22, 18] as r (r)}<circle cx="50" cy="50" {r} class="groove" />{/each}
  <path d="M50 50L30 24A33 33 0 0 1 42 18zM50 50l20 26a33 33 0 0 1-12 6z" class="shine" />
  <circle cx="50" cy="50" r="12" class="label" />
  <circle cx="50" cy="50" r="1.8" class="vinyl" />
</svg>

<style>
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  .sleeve { fill: var(--accent2); }
  .stripe { fill: var(--accent); }
  .second { opacity: 0.45; }
  .vinyl { fill: #12141b; }
  .groove { fill: none; stroke: #fff; stroke-width: 0.4; opacity: 0.12; }
  .shine { fill: #fff; opacity: 0.09; }
  .label { fill: var(--accent); }
</style>
