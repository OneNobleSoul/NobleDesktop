<script lang="ts">
  import WorkspaceIcon from '$lib/tools/WorkspaceIcon.svelte';
  import { appIcon } from './icons';

  interface Props { name: string; target: string; size?: number }
  let { name, target, size = 32 }: Props = $props();
  const icon = $derived(appIcon(target));
  const tint = $derived([...name].reduce((n, c) => n + c.charCodeAt(0), 0) % 3);
</script>

{#snippet letter()}<span class={['letter', `t${tint}`]} style:font-size="{size * 0.44}px">{name.trim().charAt(0).toUpperCase()}</span>{/snippet}

<span class="app" style:width="{size}px" style:height="{size}px" aria-hidden="true">
  {#if target.startsWith('workspace:')}
    <WorkspaceIcon {name} {size} />
  {:else}{#await icon}
    {@render letter()}
  {:then src}
    {#if src}<img {src} alt="" />{:else}{@render letter()}{/if}
  {/await}{/if}
</span>

<style>
  .app { display: block; flex: none; }
  img, .letter { width: 100%; height: 100%; display: grid; place-items: center; border-radius: 26%; }
  img { object-fit: contain; border-radius: 0; }
  .letter { background: rgb(var(--accent-rgb) / 0.22); font-weight: 700; }
  .t1 { background: rgb(var(--accent2-rgb) / 0.3); }
  .t2 { background: rgb(var(--text-rgb) / 0.13); }
</style>
