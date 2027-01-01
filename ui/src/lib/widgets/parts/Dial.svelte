<script lang="ts">
  // Face of an analog clock. The caller decides how often the time changes.
  interface Props {
    hours: number;
    minutes: number;
    /** Null hides the second hand. */
    seconds?: number | null;
    marks?: 'bars' | 'numerals' | 'roman' | 'dots' | 'bare';
    day?: number | null;
    /** Draws its own disc, for clocks without a surface. */
    disc?: boolean;
    label: string;
  }
  let { hours, minutes, seconds = null, marks = 'bars', day = null, disc = false, label }: Props = $props();

  const ROMAN = ['XII', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', 'XI'];
  const twelve = Array.from({ length: 12 }, (_, i) => i);
  const sixty = Array.from({ length: 60 }, (_, i) => i).filter((i) => i % 5);
  const on = (r: number) => twelve.map((i) => ({ i, x: Math.sin((i / 6) * Math.PI) * r, y: -Math.cos((i / 6) * Math.PI) * r }));
  const numerals = on(80);
  const dots = on(84);
  const tip = $derived(marks === 'numerals' || marks === 'roman' ? 64 : 82);
  const minuteAngle = $derived((minutes + (seconds ?? 0) / 60) * 6);
  const hourAngle = $derived(((hours % 12) + minutes / 60) * 30);
</script>

<svg viewBox="-100 -100 200 200" role="img" aria-label={label}>
  {#if disc}<circle class="disc" r="99" />{/if}

  {#if marks === 'bars'}
    <g class="minor">
      {#each sixty as i (i)}<line y1="-90" y2="-85" transform="rotate({i * 6})" />{/each}
    </g>
    {#each twelve as i (i)}<line class={['bar', { quarter: i % 3 === 0 }]} y1="-90" y2={i % 3 ? -78 : -70} transform="rotate({i * 30})" />{/each}
  {:else if marks === 'numerals'}
    {#each numerals as { i, x, y } (i)}<text class={['num', { soft: i % 3 }]} {x} {y}>{i || 12}</text>{/each}
  {:else if marks === 'roman'}
    <circle class="track" r="95" />
    {#each twelve as i (i)}<text class="roman" y="-78" transform="rotate({i * 30})">{ROMAN[i]}</text>{/each}
  {:else if marks === 'dots'}
    {#each dots as { i, x, y } (i)}<circle class={['dot', { first: i === 0 }]} cx={x} cy={y} r={i % 3 ? 2.6 : 5} />{/each}
  {:else}
    <line class="bar first" y1="-90" y2="-78" />
  {/if}

  {#if day !== null}
    <g transform="translate({marks === 'numerals' || marks === 'roman' ? 46 : 56} 0)">
      <rect class="window" x="-13" y="-11" width="26" height="22" rx="6" />
      <text class="day">{day}</text>
    </g>
  {/if}

  <rect class="hour" x="-5" y={-tip * 0.62} width="10" height={tip * 0.62 + 12} rx="5" transform="rotate({hourAngle})" />
  <rect class="minute" x="-3.5" y={-tip} width="7" height={tip + 14} rx="3.5" transform="rotate({minuteAngle})" />
  {#if seconds !== null}
    <g transform="rotate({seconds * 6})">
      <rect class="second" x="-1.1" y="-86" width="2.2" height="108" rx="1.1" />
    </g>
  {/if}
  <circle class="cap" r="6.5" />
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; overflow: visible; container-type: inline-size; }
  .disc { fill: rgb(var(--surface-rgb) / max(var(--surface-opacity), 0.7)); }
  line { stroke: var(--text); stroke-linecap: round; }
  .minor line { stroke-width: 1.2; opacity: 0.35; }
  .bar { stroke-width: 3; opacity: 0.75; }
  .quarter { stroke-width: 4.5; opacity: 1; }
  .first { stroke: var(--accent); fill: var(--accent); stroke-width: 5; opacity: 1; }
  .dot { fill: var(--text); opacity: 0.75; }
  .dot.first { fill: var(--accent); stroke: none; opacity: 1; }
  .track { fill: none; stroke: var(--text); stroke-width: 1; opacity: 0.25; }
  text { fill: var(--text); font-family: var(--font-display); text-anchor: middle; dominant-baseline: central; }
  .num { font-size: 23px; font-weight: 600; letter-spacing: -0.03em; }
  .num.soft { font-size: 17px; opacity: 0.55; }
  .roman { font-size: 19px; font-weight: 600; letter-spacing: 0.02em; }
  .window { fill: rgb(var(--text-rgb) / 0.12); }
  .day { font-size: 14px; font-weight: 650; }
  .hour, .minute { fill: var(--text); }
  .second { fill: var(--accent); }
  .cap { fill: var(--accent); }
  @container (max-width: 120px) {
    .minor { display: none; }
  }
</style>
