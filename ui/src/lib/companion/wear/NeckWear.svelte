<script lang="ts">
  // Neck pieces, see anchors.ts for their space. The head is drawn over them.
  import type { NeckWear } from '../../types';
  import type { Frame } from '../rig/frame';
  import { CLOTH, edge, GOLD, RED, TRIM } from './cloth';
  import { swung } from './shapes';

  interface Props { kind: NeckWear; f: Frame; id: string; glow?: string }
  let { kind, f, id, glow }: Props = $props();

  const LOOP = 'M0 0C-5 -7 -13 -10 -16.5 -7.5C-19.5 -5 -19.5 5 -16.5 7.5C-13 10 -5 7 0 0Z';
  const TAILS = 'M-1 1L-9 14L-4.5 13.6L-2.4 17.4L2 3ZM1 1L9 13L5 13.4L3.6 17L-1 3Z';
  /** Dots of the bandana as shares of its left and right corner, the rest is the tip. */
  const DOTS = [[0.56, 0.16], [0.35, 0.36], [0.14, 0.56], [0.33, 0.12], [0.12, 0.33], [0.13, 0.11]] as const;
  /** Around the neck, and what shows of it on a curled up animal. */
  const WIDTH: Partial<Record<NeckWear, readonly [number, number]>> = { scarf: [11, 11.5], bow: [4.4, 4.4], bandana: [0, 9] };
  const width = $derived(WIDTH[kind] ?? [5.6, 5.6]);
  /** It ends almost flat where the neck turns away. */
  const band = $derived.by(() => {
    const half = width[0] / 2;
    return `M-20 ${-3.3 - half}Q0 ${9 - half} 20 ${-3.3 - half}Q22.4 -3.5 20 ${-3.3 + half}Q0 ${9 + half} -20 ${-3.3 + half}Q-22.4 -3.5 -20 ${-3.3 - half}Z`;
  });
  const NAPE = 'M-30 17C-45 12 -50 -7 -38.5 -19.5';

  const sag = $derived(Math.round((3 - (f.throat * f.throat) / 62) * 10) / 10);
  const main = $derived(`url(#${id}-cloth)`);
  const long = $derived(Math.max(6, Math.min(24, f.room - 7)));
  /** Of the bandana. It stays in front, also when bell and bow slide away from a paw. */
  const tip = $derived(swung(Math.max(2, f.throat), sag + 23, Math.max(2, f.throat), sag, f.swing * 0.2));
  const dots = $derived.by(() => {
    const [x, y] = tip.split(' ').map(Number) as [number, number];
    return DOTS.map(([l, r]) => [20 * (r - l) + x * (1 - l - r), y * (1 - l - r) + 3].map((n) => Math.round(n * 10) / 10));
  });
</script>

{#snippet roll(d: string, thick: number)}
  <g fill="none" stroke-linecap="round">
    <path {d} stroke={glow ?? CLOTH.line} stroke-width={thick + 2.6} stroke-opacity={glow ? 1 : 0.7} />
    <path {d} stroke={CLOTH.base} stroke-width={thick} />
    <path {d} stroke={CLOTH.top} stroke-width={thick * 0.3} transform="translate({-thick * 0.1} {-thick * 0.2})" opacity=".65" />
  </g>
{/snippet}

{#snippet strap()}
  <path d={band} fill={CLOTH.base} {...edge(CLOTH, glow)} />
  <path d="M-20 -4.6Q0 7.8 20 -4.6" fill="none" stroke={CLOTH.top} stroke-width="1.6" stroke-linecap="round" opacity=".65" />
{/snippet}

{#snippet end(x: number, y: number, lean: number)}
  <g transform="translate({f.throat + x} {sag + 1}) rotate({f.swing * 0.8 + lean})">
    <path d="M-5 0L-6 {y}H6L5 0Z" fill={main} {...edge(CLOTH, glow)} />
    <path d="M-5.8 {y - 7}H5.8M-5.9 {y - 3.4}H5.9" stroke={TRIM.base} stroke-width="1.8" opacity=".9" />
    <path d="M-5 {y}v3.4M-2.5 {y}v3.8M0 {y}v3.8M2.5 {y}v3.8M5 {y}v3.4" stroke={CLOTH.low} stroke-width="1.5" stroke-linecap="round" />
  </g>
{/snippet}

{#if f.neckShow < 1}
  <!-- Curled up, only the part behind the cheek can be seen. -->
  <g transform={f.headT} opacity={1 - f.neckShow}>{@render roll(NAPE, width[1])}</g>
{/if}
{#if f.neckShow > 0}
  <g transform={f.neckT} opacity={f.neckShow}>
    <linearGradient id="{id}-cloth" gradientUnits="userSpaceOnUse" x1="0" y1="-6" x2="0" y2="26"><stop offset="0" stop-color={CLOTH.top} /><stop offset=".4" stop-color={CLOTH.base} /><stop offset="1" stop-color={CLOTH.low} /></linearGradient>
    {#if kind === 'collar'}
      {@render strap()}
      <g transform="translate({f.throat} {sag + 2.5}) rotate({f.swing})">
        <circle cy="5.6" r="5.4" fill={GOLD.base} {...edge(GOLD, glow)} />
        <path d="M-5 7.2A5.4 5.4 0 0 0 5 7.2Q0 9 -5 7.2Z" fill={GOLD.low} />
        <path d="M-4.6 5.4Q0 7.2 4.6 5.4M0 7.6V9.8" fill="none" stroke={GOLD.line} stroke-width="1.1" stroke-linecap="round" />
        <circle cx="-1.8" cy="3.2" r="1.5" fill="#fff" opacity=".8" />
        <circle r="1.9" fill="none" stroke={GOLD.low} stroke-width="1.4" />
      </g>
    {:else if kind === 'bow'}
      {@render strap()}
      <g transform="translate({f.throat} {sag + 2}) rotate({f.swing * 0.6})">
        {#if f.room > 16}<path d={TAILS} fill={CLOTH.low} {...edge(CLOTH, glow)} />{/if}
        <path d={LOOP} fill={main} {...edge(CLOTH, glow)} /><path d={LOOP} fill={main} {...edge(CLOTH, glow)} transform="scale(-1 1)" />
        <path d="M-4 -1Q-9 -4.5 -13 -4M-4 1Q-9 3.5 -12 3.5M4 -1Q9 -4.5 13 -4M4 1Q9 3.5 12 3.5" fill="none" stroke={CLOTH.far} stroke-width="1.3" stroke-linecap="round" opacity=".6" />
        <rect x="-3.8" y="-4.4" width="7.6" height="8.8" rx="3" fill={CLOTH.base} {...edge(CLOTH, glow)} />
        <path d="M-1.6 -2.6H1.6" stroke={CLOTH.top} stroke-width="1.5" stroke-linecap="round" />
      </g>
    {:else if kind === 'medal'}
      {@render strap()}
      <!-- Shorter where there is no room below. -->
      <g transform="translate({f.throat} {sag + 1}) rotate({f.swing}) scale({Math.min(1, Math.max(0.6, f.room / 27))})">
        <path d="M-10.5 -2.6L-2.6 11H2.6L10.5 -2.6L4.6 -3.6L0 4.4L-4.6 -3.6Z" fill={RED.base} {...edge(RED, glow)} />
        <path d="M-7.6 -3L-0.6 9M7.6 -3L0.6 9" fill="none" stroke={TRIM.base} stroke-width="1.7" opacity=".95" />
        <circle cy="16" r="8.4" fill={GOLD.base} {...edge(GOLD, glow)} />
        <path d="M-8.3 17A8.4 8.4 0 0 0 8.3 17Q5 21.6 0 21.6T-8.3 17Z" fill={GOLD.low} />
        <circle cy="16" r="6.4" fill={GOLD.base} stroke={GOLD.low} stroke-width="1.1" />
        <path d="M0 10.6L1.7 14 5.5 14.5 2.7 17.1 3.4 20.9 0 19 -3.4 20.9 -2.7 17.1 -5.5 14.5 -1.7 14Z" fill={GOLD.top} stroke={GOLD.far} stroke-width=".7" stroke-linejoin="round" />
        <path d="M-6.8 13.4Q-5.4 10.4 -2.6 9.4" fill="none" stroke="#fff" stroke-width="1.5" stroke-linecap="round" opacity=".85" />
      </g>
    {:else if kind === 'bandana'}
      <path d="M-20.5 -5Q0 7 20.5 -5C21 -1 19 3 16 6L{tip}L-16 6C-19 3 -21 0 -20.5 -5Z" fill={main} {...edge(CLOTH, glow)} />
      <path d="M-20 -3Q0 9.5 20 -3" fill="none" stroke={CLOTH.low} stroke-width="1.4" opacity=".8" />
      <g fill={TRIM.base} opacity=".9">{#each dots as [cx, cy], i (i)}<circle {cx} {cy} r="1.5" />{/each}</g>
    {:else if kind === 'scarf'}
      {@render end(-5, long, 6)}
      {@render end(4, long * 0.84, -5)}
      {@render roll('M-17.8 -3.5Q0 9 17.8 -3.5', width[0])}
      <path d="M-15 -4Q-6 4 4 4M-12 3Q-2 8 9 5M8 -1Q14 -2 18 -6" fill="none" stroke={CLOTH.far} stroke-width="1.3" stroke-linecap="round" opacity=".55" />
    {/if}
  </g>
{/if}
