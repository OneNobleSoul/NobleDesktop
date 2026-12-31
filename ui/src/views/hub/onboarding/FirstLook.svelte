<script lang="ts">
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Look } from '$lib/types';
  import MiniDesk from '../mini/MiniDesk.svelte';
  import { firstLooks } from './first';

  interface Props { looks: Look[]; picked: string; onpick: (id: string) => void }
  let { looks, picked, onpick }: Props = $props();
  const t = translator({ label: ['Erster Look', 'First look'] });
  const shown = $derived(firstLooks(looks));

  function key(e: KeyboardEvent): void {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const next = (shown.findIndex((l) => l.id === picked) + step + shown.length) % shown.length;
    onpick(shown[next]!.id);
    ((e.currentTarget as HTMLElement).children[next] as HTMLElement).focus();
  }
</script>

<div role="radiogroup" aria-label={t('label')} tabindex="-1" onkeydown={key}>
  {#each shown as look (look.id)}
    <button type="button" role="radio" aria-checked={look.id === picked} tabindex={look.id === picked ? 0 : -1} onclick={() => onpick(look.id)}>
      <span><MiniDesk appearance={look.appearance} /></span>{local(look.name)}
    </button>
  {/each}
</div>

<style>
  div { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 16px; }
  button { display: grid; gap: 7px; padding: 0; border: 0; border-radius: var(--r-small); background: transparent; font-weight: 600; text-align: left; }
  span { display: block; border-radius: var(--r-small); overflow: hidden; }
  button[aria-checked='true'] span { box-shadow: 0 0 0 2px var(--surface), 0 0 0 5px var(--accent); }
</style>
