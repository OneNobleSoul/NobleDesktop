<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import { keepFocus } from './focus.svelte';

  interface Props extends Omit<HTMLButtonAttributes, 'aria-label'> {
    /** Read by screen readers and shown as tooltip. */
    label: string;
    active?: boolean;
    size?: number;
    children: Snippet;
  }
  let { label, active = false, size = 32, children, class: extra = '', ...rest }: Props = $props();
  let button: HTMLButtonElement;
  keepFocus(() => button, () => rest.disabled);
</script>

<button bind:this={button} type="button" class={['icon', { active }, extra]} style:--s="{size}px" title={label} aria-label={label} {...rest}>
  {@render children()}
</button>

<style>
  .icon {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--s);
    height: var(--s);
    padding: 0;
    border: 0;
    border-radius: 9px;
    background: transparent;
    color: var(--muted);
    transition: background 0.15s, color 0.15s;
  }
  .icon :global(svg) { width: 55%; height: 55%; }
  .icon:hover { background: var(--hover); color: var(--text); }
  .icon:active { background: var(--press); }
  .icon:disabled { opacity: 0.4; pointer-events: none; }
  .active { color: var(--accent); }
</style>
