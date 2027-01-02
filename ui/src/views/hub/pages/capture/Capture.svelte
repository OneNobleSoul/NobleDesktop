<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Page from '../../parts/Page.svelte';
  import Tabs from '../../parts/Tabs.svelte';
  import { openTab } from '../../parts/tabs';
  import ClipboardSettings from './ClipboardSettings.svelte';
  import Messages from './Messages.svelte';
  import Recording from './Recording.svelte';
  import Screenshot from './Screenshot.svelte';
  import ScreenText from './ScreenText.svelte';
  import Shelf from './Shelf.svelte';
  import Snippets from './Snippets.svelte';

  const t = translator({
    title: ['Aufnahme und Ablage', 'Capture and shelf'],
    lead: ['Festhalten, was du gleich wieder brauchst.', 'Hold on to what you will need again in a moment.'],
    // Short, so all of them stay in one row in the smallest window. The sections have the full names.
    record: ['Aufnahme', 'Recording'], shot: ['Foto', 'Screenshot'], text: ['Texterkennung', 'Screen text'], clipboard: ['Zwischenablage', 'Clipboard'],
    snippets: ['Textbausteine', 'Snippets'], shelf: ['Ablage', 'Shelf'], messages: ['Nachrichten', 'Messages'],
  });
  const tabs = $derived((['record', 'shot', 'text', 'clipboard', 'snippets', 'shelf', 'messages'] as const).map((id) => ({ id, label: t(id) })));
  const tab = $derived(openTab('capture', tabs));
</script>

<Page title={t('title')} lead={t('lead')}>
  <Tabs page="capture" label={t('title')} {tabs} current={tab} />
  <div class="body">
    {#if tab === 'record'}<Recording />{:else if tab === 'shot'}<Screenshot />{:else if tab === 'text'}<ScreenText />{:else if tab === 'clipboard'}<ClipboardSettings />
    {:else if tab === 'snippets'}<Snippets />{:else if tab === 'shelf'}<Shelf />{:else}<Messages />{/if}
  </div>
</Page>

<style>
  .body { display: grid; grid-template-columns: minmax(0, 1fr); gap: 34px; max-width: 820px; }
</style>
