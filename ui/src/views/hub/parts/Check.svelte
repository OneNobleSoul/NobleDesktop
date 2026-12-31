<script lang="ts">
  import CheckIcon from '@lucide/svelte/icons/check';

  interface Props { checked: boolean; label: string; onchange: (checked: boolean) => void }
  let { checked, label, onchange }: Props = $props();
</script>

<button type="button" role="checkbox" aria-checked={checked} aria-label={label} onclick={() => onchange(!checked)}>
  {#if checked}<CheckIcon />{/if}
</button>

<style>
  button { display: grid; place-items: center; flex: none; width: 22px; height: 22px; padding: 0; border: 0; border-radius: 7px; background: transparent; box-shadow: inset 0 0 0 2px rgb(var(--text-rgb) / 0.35); }
  button:hover { box-shadow: inset 0 0 0 2px var(--accent); }
  button[aria-checked='true'] { background: var(--accent); color: var(--on-accent); box-shadow: none; }
  button :global(svg) { width: 14px; height: 14px; stroke-width: 3.2; }
</style>
