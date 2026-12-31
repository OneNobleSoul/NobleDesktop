<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';

  interface Props { label: string; value: string; onchange: (hex: string) => void }
  let { label, value, onchange }: Props = $props();
  const t = translator({ hex: ['{label} als Hexwert', '{label} as hex value'] });

  function type(e: Event & { currentTarget: HTMLInputElement }): void {
    const hex = `#${e.currentTarget.value.trim().replace(/^#/, '').toLowerCase()}`;
    if (/^#[0-9a-f]{6}$/.test(hex)) onchange(hex);
    else e.currentTarget.value = value;
  }
</script>

<span class="color">
  <input type="color" {value} aria-label={label} oninput={(e) => onchange(e.currentTarget.value)} />
  <input type="text" {value} maxlength="7" spellcheck="false" aria-label={t('hex', { label })} onchange={type} />
</span>

<style>
  .color { display: inline-flex; align-items: center; gap: 10px; }
  input[type='color'] { width: 38px; height: 30px; padding: 0; border: 0; border-radius: 9px; background: none; }
  input[type='color']::-webkit-color-swatch-wrapper { padding: 0; }
  input[type='color']::-webkit-color-swatch { border: 0; border-radius: 9px; box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.25); }
  input[type='text'] { width: 8.5ch; padding: 4px 0; border: 0; border-bottom: 1px solid var(--line); background: transparent; font-variant-numeric: tabular-nums; }
  input[type='text']:focus { outline: none; border-color: var(--accent); }
</style>
