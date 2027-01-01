<script lang="ts">
  // Some values of a crosshair that belong together, with the switch that shows them.
  import Toggle from '$lib/components/Toggle.svelte';
  import { read, SPECS, write, type Key, type Profile } from '$lib/games/crosshair';
  import { formatNumber } from '$lib/state/i18n.svelte';
  import Range from '../../parts/Range.svelte';
  import { percent } from '../../util/format';

  interface Props { title: string; profile: Profile; main: Key; rows: { key: Key; label: string }[]; onchange: (profile: Profile) => void }
  let { title, profile, main, rows, onchange }: Props = $props();
  const on = $derived(read(profile, main) === 1);
  const set = (key: Key, value: number) => onchange(write(profile, key, value));
</script>

<section aria-label={title}>
  <header><h3>{title}</h3><Toggle checked={on} label={title} onchange={(value) => set(main, Number(value))} /></header>
  {#if on}
    {#each rows as { key, label } (key)}
      {const { kind, min, max } = $derived(SPECS[key])}
      <div>
        <span>{label}</span>
        {#if kind === 'flag'}
          <Toggle checked={read(profile, key) === 1} label="{title}, {label}" onchange={(value) => set(key, Number(value))} />
        {:else}
          <Range label="{title}, {label}" value={read(profile, key)} {min} {max} step={kind === 'share' ? 0.05 : 1} format={kind === 'share' ? percent : formatNumber} oninput={(value) => set(key, value)} />
        {/if}
      </div>
    {/each}
  {/if}
</section>

<style>
  section { display: grid; gap: 2px; padding-block: 12px; border-top: 1px solid var(--line); }
  header, div { display: flex; align-items: center; gap: 12px; min-height: 32px; }
  header { justify-content: space-between; }
  h3 { font-size: 15px; font-weight: 650; }
  span { flex: 1 0 128px; color: var(--muted); }
  div :global(input) { flex: 1 1 200px; }
  div :global(output) { min-width: 46px; }
</style>
