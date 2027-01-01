<script lang="ts">
  import { allZones, matchZone, zoneCity } from '../data/zones';
  interface Props { value: string; label: string; onchange: (zone: string) => void }
  let { value, label, onchange }: Props = $props();
  const uid = $props.id();

  /** Unknown places jump back to the last valid one, an empty field removes the place. */
  function commit(input: HTMLInputElement): void {
    const zone = input.value.trim() ? matchZone(input.value) : '';
    if (zone !== null && zone !== value) onchange(zone);
    input.value = zoneCity(zone ?? value);
  }
</script>

<input value={zoneCity(value)} list="{uid}-zones" aria-label={label} autocomplete="off" spellcheck="false"
  onfocus={(e) => e.currentTarget.select()} onchange={(e) => commit(e.currentTarget)} onkeydown={(e) => e.key === 'Enter' && commit(e.currentTarget)} />
<datalist id="{uid}-zones">
  {#each allZones() as zone (zone)}<option value={zoneCity(zone)}>{zone.split('/')[0]}</option>{/each}
</datalist>

<style>
  input { width: 160px; height: 34px; padding: 0 12px; border: 1px solid var(--line); border-radius: 10px; background: rgb(var(--bg-rgb) / 0.35); }
  input:focus { outline: none; border-color: var(--accent); }
</style>
