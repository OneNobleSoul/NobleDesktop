<script lang="ts">
  // A drinking glass or a drop that fills up with the colour --tone. The surface moves for a moment after each change.
  interface Props { shape: 'glass' | 'drop'; /** 0..1, more counts as full. */ share: number; goal: number }
  let { shape, share, goal }: Props = $props();
  const uid = $props.id();

  const OUTLINE = {
    glass: 'M9 5h64l-6.4 81.5a9 9 0 0 1-9 8.5H24.4a9 9 0 0 1-9-8.5z',
    drop: 'M41 4C34 16 9.5 41 9.5 63.5a31.5 31.5 0 0 0 63 0C72.5 41 48 16 41 4z',
  };
  /** Surface of the full and of the empty vessel. */
  const LEVEL = { glass: { full: 17, empty: 95 }, drop: { full: 21, empty: 96 } };
  const level = $derived(LEVEL[shape].empty - Math.min(1, Math.max(0, share)) * (LEVEL[shape].empty - LEVEL[shape].full));
  const marks = $derived(shape === 'glass' && goal <= 12 ? Array.from({ length: goal }, (_, i) => LEVEL.glass.empty - ((i + 1) / goal) * (LEVEL.glass.empty - LEVEL.glass.full)) : []);

  let waves = $state<SVGGElement>();
  let before: number | undefined;
  $effect(() => {
    const changed = before !== undefined && before !== share;
    before = share;
    if (!changed || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    waves?.childNodes.forEach((wave, i) => {
      if (wave instanceof SVGElement) wave.animate([{ transform: `translateX(${i % 2 ? 60 : -60}px) scaleY(2.6)` }, { transform: 'none' }], { duration: 1500, easing: 'cubic-bezier(0.1, 0.6, 0.2, 1)' });
    });
  });
</script>

<svg viewBox="0 0 82 100" aria-hidden="true">
  <clipPath id="{uid}-in"><path d={OUTLINE[shape]} transform="translate(41 50) scale(0.93 0.95) translate(-41 -50)" /></clipPath>
  <linearGradient id="{uid}-deep" x2="0" y2="1"><stop class="light" /><stop class="dark" offset="1" /></linearGradient>
  <path class="body" d={OUTLINE[shape]} />
  <g clip-path="url(#{uid}-in)">
    <g class="water" style:transform="translateY({level}px)">
      <g bind:this={waves}>
        <path class="back" d="M-80 0q10-3 20 0t20 0 20 0 20 0 20 0 20 0 20 0 20 0 20 0 20 0 20 0 20 0V100H-80z" />
        <path fill="url(#{uid}-deep)" d="M-90 1q10 2.6 20 0t20 0 20 0 20 0 20 0 20 0 20 0 20 0 20 0 20 0 20 0 20 0 20 0V100H-90z" />
      </g>
      <g class="bubbles"><circle cx="30" cy="22" r="1.6" /><circle cx="52" cy="14" r="1.1" /><circle cx="47" cy="36" r="2" /><circle cx="33" cy="52" r="1.2" /></g>
    </g>
    {#each marks as y, i (i)}<path class="mark" d="M66 {y}h{(i + 1) % 4 === 0 ? -11 : -7}" />{/each}
  </g>
  <path class="edge" d={OUTLINE[shape]} />
  <path class="shine" d={shape === 'glass' ? 'M20 20l4 52' : 'M22 58c1-9 6-18 11-25'} />
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; overflow: visible; }
  .body { fill: rgb(var(--text-rgb) / 0.06); }
  .edge { fill: none; stroke: rgb(var(--text-rgb) / 0.42); stroke-width: 2.2; stroke-linejoin: round; }
  .water { transition: transform 0.9s cubic-bezier(0.25, 0.1, 0.2, 1); }
  .back { fill: var(--tone); opacity: 0.4; }
  .light { stop-color: color-mix(in srgb, var(--tone) 82%, white); }
  .dark { stop-color: color-mix(in srgb, var(--tone) 88%, black); }
  .bubbles { fill: #fff; opacity: 0.35; }
  .mark { stroke: rgb(var(--text-rgb) / 0.35); stroke-width: 1.2; stroke-linecap: round; }
  .shine { fill: none; stroke: #fff; stroke-width: 3; stroke-linecap: round; opacity: 0.3; }
</style>
