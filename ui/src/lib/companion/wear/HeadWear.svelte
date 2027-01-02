<script lang="ts">
  // Hats, in a space with the crown of the head at 0,0. The back of a wide brim lies behind the ears.
  import type { HeadWear } from '../../types';
  import type { Tones } from '../rig/colors';
  import type { FaceFrame } from '../rig/face';
  import { CLOTH, edge, GOLD, INK, LEAF, NIGHT, RED, TRIM } from './cloth';
  import Headset from './Headset.svelte';
  import { puff, swung } from './shapes';

  interface Props { kind: HeadWear; f: FaceFrame; id: string; layer: 'back' | 'front'; glow?: string }
  let { kind, f, id, layer, glow }: Props = $props();

  const CONE = 'M-14.5 2.5Q0 9.5 14.5 2.5L2.6 -31Q0 -35 -2.6 -31Z';
  const WITCH = 'M-15.5 2C-11 -8 -8 -18 -6.5 -25C-6 -30 -11 -33 -17 -32C-11 -39.5 2 -40 5.5 -30C8 -20 11 -8 15.5 2Q0 10 -15.5 2Z';
  const TALL = 'M-13.5 2C-12.8 -8 -13.6 -17 -14.8 -25Q0 -29.5 14.8 -25C13.6 -17 12.8 -8 13.5 2Q0 9 -13.5 2Z';
  const DOME = 'M-23 8C-25 -9 -14 -18 0 -18S25 -9 23 8Q0 15 -23 8Z';
  const SPIKES = 'M-15.5 5Q0 11 15.5 5L18 -9 12 -1.5 9.5 -12.5 4.8 -0.5 0 -14.5 -4.8 -0.5 -9.5 -12.5 -12 -1.5 -18 -9Z';
  const PETAL = 'M0 -1.5C-5 -4 -5.6 -10 -2.4 -11.6Q0 -12.4 2.4 -11.6C5.6 -10 5 -4 0 -1.5Z';
  const LEAVES = 'M-1 3C-9 2 -14 6 -15.5 11C-9 12.5 -3 10 -1 3ZM3 -2C8 -8 14 -8.5 18 -6.5C15 -0.5 9 2 3 -2Z';
  const BERET = 'M-23 3.5C-30 -1 -29 -11 -17 -16.5C-5 -22 15 -21.5 27 -14C37 -7.5 39 3.5 30 6.5C23 8.5 17 4 8 5C-2 6.2 -14 8.5 -23 3.5Z';
  const CAP = 'M-21 6C-22.5 -9 -13 -17 0 -17S22.5 -9 21 6Q0 13 -21 6Z';
  const PANEL = 'M0 -17C-4.5 -11 -7 -2 -7 14H-17C-17.5 0 -12 -12 0 -17Z';
  const BLADE = 'M0 0C-6 -5.4 -16 -5.6 -18.5 -1.6C-16.5 2.4 -6 2.4 0 0Z';
  const FLAP = 'M-37 0C-34 -8 -23 -8 -16.5 -17.5C-11 -25 11 -25 16.5 -17.5C23 -8 34 -8 37 0C38 4.5 34 5.5 29 4C20 1.5 12 7.5 0 7.5S-20 1.5 -29 4C-34 5.5 -38 4.5 -37 0Z';
  const BOARD = 'M0 -25L33 -14L0 -3L-33 -14Z';
  const TONES: Partial<Record<HeadWear, Tones>> = { santa: RED, witch: NIGHT, crown: GOLD, topHat: INK, pirate: INK, graduate: INK };

  const tones = $derived(TONES[kind] ?? CLOTH);
  const main = $derived(`url(#${id}-hat)`);
  /** Details on the front move with the face. */
  const slide = $derived(Math.round(f.turn * 50) / 10);
  const tip = (x: number, y: number) => swung(x, y, -9, -18, f.flop);
  /** The propeller turns with every move of the head, seen from the side. Never so narrow that it is gone. */
  const spin = $derived.by(() => {
    const width = Math.round(Math.cos((f.flop * 24 * Math.PI) / 180) * 100) / 100;
    return Math.abs(width) < 0.2 ? (width < 0 ? -0.2 : 0.2) : width;
  });
  const sack = $derived(`M-20 6C-20 -2 -18 -8 -14.5 -11.5C-17 -15 ${tip(-20, -15)} ${tip(-23, -9.5)}L${tip(-31, -13)}C${tip(-24, -31)} -5 -35 8 -26.5C17 -20 20 -7 20 6Q0 13 -20 6Z`);
</script>

{#snippet ball(x: number, y: number, r: number, t: Tones)}
  <path d={puff(x, y, r)} fill={t.low} {...edge(t, glow)} />
  <path d={puff(x - r * 0.1, y - r * 0.14, r * 0.8)} fill={t.base} />
  <path d={puff(x - r * 0.18, y - r * 0.3, r * 0.42, 7)} fill={t.top} opacity=".8" />
{/snippet}

{#snippet furBand(d: string, width: number)}
  <g fill="none" stroke-linecap="round">
    <path {d} stroke={glow ?? TRIM.line} stroke-width={width + 2.6} stroke-opacity={glow ? 1 : 0.6} />
    <path {d} stroke={TRIM.low} stroke-width={width} />
    <path {d} stroke={TRIM.base} stroke-width={width * 0.82} transform="translate(0 -0.8)" />
  </g>
{/snippet}

<!-- A line with a contour. -->
{#snippet line(d: string, color: string, rim: string, width: number)}
  <path {d} fill="none" stroke={glow ?? rim} stroke-width={width + 2.6} stroke-opacity={glow ? 1 : 0.7} stroke-linecap="round" stroke-linejoin="round" />
  <path {d} fill="none" stroke={color} stroke-width={width} stroke-linecap="round" stroke-linejoin="round" />
{/snippet}

<g transform={f.hatT}>
  {#if kind === 'headset'}
    <Headset {f} {layer} {glow} />
  {:else if layer === 'back'}
    {#if kind === 'witch'}<path d="M-37 3.5C-36 -4 -18 -6 0 -6S36 -4 37 3.5Z" fill={NIGHT.far} {...edge(NIGHT, glow)} />{/if}
  {:else}
    <linearGradient id="{id}-hat" gradientUnits="userSpaceOnUse" x1="0" y1="-34" x2="0" y2="10"><stop offset="0" stop-color={tones.top} /><stop offset=".55" stop-color={tones.base} /><stop offset="1" stop-color={tones.low} /></linearGradient>
    {#if kind === 'party'}
      <g transform="rotate(-6)">
        <path d={CONE} fill={main} {...edge(CLOTH, glow)} />
        <clipPath id="{id}-cone"><path d={CONE} /></clipPath>
        <g clip-path="url(#{id}-cone)">
          <path d="M-17 2Q4 3 16 -9M-13 -11Q2 -10 11 -20M-8 -23Q0 -22 6 -29" fill="none" stroke={TRIM.base} stroke-width="3.6" opacity=".92" />
          <path d="M16 6L2 -36L6 -36L24 6Z" fill={CLOTH.line} opacity=".22" />
        </g>
        {@render ball(0, -33, 5.6, GOLD)}
      </g>
    {:else if kind === 'santa'}
      <path d={sack} fill={main} {...edge(RED, glow)} />
      <path d="M-14.5 -11.5Q-10 -17.5 -1 -18.5" fill="none" stroke={RED.line} stroke-width="1.5" stroke-linecap="round" opacity=".45" />
      <path d="M7 -21Q13.5 -14 14.6 -3" fill="none" stroke="#fff" stroke-width="2.6" stroke-linecap="round" opacity=".16" />
      <g transform="rotate({f.flop} -9 -18)">{@render ball(-27, -11, 6.2, TRIM)}</g>
      {@render furBand('M-20.5 5Q0 13 20.5 5', 9)}
    {:else if kind === 'witch'}
      <path d="M-37 3.5C-34 12 -16 15 0 15S34 12 37 3.5C32 6 22 7 14 5Q0 8 -14 5C-22 7 -32 6 -37 3.5Z" fill={main} {...edge(NIGHT, glow)} />
      <path d={WITCH} fill={main} {...edge(NIGHT, glow)} />
      <path d="M-14 -4.2C-15 -2 -15.2 -0.6 -16 1.6Q0 10.6 16 1.6C15 -0.6 14.4 -2 13.4 -4.2Q0 3.4 -14 -4.2Z" fill={CLOTH.base} />
      <path d="M-4.5 -24Q-6 -12 -9 -5" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round" opacity=".16" />
      <rect x={slide * 1.3 - 4} y="-2.4" width="8" height="7.6" rx="1.6" fill="none" stroke={GOLD.base} stroke-width="2" />
    {:else if kind === 'crown'}
      <path d="M-15 2L-13.5 -6.5 -6.5 -2 -4.5 -9 0 -3 4.5 -9 6.5 -2 13.5 -6.5 15 2Z" fill={GOLD.far} {...edge(GOLD, glow)} />
      <path d={SPIKES} fill={main} {...edge(GOLD, glow)} />
      <path d="M-15.9 1.6Q0 7.6 15.9 1.6" fill="none" stroke={GOLD.top} stroke-width="1.3" opacity=".8" />
      {#each [[-18, -9], [-9.5, -12.5], [0, -14.5], [9.5, -12.5], [18, -9]] as [x, y] (x)}<circle cx={x} cy={y} r="2.2" fill={GOLD.top} {...edge(GOLD, glow)} stroke-width="2" />{/each}
      <path d="M{slide} 1L{slide + 3.4} 5 {slide} 9 {slide - 3.4} 5Z" fill={CLOTH.base} stroke={CLOTH.line} stroke-width=".8" stroke-opacity=".6" />
      <circle cx={slide - 9} cy="4.2" r="1.7" fill={CLOTH.top} /><circle cx={slide + 9} cy="4.2" r="1.7" fill={CLOTH.top} />
    {:else if kind === 'topHat'}
      <g transform="rotate(7)">
        <path d="M-24 0C-24 5 -16 10.5 0 10.5S24 5 24 0C21 3.5 15 5 12 4Q0 7 -12 4C-15 5 -21 3.5 -24 0Z" fill={main} {...edge(INK, glow)} />
        <path d={TALL} fill={main} {...edge(INK, glow)} />
        <path d="M-13.2 -5.5Q0 0.5 13.2 -5.5L13.5 2Q0 9 -13.5 2Z" fill={CLOTH.base} />
        <path d="M-10.8 -23Q-9.6 -14 -10 -7" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" opacity=".2" />
      </g>
    {:else if kind === 'beanie'}
      {@render ball(0, -19, 6.6, TRIM)}
      <path d={DOME} fill={main} {...edge(CLOTH, glow)} />
      <path d="M-15 4Q-16 -8 -6 -16M-5 6Q-6 -7 -2 -16.6M5 6Q6 -7 2 -16.6M15 4Q16 -8 6 -16" fill="none" stroke={CLOTH.low} stroke-width="2" stroke-linecap="round" opacity=".7" />
      <g fill="none" stroke-linecap="round">
        <path d="M-22 6.5Q0 14 22 6.5" stroke={glow ?? CLOTH.line} stroke-width="11.6" stroke-opacity={glow ? 1 : 0.6} />
        <path d="M-22 6.5Q0 14 22 6.5" stroke={CLOTH.base} stroke-width="9" />
        <path d="M-22 4.5Q0 12 22 4.5" stroke={CLOTH.top} stroke-width="3" opacity=".6" />
      </g>
    {:else if kind === 'flower'}
      <g transform="translate(-17 5) rotate({Math.round(f.flop * 0.3)})">
        <path d={LEAVES} fill={LEAF.base} {...edge(LEAF, glow)} />
        <g fill={CLOTH.base} {...edge(CLOTH, glow)}>{#each [0, 1, 2, 3, 4] as i (i)}<path d={PETAL} transform="rotate({i * 72})" />{/each}</g>
        <g fill="none" stroke={CLOTH.top} stroke-width="1.6" stroke-linecap="round" opacity=".7">{#each [0, 1, 2, 3, 4] as i (i)}<path d="M0 -5.5V-9" transform="rotate({i * 72})" />{/each}</g>
        <circle r="3.6" fill={GOLD.base} /><circle cx="-0.7" cy="-0.9" r="1.9" fill={GOLD.top} />
      </g>
    {:else if kind === 'beret'}
      <g transform="rotate(4)">
        {@render line('M-21 4.5Q-2 12.5 20 5', INK.base, INK.line, 4.6)}
        {@render line('M4 -19Q3.5 -24 7.5 -25.5', CLOTH.base, CLOTH.line, 3)}
        <path d={BERET} fill={main} {...edge(CLOTH, glow)} />
        <path d="M-26.5 -1C-16 4 -3 2.4 8 0.4C18 -1.4 26 2 34.5 -2.4C35 2.4 33.6 5.3 30 6.5C23 8.5 17 4 8 5C-2 6.2 -14 8.5 -23 3.5C-24.8 2.3 -25.9 0.8 -26.5 -1Z" fill={CLOTH.far} opacity=".55" />
        <path d="M-20 -9Q-12 -16 -1 -16.6" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" opacity=".28" />
        <path d="M14 -16.6Q24 -13.5 28.5 -7" fill="none" stroke={CLOTH.low} stroke-width="1.8" stroke-linecap="round" opacity=".7" />
      </g>
    {:else if kind === 'propeller'}
      <path d={CAP} fill={main} {...edge(CLOTH, glow)} />
      <clipPath id="{id}-cap"><path d={CAP} /></clipPath>
      <g clip-path="url(#{id}-cap)">
        <path d="M0 -17C-4.5 -11 -7 -2 -7 14H7C7 -2 4.5 -11 0 -17Z" fill={RED.base} />
        <path d={PANEL} fill={GOLD.base} /><path d={PANEL} fill={GOLD.base} transform="scale(-1 1)" />
        <path d="M0 -17C-4.5 -11 -7 -2 -7 14M0 -17C4.5 -11 7 -2 7 14M0 -17C-12 -12 -17.5 0 -17 14M0 -17C12 -12 17.5 0 17 14" fill="none" stroke={CLOTH.line} stroke-width="1" opacity=".45" />
        <path d="M-24 -1Q0 7 24 -1V16H-24Z" fill={CLOTH.line} opacity=".16" />
        <path d="M-15.5 -4Q-13 -11 -7 -13.6" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" opacity=".35" />
      </g>
      <path d="M-22 4Q0 11 22 4C25.5 7.5 21 12.6 12.5 14.6Q0 17 -12.5 14.6C-21 12.6 -25.5 7.5 -22 4Z" fill={CLOTH.base} {...edge(CLOTH, glow)} />
      <path d="M-20 7Q0 13.6 20 7" fill="none" stroke={CLOTH.top} stroke-width="1.8" stroke-linecap="round" opacity=".7" />
      {@render line('M0 -17V-22', GOLD.low, GOLD.line, 2.4)}
      <g transform="translate(0 -22.5) scale({spin} 1)">
        <path d={BLADE} fill={GOLD.base} {...edge(GOLD, glow)} /><path d={BLADE} fill={RED.base} {...edge(RED, glow)} transform="scale(-1 1)" />
        <path d="M-15.5 -2.4Q-9 -4 -4 -2M15.5 -2.4Q9 -4 4 -2" fill="none" stroke="#fff" stroke-width="1.3" stroke-linecap="round" opacity=".5" />
      </g>
      <circle cy="-22.9" r="2.5" fill={GOLD.top} stroke={GOLD.line} stroke-width=".9" />
    {:else if kind === 'pirate'}
      <path d="M-29 4L{swung(-40, 9, -29, 4, f.flop)}L{swung(-35, 11, -29, 4, f.flop)}L{swung(-36.5, 17.5, -29, 4, f.flop)}L-27 8Z" fill={CLOTH.low} {...edge(CLOTH, glow)} />
      <path d="M-29 0Q0 6 29 0L28.5 6.5Q0 19 -28.5 6.5Z" fill={CLOTH.base} {...edge(CLOTH, glow)} />
      <g fill={TRIM.base} opacity=".9">{#each [[-20, 7], [-10, 9.8], [0, 10.9], [10, 9.8], [20, 7]] as [cx, cy] (cx)}<circle {cx} {cy} r="1.3" />{/each}</g>
      <path d={FLAP} fill={main} {...edge(INK, glow)} />
      <path d="M-33.5 0.8C-31 -5 -21 -5 -13.8 -15.6C-9 -21.6 9 -21.6 13.8 -15.6C21 -5 31 -5 33.5 0.8" fill="none" stroke={GOLD.base} stroke-width="2.6" stroke-linecap="round" />
      <path d="M-30.5 -1.9C-27 -4.4 -20 -6 -13.4 -14.8C-9.4 -19.8 -3 -20.6 1 -20.6" fill="none" stroke={GOLD.top} stroke-width="1" stroke-linecap="round" opacity=".9" />
      <g fill={TRIM.base} transform="translate({slide} -4.5)">
        <path d="M-5 2.4C-5 -0.8 -2.4 -3 0 -3S5 -0.8 5 2.4C5 5.4 2.2 4.6 0 4.6S-5 5.4 -5 2.4Z" />
        {#each [[-6.6, -2.6], [-2.5, -6.2], [2.5, -6.2], [6.6, -2.6]] as [cx, cy] (cx)}<ellipse {cx} {cy} rx="1.8" ry="2.2" />{/each}
      </g>
    {:else if kind === 'graduate'}
      <path d="M-18.5 2.5C-18.5 -5 -17.5 -9 -16.5 -12H16.5C17.5 -9 18.5 -5 18.5 2.5Q0 10.5 -18.5 2.5Z" fill={INK.base} {...edge(INK, glow)} />
      <path d="M-18.3 -1.6Q0 6.2 18.3 -1.6L18.5 2.5Q0 10.5 -18.5 2.5Z" fill={CLOTH.base} />
      <path d="M-17 -12H17L17.6 -7L0 -0.6L-17.6 -7Z" fill={INK.line} opacity=".5" />
      <path d="M-33 -14L0 -25L33 -14V-11.2L0 -0.2L-33 -11.2Z" fill={INK.far} {...edge(INK, glow)} />
      <path d={BOARD} fill={main} />
      <path d="M-29.5 -14L0 -23.8L10 -20.4" fill="none" stroke="#fff" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" opacity=".3" />
      {@render line(`M0 -14Q13 -14.5 24.5 -10.6L${swung(24.8, 2, 24.5, -10.6, f.flop)}`, GOLD.base, GOLD.line, 1.9)}
      <g transform="translate({swung(24.8, 2, 24.5, -10.6, f.flop)}) rotate({f.flop})">
        <path d="M-2.2 0.6Q0 -0.6 2.2 0.6L4.4 11Q0 13 -4.4 11Z" fill={GOLD.base} {...edge(GOLD, glow)} />
        <path d="M-1 4L-1.9 11.4M1 4L1.9 11.4" stroke={GOLD.low} stroke-width="1.1" stroke-linecap="round" />
        <path d="M-2.4 2.2H2.4" stroke={CLOTH.base} stroke-width="2" stroke-linecap="round" />
      </g>
      <ellipse cy="-14.2" rx="2.6" ry="1.9" fill={GOLD.top} stroke={GOLD.line} stroke-width=".8" />
    {/if}
  {/if}
</g>
