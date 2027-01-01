<script lang="ts">
  import ExternalLink from '@lucide/svelte/icons/external-link';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import { takeFocus } from '$lib/components/focus.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { SITES, target } from './web';

  interface Props { onclose: () => void }
  let { onclose }: Props = $props();
  const t = translator({
    title: ['Bilder aus dem Netz', 'Pictures from the web'], close: ['Schließen', 'Close'],
    field: ['Suchwort oder Adresse', 'Search word or address'], open: ['Öffnen', 'Open'],
    sites: ['Suchen bei', 'Search on'],
    how: ['Die Seite geht in einem eigenen Fenster auf. Zeig dort mit der Maus auf ein Bild und klick auf „Auf die Pinnwand“.', 'The page opens in a window of its own. Point at a picture there and click “Add to board”.'],
    rights: ['Beim Öffnen gehen Daten an die Seite, wie in jedem Browser. Die Bilder gehören denen, die sie gemacht haben.', 'Opening a page sends data to it, as in any browser. The pictures belong to the people who made them.'],
  });
  let words = $state('');
  const visit = (url: string) => void attempt(() => call('web_open', { url }));
</script>

<aside aria-label={t('title')}>
  <header>
    <h2>{t('title')}</h2>
    <IconButton label={t('close')} onclick={onclose}><X /></IconButton>
  </header>
  <form onsubmit={(e) => { e.preventDefault(); if (words.trim()) visit(target(words)); }}>
    <TextField bind:value={words} label={t('field')} placeholder={t('field')} type="search" {@attach takeFocus} />
    <Button type="submit" variant="primary" disabled={!words.trim()}>{t('open')}</Button>
  </form>
  <div class="sites" role="group" aria-labelledby="board-sites">
    <h3 id="board-sites">{t('sites')}</h3>
    {#each SITES as site (site.url)}
      <button type="button" onclick={() => visit(site.url(words.trim()))}>{local(site.name)}<ExternalLink /></button>
    {/each}
  </div>
  <p>{t('how')}</p>
  <p>{t('rights')}</p>
</aside>

<style>
  aside { display: grid; align-content: start; gap: 16px; width: 268px; height: 100%; padding: 16px 18px; overflow-y: auto; background: var(--surface); box-shadow: inset 1px 0 var(--line); }
  header { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-right: -6px; }
  h2 { font: 650 17px/1.2 var(--font-display); }
  h3 { margin-bottom: 4px; color: var(--muted); font-size: 13px; font-weight: 600; }
  form { display: grid; gap: 8px; }
  .sites { display: grid; gap: 4px; }
  .sites button { display: flex; align-items: center; justify-content: space-between; height: 38px; padding: 0 12px; border: 0; border-radius: var(--r-small); background: var(--hover); font-weight: 600; }
  .sites button:hover { background: var(--press); }
  .sites :global(svg) { width: 15px; height: 15px; color: var(--muted); }
  p { color: var(--muted); font-size: 13px; text-wrap: pretty; }
</style>
