<script module lang="ts">
  import type { CompanionBed } from '../types';

  const LIFT: Record<CompanionBed, number> = { none: 0, cushion: 17, basket: 20, box: 33 };

  /** How much higher the animal lies in this bed, in rig units (200 = height of the drawing). */
  export const bedLift = (kind: CompanionBed): number => LIFT[kind];
</script>

<script lang="ts">
  // A bed in the coordinates of the animal. Draw `back` under it and `front` over it, with the animal raised by `bedLift`.
  import type { Tones } from './rig/colors';
  import { tones } from './rig/colors';
  import { CLOTH, edge } from './wear/cloth';

  interface Props { kind: CompanionBed; size: number; layer: 'back' | 'front' }
  let { kind, size, layer }: Props = $props();
  const id = $props.id();

  const WICKER = tones('#c08a4e');
  const CARD = tones('#cf9f68');
  const shade: Record<CompanionBed, Tones> = { none: CLOTH, cushion: CLOTH, basket: WICKER, box: CARD };
  const t = $derived(shade[kind]);
  const main = $derived(`url(#${id}-main)`);
  const shadow = $derived(`url(#${id}-shadow)`);

  const PILLOW = 'M-91 -18C-94 -34 -80 -40 -62 -39.5Q0 -43 62 -39.5C80 -40 94 -34 91 -18C88 -4 60 0 0 0S-88 -4 -91 -18Z';
  const ROLL = 'M-93 -14C-94 -25 -84 -29.5 -73 -26C-52 -19.5 -26 -17 0 -17S52 -19.5 73 -26C84 -29.5 94 -25 93 -14C92 -3 82 1.5 66 3.5Q0 8 -66 3.5C-82 1.5 -92 -3 -93 -14Z';
  const TUFTS = 'M-58 -20.5Q-64 -13 -61 -6M-21 -16.5Q-24 -9 -22 -2M21 -16.5Q24 -9 22 -2M58 -20.5Q64 -13 61 -6';
  const WALL = 'M-90 -30A90 12 0 0 0 90 -30C90 -14 85 -4 74 -1Q0 5 -74 -1C-85 -4 -90 -14 -90 -30Z';
  const ROWS = [-25, -18, -11, -4].map((y) => `M-92 ${y}A92 12 0 0 0 92 ${y}`);
  const PAW = 'M0 -1C4 -1 7.5 3.4 6 6.4C4.6 8.8 2 7.4 0 7.4S-4.6 8.8 -6 6.4C-7.5 3.4 -4 -1 0 -1ZM-8 -1.4a2.1 2.8 -20 1 0 .1 0ZM-3.2 -5.6a2.1 2.8 -8 1 0 .1 0ZM3.1 -5.6a2.1 2.8 8 1 0 .1 0ZM7.9 -1.4a2.1 2.8 20 1 0 .1 0Z';
</script>

{#snippet rope(d: string)}
  <g fill="none" stroke-linecap="round">
    <path {d} stroke={WICKER.line} stroke-width="9.6" opacity=".7" />
    <path {d} stroke={WICKER.low} stroke-width="7" />
    <path {d} stroke={WICKER.top} stroke-width="5.6" stroke-linecap="butt" stroke-dasharray="6.5 2" />
    <path {d} stroke="#fff" stroke-width="1.6" stroke-dasharray="4 4.5" transform="translate(0 -1.6)" opacity=".35" />
  </g>
{/snippet}

{#if kind !== 'none'}
  <svg width={size} height={size} viewBox="-100 -188 200 200" overflow="visible" aria-hidden="true">
    <defs>
      <linearGradient id="{id}-main" gradientUnits="userSpaceOnUse" x1="0" y1="-38" x2="0" y2="4"><stop offset="0" stop-color={t.top} /><stop offset=".45" stop-color={t.base} /><stop offset="1" stop-color={t.low} /></linearGradient>
      <radialGradient id="{id}-shadow"><stop offset=".3" stop-color="#000" stop-opacity=".42" /><stop offset="1" stop-color="#000" stop-opacity="0" /></radialGradient>
    </defs>
    {#if layer === 'back'}
      <ellipse cy="2" rx="106" ry="9" fill={shadow} />
      {#if kind === 'cushion'}
        <path d={PILLOW} fill={main} {...edge(CLOTH)} />
        <path d="M-72 -35.5Q0 -39.5 72 -35.5" fill="none" stroke={CLOTH.top} stroke-width="3.4" stroke-linecap="round" opacity=".8" />
        <ellipse cy="-21" rx="80" ry="11" fill={CLOTH.far} opacity=".55" />
      {:else if kind === 'basket'}
        <ellipse cy="-30" rx="90" ry="12" fill={WICKER.line} />
        <path d="M-84 -27Q-70 -38 0 -38T84 -27Q60 -15 0 -15T-84 -27Z" fill={CLOTH.low} />
        <path d="M-70 -30Q0 -38 70 -30" fill="none" stroke={CLOTH.base} stroke-width="5" stroke-linecap="round" opacity=".8" />
        {@render rope('M-90 -30A90 12 0 0 1 90 -30')}
      {:else}
        <path d="M-76 -47L-84 -67H84L76 -47Z" fill={CARD.base} {...edge(CARD)} />
        <path d="M-76 -47H76L85 -33V-4H-85V-33Z" fill={CARD.far} {...edge(CARD)} />
        <path d="M-76 -47H76L79 -42H-79Z" fill={CARD.line} opacity=".35" />
        <path d="M-85 -34L-76 -48L-100 -54L-113 -39Z" fill={CARD.top} {...edge(CARD)} />
        <path d="M85 -34L76 -48L100 -54L113 -39Z" fill={CARD.top} {...edge(CARD)} />
      {/if}
    {:else if kind === 'cushion'}
      <path d={ROLL} fill={main} {...edge(CLOTH)} />
      <path d="M-84 -21C-70 -22 -52 -14 0 -12S70 -22 84 -21" fill="none" stroke={CLOTH.top} stroke-width="4.5" stroke-linecap="round" opacity=".7" />
      <path d={TUFTS} fill="none" stroke={CLOTH.far} stroke-width="1.8" stroke-linecap="round" opacity=".6" />
    {:else if kind === 'basket'}
      <clipPath id="{id}-wall"><path d={WALL} /></clipPath>
      <path d={WALL} fill={WICKER.low} {...edge(WICKER)} />
      <g clip-path="url(#{id}-wall)" fill="none">
        {#each ROWS as d, row (d)}
          <path {d} stroke={WICKER.far} stroke-width="7" />
          <path {d} stroke={WICKER.base} stroke-width="5.6" stroke-dasharray="10 2" stroke-dashoffset={row * 6} />
          <path {d} stroke={WICKER.top} stroke-width="2" stroke-dasharray="8 4" stroke-dashoffset={row * 6 - 1} transform="translate(0 -1.3)" opacity=".8" />
        {/each}
        <path d="M-92 -8Q0 14 92 -8V12H-92Z" fill={WICKER.line} opacity=".2" />
      </g>
      {@render rope('M-90 -30A90 12 0 0 0 90 -30')}
    {:else}
      <path d="M-85 -34H85V0Q85 2 83 2H-83Q-85 2 -85 0Z" fill={main} {...edge(CARD)} />
      <path d="M-85 -34H85L81 -19H-81Z" fill={CARD.line} opacity=".3" transform="translate(0 2.4)" />
      <path d="M-85 -34H85L81 -19H-81Z" fill={CARD.top} {...edge(CARD)} />
      <path d="M-84 -32.6H84" stroke="#fff" stroke-width="1.5" opacity=".4" />
      <path d={PAW} transform="translate(-58 -8) scale(.95)" fill={CARD.line} opacity=".5" />
      <path d="M52 -2V-11M49 -8L52 -12L55 -8M64 -2V-11M61 -8L64 -12L67 -8" fill="none" stroke={CARD.line} stroke-width="2" stroke-linecap="round" stroke-linejoin="round" opacity=".5" />
    {/if}
  </svg>
{/if}

<style>
  svg { display: block; transform-origin: 50% 94%; }
  @media (prefers-reduced-motion: no-preference) {
    svg { animation: pop 0.32s var(--ease, ease-out); }
  }
  @keyframes pop {
    from { transform: scale(0.6); opacity: 0; }
    65% { transform: scale(1.05); opacity: 1; }
  }
</style>
