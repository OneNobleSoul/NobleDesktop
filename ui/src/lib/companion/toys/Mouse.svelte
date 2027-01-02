<script lang="ts">
  // A wind-up mouse made of tin with a saddle in the accent colour. It stays upright and only its key turns.
  interface Props {
    /** The centre on the screen. */
    x: number;
    y: number;
    r: number;
    /** A little shaking while it runs. */
    turn?: number;
    /** 1 looks to the right, -1 to the left. */
    side?: 1 | -1;
    /** Turn of the key in degrees. */
    key?: number;
    /** In the air there is no shadow below. */
    air?: boolean;
  }
  let { x, y, r, turn = 0, side = 1, key = 0, air = false }: Props = $props();
  const id = $props.id();
  const k = $derived(r / 40);
  /** The key turns around its stem, so we see it from the front and from its edge. */
  const wide = $derived(Math.round(Math.max(0.16, Math.abs(Math.cos((key * Math.PI) / 180))) * 100) / 100);

  const BODY = 'M-40 30C-45 3 -26 -19 1 -18C25 -17 42 4 51 22C53.5 28 50 33 44 33H-37Q-39.6 33 -40 30Z';
  const SADDLE = 'M-26 -24H4L8 6Q9 14 1 14H-21Q-29 14 -28 6Z';
  const TAIL = 'M-38 25C-56 28 -55 8 -66 9C-74 10 -73 20 -67 19';
</script>

<svg class="mouse" aria-hidden="true" width={100 * k} height={100 * k} viewBox="-50 -50 100 100" overflow="visible" style:transform="translate({x - 50 * k}px, {y - 50 * k}px)">
  <defs>
    <clipPath id="{id}-body"><path d={BODY} /></clipPath>
    <radialGradient id="{id}-light" gradientUnits="userSpaceOnUse" cx="2" cy="-14" r="66">
      <stop offset="0" stop-color="#fff" stop-opacity=".55" /><stop offset=".42" stop-color="#fff" stop-opacity="0" />
      <stop offset=".5" stop-color="#241a3a" stop-opacity="0" /><stop offset="1" stop-color="#241a3a" stop-opacity=".5" />
    </radialGradient>
    <radialGradient id="{id}-shadow"><stop offset="0" stop-opacity=".4" /><stop offset="1" stop-opacity="0" /></radialGradient>
  </defs>
  {#if !air}<ellipse cx={side * 3} cy="40" rx="54" ry="8" fill="url(#{id}-shadow)" />{/if}
  <g transform="scale({side} 1) rotate({turn} 0 40)" stroke-linecap="round" stroke-linejoin="round">
    <g fill="none"><path class="rim" d={TAIL} stroke-width="8" /><path class="cord" d={TAIL} stroke-width="4.6" /></g>
    <g transform="translate(-17 -16) rotate(-14)">
      <path d="M0 2V-10" stroke="#6e4320" stroke-width="7" /><path d="M0 2V-10" stroke="#cf8f2c" stroke-width="3.8" />
      <g transform="translate(0 -17) scale({wide} 1)">
        <path d="M0 6C-9 14 -21 8 -20 -2S-7 -13 0 -4C7 -13 19 -12 20 -2S9 14 0 6ZM-13 -3.4A4.4 4.4 0 1 0 -12.9 -3.4ZM13 -3.4A4.4 4.4 0 1 0 13.1 -3.4Z" fill="#f3c14f" fill-rule="evenodd" stroke="#6e4320" stroke-width="2.6" stroke-opacity=".8" />
        <path d="M-16 -5.4Q-12 -8.6 -7 -6.4M6 -6.2Q11 -8.6 15 -6" fill="none" stroke="#ffe9a6" stroke-width="2.2" />
      </g>
    </g>
    <g class="wheel"><circle cx="-21" cy="32" r="7.4" /><circle cx="24" cy="32" r="7.4" /></g>
    <circle class="edge" cx="3" cy="-17" r="12" fill="#8d8aa3" />
    <path class="edge" d={BODY} fill="#b3b1c6" />
    <g clip-path="url(#{id}-body)">
      <path class="saddle" d={SADDLE} /><path d={SADDLE} fill="none" stroke="#fff" stroke-width="2.2" stroke-dasharray="3.4 5" opacity=".55" />
      <path d="M-46 23Q4 28 54 22V40H-46Z" fill="#8d8aa3" opacity=".75" />
      <rect x="-50" y="-30" width="106" height="70" fill="url(#{id}-light)" />
    </g>
    <circle class="edge" cx="15" cy="-15" r="13.5" fill="#b3b1c6" /><circle cx="16" cy="-14" r="8" fill="#f0a9b4" />
    <path d="M7.6 -21Q11.4 -26 17 -25.6" fill="none" stroke="#fff" stroke-width="2.2" opacity=".7" />
    <circle cx="32" cy="6" r="4.6" fill="#1c1626" /><circle cx="30.6" cy="4.4" r="1.6" fill="#fff" />
    <path d="M42 21L56 15M42 24L58 25" fill="none" stroke="#46405c" stroke-width="1.8" opacity=".75" />
    <circle class="edge" cx="51" cy="22" r="5" fill="#e9707f" /><circle cx="49.6" cy="20.2" r="1.5" fill="#fff" opacity=".8" />
  </g>
</svg>

<style>
  .mouse { --dark: color-mix(in srgb, var(--accent), #241a3a 62%); position: absolute; left: 0; top: 0; pointer-events: none; will-change: transform; }
  .edge { stroke: #37314d; stroke-width: 4; stroke-opacity: 0.75; paint-order: stroke; }
  .rim { stroke: var(--dark); opacity: 0.8; }
  .cord { stroke: var(--accent); }
  .saddle { fill: var(--accent); stroke: var(--dark); stroke-width: 3; stroke-opacity: 0.7; }
  .wheel { fill: #3c3650; stroke: #241a3a; stroke-width: 2; }
</style>
