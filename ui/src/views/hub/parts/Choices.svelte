<script lang="ts" generics="T extends string">
  // One of a few options that need a sentence of explanation each.
  interface Props { label: string; value: T; options: { value: T; label: string; text: string }[]; onchange: (value: T) => void }
  let { label, value, options, onchange }: Props = $props();

  function key(e: KeyboardEvent): void {
    const step = e.key === 'ArrowDown' || e.key === 'ArrowRight' ? 1 : e.key === 'ArrowUp' || e.key === 'ArrowLeft' ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const next = (options.findIndex((o) => o.value === value) + step + options.length) % options.length;
    onchange(options[next]!.value);
    ((e.currentTarget as HTMLElement).children[next] as HTMLElement).focus();
  }
</script>

<div role="radiogroup" aria-label={label} tabindex="-1" onkeydown={key}>
  {#each options as o (o.value)}
    <button type="button" role="radio" aria-checked={o.value === value} tabindex={o.value === value ? 0 : -1} onclick={() => onchange(o.value)}>
      <i></i>
      <span><strong>{o.label}</strong>{o.text}</span>
    </button>
  {/each}
</div>

<style>
  div { display: grid; gap: 2px; margin: 0 -14px; }
  button { display: flex; align-items: flex-start; gap: 14px; padding: 11px 14px; border: 0; border-radius: var(--r-tile); background: transparent; color: var(--muted); text-align: left; }
  button:hover { background: var(--hover); }
  strong { display: block; color: var(--text); font-weight: 650; }
  i { flex: none; width: 18px; height: 18px; margin-top: 2px; border-radius: 9px; box-shadow: inset 0 0 0 2px rgb(var(--text-rgb) / 0.35); transition: box-shadow 0.15s; }
  button[aria-checked='true'] i { box-shadow: inset 0 0 0 5.5px var(--accent); }
</style>
