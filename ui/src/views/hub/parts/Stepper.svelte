<script lang="ts">
  import Minus from '@lucide/svelte/icons/minus';
  import Plus from '@lucide/svelte/icons/plus';
  import { translator } from '$lib/state/i18n.svelte';

  interface Props { label: string; value: number; min: number; max: number; step?: number; unit?: string; onchange: (value: number) => void }
  let { label, value, min, max, step = 1, unit = '', onchange }: Props = $props();
  const t = translator({ less: ['{label} verringern', 'Decrease {label}'], more: ['{label} erhöhen', 'Increase {label}'] });

  function set(next: number): void {
    if (Number.isFinite(next)) onchange(Math.min(max, Math.max(min, Math.round(next))));
  }
</script>

<div class="stepper">
  <button type="button" aria-label={t('less', { label })} disabled={value <= min} onclick={() => set(value - step)}><Minus /></button>
  <label>
    <input type="number" {min} {max} {value} aria-label={label} onchange={(e) => { set(e.currentTarget.valueAsNumber); e.currentTarget.value = String(value); }} />
    {#if unit}<span>{unit}</span>{/if}
  </label>
  <button type="button" aria-label={t('more', { label })} disabled={value >= max} onclick={() => set(value + step)}><Plus /></button>
</div>

<style>
  .stepper { display: inline-flex; align-items: center; height: 34px; border-radius: 10px; background: var(--hover); }
  button { display: grid; place-items: center; width: 32px; height: 34px; padding: 0; border: 0; border-radius: 10px; background: transparent; color: var(--muted); }
  button:hover { color: var(--text); background: var(--hover); }
  button:disabled { opacity: 0.35; }
  button :global(svg) { width: 15px; height: 15px; }
  label { display: flex; align-items: baseline; gap: 4px; }
  input { width: 5ch; padding: 0; border: 0; background: transparent; text-align: right; font-weight: 650; font-variant-numeric: tabular-nums; appearance: textfield; }
  input:focus-visible { outline-offset: 5px; border-radius: 4px; }
  input::-webkit-inner-spin-button { display: none; }
  span { min-width: 3ch; color: var(--muted); font-size: 13px; }
</style>
