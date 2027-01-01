<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import { keepFocus } from './focus.svelte';

  interface Props extends HTMLButtonAttributes {
    variant?: 'primary' | 'soft' | 'ghost' | 'danger';
    size?: 'sm' | 'md';
    children: Snippet;
  }
  let { variant = 'soft', size = 'md', children, type = 'button', class: extra = '', ...rest }: Props = $props();
  let button: HTMLButtonElement;
  keepFocus(() => button, () => rest.disabled);
</script>

<button bind:this={button} {type} class={['btn', variant, size, extra]} {...rest}>{@render children()}</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    border: 0;
    border-radius: 10px;
    padding: 0 14px;
    height: 36px;
    font-weight: 600;
    white-space: nowrap;
    background: var(--hover);
    transition: background 0.15s, transform 0.15s var(--ease), filter 0.15s;
  }
  .btn :global(svg) { width: 16px; height: 16px; flex: none; }
  .sm { height: 28px; padding: 0 10px; font-size: 13px; border-radius: 8px; gap: 6px; }
  .btn:hover { background: var(--press); }
  .btn:active { transform: scale(0.97); }
  .btn:disabled { opacity: 0.45; pointer-events: none; }
  .primary { background: var(--accent); color: var(--on-accent); }
  .primary:hover { background: var(--accent); filter: brightness(1.08); }
  .ghost { background: transparent; }
  .danger { background: rgb(226 72 92 / 0.16); color: color-mix(in srgb, #e2485c 70%, var(--text)); }
  .danger:hover { background: rgb(226 72 92 / 0.28); }
</style>
