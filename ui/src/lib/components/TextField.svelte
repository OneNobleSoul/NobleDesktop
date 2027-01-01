<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  interface Props extends Omit<HTMLInputAttributes, 'value'> {
    value: string;
    label: string;
    error?: string;
  }
  let { value = $bindable(), label, error = '', class: extra = '', ...rest }: Props = $props();
</script>

<span class={['field', extra]}>
  <input bind:value aria-label={label} aria-invalid={error ? 'true' : undefined} autocomplete="off" spellcheck="false" {...rest} />
  {#if error}<small role="alert">{error}</small>{/if}
</span>

<style>
  .field { display: grid; gap: 4px; min-width: 0; }
  input {
    width: 100%;
    height: 34px;
    padding: 0 12px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: rgb(var(--bg-rgb) / 0.35);
  }
  input::placeholder { color: var(--muted); }
  input:focus { outline: none; border-color: var(--accent); }
  input[aria-invalid] { border-color: #e2485c; }
  small { color: color-mix(in srgb, #e2485c 70%, var(--text)); }
</style>
