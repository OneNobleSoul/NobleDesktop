<script lang="ts">
  // Field for a number with decimals. While the input is wrong, the last good value stays in use.
  import TextField from '$lib/components/TextField.svelte';
  import { decimals, readNumber, type Limits } from '$lib/games/sensitivity';
  import { formatNumber, locale, translator } from '$lib/state/i18n.svelte';

  interface Props { label: string; value: number; limits: Limits; unit?: string; onchange: (value: number) => void }
  let { label, value, limits, unit = '', onchange }: Props = $props();
  const t = translator({
    empty: ['Hier fehlt eine Zahl.', 'A number is missing here.'],
    number: ['Das ist keine Zahl.', 'This is not a number.'],
    whole: ['Hier geht nur eine ganze Zahl.', 'Only a whole number works here.'],
    range: ['Erlaubt sind {min} bis {max}.', 'Allowed are {min} to {max}.'],
    kept: ['Es gilt weiter {value}.', '{value} still applies.'],
  });

  /** What is typed, as long as it belongs to the stored value. */
  let draft = $state<{ text: string; value: number }>();
  const typed = $derived(draft?.value === value ? draft.text : undefined);
  const number = (n: number) => formatNumber(n, decimals(n));
  const error = $derived.by(() => {
    const read = typed === undefined ? value : readNumber(typed, limits);
    if (typeof read === 'number') return '';
    const wrong = read === 'number' && limits.whole ? 'whole' : read;
    return `${t(wrong, { min: number(limits.min), max: number(limits.max) })} ${t('kept', { value: number(value) })}`;
  });
  /** Without grouped digits, so it can be read again. */
  const plain = $derived(locale.current === 'de' ? String(value).replace('.', ',') : String(value));

  function input(text: string): void {
    const read = readNumber(text, limits);
    draft = { text, value: typeof read === 'number' ? read : value };
    if (typeof read === 'number') onchange(read);
  }
</script>

<div class={{ unit }} style:--unit="{unit.length}ch">
  <TextField bind:value={() => typed ?? plain, input} {label} {error} inputmode={limits.whole ? 'numeric' : 'decimal'} maxlength={12} onblur={() => error || (draft = undefined)} />
  {#if unit}<span aria-hidden="true">{unit}</span>{/if}
</div>

<style>
  div { position: relative; min-width: 0; }
  div :global(input) { font-weight: 600; font-variant-numeric: tabular-nums; }
  .unit :global(input) { padding-right: calc(var(--unit) + 18px); }
  div > span { position: absolute; right: 12px; top: 0; line-height: 34px; color: var(--muted); font-size: 13px; pointer-events: none; }
</style>
