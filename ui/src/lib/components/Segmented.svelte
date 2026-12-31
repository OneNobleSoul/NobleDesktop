<script lang="ts" generics="T extends string">
  interface Props {
    value: T;
    options: { value: T; label: string }[];
    label: string;
    onchange: (value: T) => void;
  }
  let { value, options, label, onchange }: Props = $props();

  function key(e: KeyboardEvent): void {
    const step = e.key === 'ArrowRight' || e.key === 'ArrowDown' ? 1 : e.key === 'ArrowLeft' || e.key === 'ArrowUp' ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const i = options.findIndex((o) => o.value === value);
    const next = (i + step + options.length) % options.length;
    onchange(options[next]!.value);
    ((e.currentTarget as HTMLElement).children[next] as HTMLElement).focus();
  }
</script>

<div role="radiogroup" aria-label={label} tabindex="-1" onkeydown={key}>
  {#each options as o (o.value)}
    <button type="button" role="radio" aria-checked={o.value === value} tabindex={o.value === value ? 0 : -1} onclick={() => onchange(o.value)}>{o.label}</button>
  {/each}
</div>

<style>
  div {
    display: inline-flex;
    padding: 3px;
    gap: 2px;
    border-radius: 11px;
    background: var(--hover);
  }
  button {
    border: 0;
    height: 28px;
    padding: 0 12px;
    border-radius: 8px;
    background: transparent;
    color: var(--muted);
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
    transition: background 0.15s, color 0.15s;
  }
  button:hover { color: var(--text); }
  button[aria-checked='true'] { background: rgb(var(--text-rgb) / 0.14); color: var(--text); }
</style>
