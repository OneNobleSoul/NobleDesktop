<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import { hub } from '../state/hub.svelte';
  import { reducedMotion } from '../state/visuals.svelte';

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
    void tick().then(() => {
      element.scrollIntoView({ behavior: reducedMotion() ? 'auto' : 'smooth', block: 'center' });
      const glow = 'rgb(var(--accent-rgb) / 0.16)';
      element.animate([{ background: glow, boxShadow: `0 0 0 14px ${glow}` }, { background: glow, boxShadow: `0 0 0 14px ${glow}`, offset: 0.6 }, {}], 1800);
    });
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
  section { display: grid; grid-template-columns: minmax(0, 1fr); gap: 12px; border-radius: 4px; }
  header { display: flex; align-items: flex-end; justify-content: space-between; gap: 20px; }
  h2 { font: 680 19px/1.25 var(--font-display); }
  p { margin-top: 3px; max-width: 64ch; color: var(--muted); text-wrap: pretty; }
</style>
