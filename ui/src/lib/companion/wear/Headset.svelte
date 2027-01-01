<script lang="ts">
  // For gaming. Half the head is 40 wide here. The cup on the side turned away lies behind the head.
  import { num } from '../rig/path';
  import type { FaceFrame } from '../rig/face';
  import { CLOTH, edge, INK } from './cloth';

  interface Props { f: FaceFrame; layer: 'back' | 'front'; glow?: string }
  let { f, layer, glow }: Props = $props();

  const BAND = 'M-37 24C-40 1 -25 -6 0 -6S40 1 37 24';
  const cups = $derived([-1, 1].map((side) => {
    /** 1 is turned to us completely. */
    const near = -side * f.turn;
    return { side, back: near < -0.12, x: num(side * (40 - Math.max(0, near) * 11 - Math.max(0, -near) * 3)), w: num(8 + near * 3.5) };
  }));
  /** The microphone is on the left, in front of the cheek. */
  const mic = $derived(num(cups[0]!.x + 21 + f.turn * 9));
  const arm = $derived(`M${cups[0]!.x} 43Q${num(cups[0]!.x + 4)} 55 ${num(mic - 3)} 55`);
</script>

{#if layer === 'front'}
  <path d={BAND} fill="none" stroke={glow ?? INK.line} stroke-width="7.6" stroke-opacity={glow ? 1 : 0.7} stroke-linecap="round" />
  <path d={BAND} fill="none" stroke={INK.base} stroke-width="5.4" stroke-linecap="round" />
  <path d="M-18 -6.2Q0 -7.6 18 -6.2" fill="none" stroke={INK.top} stroke-width="1.7" stroke-linecap="round" opacity=".8" />
{/if}
{#each cups as c (c.side)}
  {#if c.back === (layer === 'back')}
    <g transform="translate({c.x} 32)">
      <rect x={-c.w - 1.5} y="-13.5" width={c.w * 2 + 3} height="27" rx={c.w} fill={INK.far} {...edge(INK, glow)} />
      <rect x={-c.w + 1} y="-11" width={c.w * 2 - 2} height="22" rx={c.w - 1} fill={INK.base} />
      <rect x={-c.w * 0.5} y="-7.5" width={c.w} height="15" rx={c.w * 0.5} fill={CLOTH.base} />
      <rect x={-c.w * 0.28} y="-5" width={c.w * 0.34} height="7" rx={c.w * 0.17} fill={CLOTH.top} opacity=".85" />
    </g>
  {/if}
{/each}
{#if layer === 'front'}
  {#if glow}<path d={arm} fill="none" stroke={glow} stroke-width="4.4" stroke-linecap="round" />{/if}
  <path d={arm} fill="none" stroke={INK.base} stroke-width="2.6" stroke-linecap="round" />
  <rect x={mic - 5} y="51.4" width="10" height="7" rx="3.5" fill={INK.base} {...edge(INK, glow)} />
  <circle cx={mic + 2} cy="54.9" r="1.3" fill={CLOTH.top} />
{/if}
