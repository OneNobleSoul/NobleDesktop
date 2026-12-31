<script lang="ts">
  import { dotText, ROWS } from '../data/dots';

  /** Lines of digits below each other. `accent` is the number of characters at the end that take the accent colour. */
  interface Props { lines: string[]; accent?: number }
  let { lines, accent = 0 }: Props = $props();
  const STEP = 10;
  /** Free space between two lines, in dots. */
  const GAP = 2;
  const drawn = $derived(lines.map((text, i) => {
    const plain = i === lines.length - 1 ? text.slice(0, text.length - accent) : text;
    return { ...dotText(text), plain: dotText(plain).columns };
  }));
  const columns = $derived(Math.max(1, ...drawn.map((line) => line.columns)));
  const rows = $derived(lines.length * (ROWS + GAP) - GAP);
</script>

<svg viewBox="0 0 {columns * STEP} {rows * STEP}" style:--ratio={columns / rows} aria-hidden="true">
  {#each drawn as line, l (l)}
    {#each line.lit as lit, i (i)}
      {const column = $derived(i % line.columns)}
      <circle class={{ lit, accent: column >= line.plain }} cx={column * STEP + STEP / 2} cy={(l * (ROWS + GAP) + Math.floor(i / line.columns)) * STEP + STEP / 2} r="4" />
    {/each}
  {/each}
</svg>

<style>
  svg { display: block; overflow: visible; }
  circle { fill: var(--text); opacity: 0.11; transition: opacity 0.35s; }
  .lit { opacity: 1; }
  .accent { fill: var(--accent); }
</style>
