<script lang="ts">
  // Condition symbols built from a few shapes, coloured by the look.
  import { condition } from '../weather';

  interface Props { code: number; day?: boolean; label?: string }
  let { code, day = true, label }: Props = $props();
  const uid = $props.id();
  const kind = $derived(condition(code));
  /** Sun or moon is visible: alone, or behind a cloud. */
  const alone = $derived(kind === 'clear');
  const behind = $derived(kind === 'partly' || kind === 'showers' || kind === 'snowShowers');
  const wet = $derived(['drizzle', 'rain', 'showers', 'sleet', 'snow', 'snowShowers', 'thunder', 'fog'].includes(kind));
  const rays = [0, 45, 90, 135, 180, 225, 270, 315];
  const CLOUD = 'M20 46h25a10.5 10.5 0 0 0 1.6-20.9A14.5 14.5 0 0 0 19 23.6 11.3 11.3 0 0 0 20 46z';
</script>

<svg viewBox="0 0 64 64" role={label ? 'img' : undefined} aria-label={label} aria-hidden={label ? undefined : 'true'}>
  {#if alone || behind}
    <mask id="{uid}-cut" maskUnits="userSpaceOnUse" x="0" y="0" width="64" height="64">
      <rect width="64" height="64" fill="#fff" />
      {#if behind}<path d={CLOUD} transform={wet ? 'translate(0 -6)' : 'translate(0 4)'} stroke="#000" stroke-width="6" />{/if}
    </mask>
    <g mask="url(#{uid}-cut)">
      <g transform={alone ? 'translate(32 32) scale(1.15)' : wet ? 'translate(45 18) scale(0.8)' : 'translate(44 23) scale(0.95)'}>
        {#if day}
          <circle class="sun" r="11" />
          {#each rays as angle (angle)}<line class="ray" y1="-17" y2="-21.5" transform="rotate({angle})" />{/each}
        {:else}
          <path class="moon" d="M5 -14.5A15 15 0 1 0 14.5 5 12 12 0 0 1 5 -14.5z" />
        {/if}
      </g>
    </g>
  {/if}
  {#if !alone}
    <g transform={wet ? 'translate(0 -6)' : 'translate(0 4)'}>
      {#if kind === 'cloudy'}<path class="far" d={CLOUD} transform="translate(26 -4) scale(0.62)" />{/if}
      <path class={['cloud', { ringed: kind === 'cloudy' }]} d={CLOUD} />
    </g>
  {/if}
  {#if kind === 'rain' || kind === 'showers'}
    <path class="drop" d="M23 47l-3 9M34 47l-3 9M45 47l-3 9" />
  {:else if kind === 'drizzle'}
    <path class="drop" d="M23 48l-1 3M34 53l-1 3M44 48l-1 3" />
  {:else if kind === 'sleet'}
    <path class="drop" d="M23 47l-3 9M45 47l-3 9" /><circle class="flake" cx="33" cy="52" r="2.8" />
  {:else if kind === 'snow' || kind === 'snowShowers'}
    <g class="flake"><circle cx="21" cy="48" r="2.7" /><circle cx="33" cy="54" r="2.7" /><circle cx="45" cy="48" r="2.7" /></g>
  {:else if kind === 'thunder'}
    <path class="bolt" d="M35 38l-9 12h6l-3 10 11-14h-6.5l4.5-8z" />
  {:else if kind === 'fog'}
    <path class="mist" d="M15 48h34M21 55h22" />
  {/if}
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; overflow: visible; }
  .sun, .moon, .bolt { fill: var(--accent); }
  .ray { stroke: var(--accent); stroke-width: 3; stroke-linecap: round; }
  .cloud { fill: light-dark(color-mix(in srgb, var(--text) 58%, var(--surface)), color-mix(in srgb, var(--text) 86%, var(--accent2))); }
  .far { fill: var(--text); opacity: 0.4; }
  .drop, .mist { fill: none; stroke-linecap: round; stroke-width: 3.2; stroke: var(--accent2); }
  .mist { stroke: var(--text); opacity: 0.55; }
  .flake { fill: var(--accent2); }
</style>
