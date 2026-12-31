<script lang="ts">
  import Download from '@lucide/svelte/icons/download';
  import Button from '$lib/components/Button.svelte';
  import { call } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { Download as Item } from '$lib/types';
  import Empty from '../../parts/Empty.svelte';
  import Note from '../../parts/Note.svelte';
  import Page from '../../parts/Page.svelte';
  import Section from '../../parts/Section.svelte';
  import LinkBar from './LinkBar.svelte';
  import Options from './Options.svelte';
  import { problemText } from './problems';
  import Result from './Result.svelte';
  import Row from './Row.svelte';
  import Setup from './Setup.svelte';
  import { checkTools, downloads, install } from './state.svelte';

  const t = translator({
    title: ['Downloads', 'Downloads'],
    lead: ['Speichere Videos und Musik von Webseiten. Link einfügen, Qualität wählen, fertig.', 'Save videos and music from web pages. Paste a link, choose the quality, done.'],
    off: ['Downloads sind ausgeschaltet', 'Downloads are switched off'],
    offText: ['Schalte sie oben rechts ein. Fertige Dateien bleiben, wo sie sind.', 'Switch them on at the top right. Finished files stay where they are.'],
    list: ['Deine Downloads', 'Your downloads'], clear: ['Liste aufräumen', 'Tidy up the list'],
    empty: ['Noch nichts heruntergeladen', 'Nothing downloaded yet'],
    emptyText: ['Kopiere im Browser den Link eines Videos und klick hier oben auf „Einfügen“.', 'Copy the link of a video in your browser and click “Paste” up here.'],
    allowed: ['Lade nur herunter, was du darfst, zum Beispiel eigene Videos oder Inhalte mit freier Lizenz.', 'Only download what you are allowed to, for example your own videos or content with a free licence.'],
    ffmpeg: ['Ohne ffmpeg gibt es viele Videos nur in kleiner Qualität. Es ist kostenlos und wird einmal installiert.', 'Without ffmpeg many videos are only available in low quality. It is free and is installed once.'],
    install: ['ffmpeg installieren', 'Install ffmpeg'], installing: ['Installation läuft', 'Installing'],
    repair: ['Neu installieren', 'Install again'],
  });

  const isOn = $derived(app.settings.modules.downloads);
  const isMissing = $derived(downloads.tools?.ytdlp === '');
  let list = $state.raw<Item[]>([]);
  const hasOld = $derived(list.some((d) => ['done', 'failed', 'cancelled'].includes(d.state)));

  $effect(() => live('downloads', () => call('dl_list'), (now) => (list = now)));
  $effect(() => {
    if (isOn) void checkTools();
  });

  /** The user may come back from installing something. */
  function onfocus(): void {
    if (isOn && !downloads.installing && !(downloads.tools?.ytdlp && downloads.tools.ffmpeg)) void checkTools();
  }
</script>

<svelte:window {onfocus} />

<Page title={t('title')} lead={t('lead')} module="downloads">
  {#if !isOn}
    <Empty icon={Download} title={t('off')} text={t('offText')} />
  {:else}
    {#if isMissing}
      <Setup />
    {:else}
      <div class="new">
        <LinkBar />
        {#if downloads.phase === 'ready' && downloads.info}<Result info={downloads.info} />{/if}
        <p>{t('allowed')}</p>
      </div>
      {#if downloads.toolProblem}
        <Note tone="warn">
          {problemText(downloads.toolProblem)}
          {#snippet action()}<Button size="sm" disabled={downloads.installing} onclick={() => void install()}>{t(downloads.installing ? 'installing' : 'repair')}</Button>{/snippet}
        </Note>
      {:else if downloads.tools && !downloads.tools.ffmpeg}
        <Note>
          {t('ffmpeg')}
          {#snippet action()}<Button size="sm" disabled={downloads.installing} onclick={() => void install()}>{t(downloads.installing ? 'installing' : 'install')}</Button>{/snippet}
        </Note>
      {/if}
    {/if}

    {#if list.length}
      <Section title={t('list')}>
        {#snippet aside()}{#if hasOld}<Button size="sm" variant="ghost" onclick={() => void call('dl_clear')}>{t('clear')}</Button>{/if}{/snippet}
        <ul>{#each list as item (item.id)}<Row {item} />{/each}</ul>
      </Section>
    {:else if !isMissing && downloads.phase === 'idle'}
      <Empty icon={Download} title={t('empty')} text={t('emptyText')} />
    {/if}

    {#if !isMissing}<Options />{/if}
  {/if}
</Page>

<style>
  .new { display: grid; grid-template-columns: minmax(0, 1fr); gap: 12px; }
  .new p { color: var(--muted); font-size: 13px; }
  ul { display: grid; margin: 0; padding: 0; list-style: none; }
</style>
