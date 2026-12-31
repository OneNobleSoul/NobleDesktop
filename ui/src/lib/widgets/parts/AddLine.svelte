<script lang="ts">
  // The line at the bottom of a list where new entries are typed.
  import Plus from '@lucide/svelte/icons/plus';
  import type { Snippet } from 'svelte';

  interface Props {
    value: string;
    placeholder: string;
    label: string;
    /** Return false to keep the text, for example because it was not understood. */
    onadd: (value: string) => boolean | void;
    children?: Snippet;
  }
  let { value = $bindable(), placeholder, label, onadd, children }: Props = $props();

  function submit(e: SubmitEvent): void {
    e.preventDefault();
    const text = value.trim();
    if (text && onadd(text) !== false) value = '';
  }
</script>

<form onsubmit={submit}>
  <Plus aria-hidden="true" />
  <input bind:value {placeholder} aria-label={label} autocomplete="off" maxlength="300" onkeydown={(e) => { if (e.key === 'Escape') { value = ''; e.currentTarget.blur(); } }} />
  {@render children?.()}
</form>

<style>
  form { flex: none; position: relative; display: flex; align-items: center; gap: 8px; height: 34px; padding: 0 12px 0 10px; border-radius: 11px; background: rgb(var(--text-rgb) / 0.07); color: var(--muted); }
  form:focus-within { background: rgb(var(--text-rgb) / 0.1); box-shadow: 0 0 0 1.5px var(--accent); }
  form > :global(svg) { flex: none; width: 16px; height: 16px; }
  form:focus-within > :global(svg) { color: var(--accent); }
  input { flex: 1; min-width: 0; border: 0; padding: 0; background: none; color: var(--text); outline: none; }
  input::placeholder { color: var(--muted); }
</style>
