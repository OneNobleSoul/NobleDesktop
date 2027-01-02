<script lang="ts">
  import type { Snippet } from 'svelte';
  import { hub } from '../state/hub.svelte';
  import { land } from './land';

  interface Props {
    title?: string;
    hint?: string;
    /** Target for the search. */
    id?: string;
    aside?: Snippet;
    children: Snippet;
  }
  let { title = '', hint = '', id, aside, children }: Props = $props();
  let element: HTMLElement;

  $effect(() => {
    if (!id || hub.section !== id) return;
    hub.section = null;
    land(element);
  });
</script>

<section bind:this={element} aria-label={title || undefined}>
  {#if title}
    <header>
      <div>
        <h2>{title}</h2>
        {#if hint}<p>{hint}</p>{/if}
      </div>
      {@render aside?.()}
    </header>
  {/if}
  {@render children()}
</section>

<style>
  section { display: grid; grid-template-columns: minmax(0, 1fr); gap: 12px; border-radius: 4px; scroll-margin-top: 28px; outline: none; }
  header { display: flex; align-items: flex-end; justify-content: space-between; gap: 20px; }
  h2 { font: 680 19px/1.25 var(--font-display); }
  p { margin-top: 3px; max-width: 64ch; color: var(--muted); text-wrap: pretty; }
</style>
