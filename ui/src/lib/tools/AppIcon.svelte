<script lang="ts">
  // Icon of a program or a workspace, or a tile in the colours of the look when there is none.
  import type { Snippet } from 'svelte';
  import { appGlyph, initial, tint } from './appGlyph';
  import { appIcon } from './appIcons';
  import WorkspaceIcon from './WorkspaceIcon.svelte';

  interface Props {
    name: string;
    /** Path of the exe or link, or `workspace:<id>`. */
    target: string;
    size: number;
    /** Instead of the tile. */
    fallback?: Snippet;
  }
  let { name, target, size, fallback }: Props = $props();

  let url = $state<string>();
  $effect(() => {
    let current = true;
    url = undefined;
    void appIcon(target).then((icon) => current && (url = icon));
    return () => (current = false);
  });
  const Glyph = $derived(appGlyph(name));
</script>

<span class="icon" style:--s="{size}px" aria-hidden="true">
  {#if target.startsWith('workspace:')}
    <WorkspaceIcon {name} {size} />
  {:else if url}
    <img src={url} alt="" draggable="false" onerror={() => (url = '')} />
  {:else if url === '' && fallback}
    {@render fallback()}
  {:else if url === ''}
    <span class={['tile', `tint${tint(name, 6)}`]}>
      {#if Glyph}<Glyph />{:else}{initial(name)}{/if}
    </span>
  {/if}
</span>

<style>
  .icon { display: block; flex: none; width: var(--s); height: var(--s); }
  img { display: block; width: 100%; height: 100%; object-fit: contain; }
  .tile {
    --ink: var(--bg);
    display: grid; place-items: center; width: 100%; height: 100%;
    border-radius: calc(var(--s) * 0.26);
    background: var(--fill);
    color: var(--ink);
    font: 700 calc(var(--s) * 0.5) / 1 var(--font-display);
    box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.12);
  }
  .tile :global(svg) { width: 54%; height: 54%; stroke-width: 2.1; }
  .tint0 { --fill: var(--accent); --ink: var(--on-accent); }
  .tint1 { --fill: color-mix(in oklab, var(--accent2) 78%, var(--bg)); --ink: var(--text); }
  .tint2 { --fill: color-mix(in oklab, var(--accent) 34%, var(--surface)); --ink: var(--text); }
  .tint3 { --fill: var(--text); --ink: var(--bg); }
  .tint4 { --fill: color-mix(in oklab, var(--accent2) 36%, var(--surface)); --ink: var(--text); }
  .tint5 { --fill: color-mix(in oklab, var(--text) 16%, var(--surface)); --ink: var(--accent); }
</style>
