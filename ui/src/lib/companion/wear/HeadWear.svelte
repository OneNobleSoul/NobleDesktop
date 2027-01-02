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
  const BERET = 'M-24 4C-27 -6 -18 -16 0 -17C16 -18 29 -11 27 -1C26 5 16 6 0 7C-10 7.5 -20 8 -24 4Z';
  const CAP = 'M-19 6C-20 -8 -12 -15 0 -15S20 -8 19 6Q0 12 -19 6Z';
  const BLADE = 'M0 0C-6 -5 -15 -5 -17 -1.5C-15 2 -6 2 0 0Z';
  const TRICORN = 'M-30 2C-27 -10 -14 -12 -9 -20Q0 -26 9 -20C14 -12 27 -10 30 2C18 -3 9 5 0 5S-18 -3 -30 2Z';
  const TONES: Partial<Record<HeadWear, Tones>> = { santa: RED, witch: NIGHT, crown: GOLD, topHat: INK, pirate: INK, graduate: INK };

  const tones = $derived(TONES[kind] ?? CLOTH);
  const main = $derived(`url(#${id}-hat)`);
  /** Details on the front move with the face. */
  const slide = $derived(Math.round(f.turn * 50) / 10);
  const tip = (x: number, y: number) => swung(x, y, -9, -18, f.flop);
  /** The propeller turns with the head, seen from the side. Never so narrow that it is gone. */
  const spin = $derived.by(() => {
    const width = Math.round(Math.cos((f.flop * 4 * Math.PI) / 180) * 100) / 100;
    return Math.abs(width) < 0.2 ? 0.2 : width;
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
      <path d="M3 -17Q4 -22 7 -23" fill="none" stroke={glow ?? CLOTH.line} stroke-width="5.4" stroke-opacity={glow ? 1 : 0.7} stroke-linecap="round" />
      <path d="M3 -16Q4 -22 7 -23" fill="none" stroke={CLOTH.base} stroke-width="3" stroke-linecap="round" />
      <path d={BERET} fill={main} {...edge(CLOTH, glow)} />
      <path d="M-15 -8Q-7 -14 3 -14" fill="none" stroke="#fff" stroke-width="2.6" stroke-linecap="round" opacity=".22" />
      <path d="M-22 4Q0 11 24 2" fill="none" stroke={CLOTH.low} stroke-width="4" stroke-linecap="round" />
    {:else if kind === 'propeller'}
      <path d={CAP} fill={main} {...edge(CLOTH, glow)} />
      <clipPath id="{id}-cap"><path d={CAP} /></clipPath>
      <g clip-path="url(#{id}-cap)" fill={RED.base}>
        <path d="M0 -15.5C-4 -9 -5.5 0 -5 12H5C5.5 0 4 -9 0 -15.5Z" />
        <path d="M0 -15.5C-11 -12 -16 -3 -16 9H-22V-16ZM0 -15.5C11 -12 16 -3 16 9H22V-16Z" />
      </g>
      <path d="M-19 5Q0 13 19 5Q16 14 0 15Q-16 14 -19 5Z" fill={CLOTH.low} {...edge(CLOTH, glow)} />
      <path d="M0 -14V-19" stroke={glow ?? GOLD.line} stroke-width="3" stroke-linecap="round" />
      <g transform="translate(0 -19) scale({spin} 1)">
        <path d={BLADE} fill={GOLD.base} {...edge(GOLD, glow)} /><path d={BLADE} fill={RED.base} {...edge(RED, glow)} transform="scale(-1 1)" />
      </g>
      <circle cy="-19.4" r="2.1" fill={GOLD.top} stroke={GOLD.line} stroke-width=".8" />
    {:else if kind === 'pirate'}
      <path d={TRICORN} fill={main} {...edge(INK, glow)} />
      <path d="M-29 1C-18 -3 -9 4 0 4S18 -3 29 1" fill="none" stroke={GOLD.base} stroke-width="2.2" stroke-linecap="round" />
      <path d="M-11 -14Q0 -21 8 -18" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round" opacity=".16" />
      <g fill={TRIM.base} transform="translate({slide} -8)">
        <ellipse cy="1.6" rx="4" ry="3.3" />
        {#each [[-5, -1.6], [-1.9, -4.6], [1.9, -4.6], [5, -1.6]] as [x, y] (x)}<circle cx={x} cy={y} r="1.6" />{/each}
      </g>
    {:else if kind === 'graduate'}
      <path d="M-15 3C-15 -4 -14 -8 -13 -10H13C14 -8 15 -4 15 3Q0 9 -15 3Z" fill={INK.low} {...edge(INK, glow)} />
      <path d="M0 -21L30 -12L0 -3L-30 -12Z" fill={main} {...edge(INK, glow)} />
      <path d="M-26 -12L0 -19.6L10 -16.6" fill="none" stroke="#fff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" opacity=".22" />
      <path d="M0 -12L20 -9L{swung(21, 3, 20, -9, f.flop)}" fill="none" stroke={GOLD.low} stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
      <path d="M{swung(21, 2, 20, -9, f.flop)}L{swung(18.4, 9.5, 20, -9, f.flop)}L{swung(23.8, 9.5, 20, -9, f.flop)}Z" fill={GOLD.base} {...edge(GOLD, glow)} stroke-width="1.6" />
      <circle cy="-12" r="1.8" fill={GOLD.top} />
    {/if}
  {/if}
</g>
