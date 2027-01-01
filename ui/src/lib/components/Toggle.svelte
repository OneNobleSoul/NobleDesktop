<script lang="ts">
  import { keepFocus } from './focus.svelte';

  interface Props {
    checked: boolean;
    label: string;
    disabled?: boolean;
    onchange: (checked: boolean) => void;
  }
  let { checked, label, disabled = false, onchange }: Props = $props();
  let button: HTMLButtonElement;
  keepFocus(() => button, () => disabled);
</script>

<button bind:this={button} type="button" role="switch" aria-checked={checked} aria-label={label} {disabled} class={{ on: checked }} onclick={() => onchange(!checked)}>
  <span></span>
</button>

<style>
  button {
    flex: none;
    width: 40px;
    height: 24px;
    padding: 3px;
    border: 0;
    border-radius: 12px;
    background: rgb(var(--text-rgb) / 0.2);
    transition: background 0.2s;
  }
  span {
    display: block;
    width: 18px;
    height: 18px;
    border-radius: 9px;
    background: var(--text);
    transition: transform 0.25s var(--ease), background 0.2s, width 0.2s;
  }
  button:active span { width: 21px; }
  .on { background: var(--accent); }
  .on span { transform: translateX(16px); background: var(--on-accent); }
  .on:active span { transform: translateX(13px); }
  button:disabled { opacity: 0.45; }
</style>
