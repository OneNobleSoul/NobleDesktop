<script lang="ts">
  // Either the list of boards or one of them. The open one is remembered like a tab.
  import Shapes from '@lucide/svelte/icons/shapes';
  import Button from '$lib/components/Button.svelte';
  import { translated } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import Empty from '../../parts/Empty.svelte';
  import { hub } from '../../state/hub.svelte';
  import { closed } from './openboard.svelte';
  import Editor from './Editor.svelte';
  import Overview from './Overview.svelte';

  const t = translator({
    failed: ['Diese Pinnwand lässt sich nicht öffnen', 'This board cannot be opened'],
    back: ['Alle Pinnwände', 'All boards'],
  });
  const open = (id: string) => (hub.tabs.board = id);
  /** The board may still be on its way to the disk from the last time. */
  const load = (id: string) => closed().then(() => call('board_load', { id }));
  const reason = (e: unknown) => {
    const message = e instanceof Error ? e.message : String(e);
    return translated(message) ?? message;
  };
</script>

{#if hub.tabs.board && enabled('board')}
  {#key hub.tabs.board}
    {#await load(hub.tabs.board) then doc}
      <Editor {doc} onleave={() => open('')} />
    {:catch e}
      <Empty icon={Shapes} title={t('failed')} text={reason(e)}><Button variant="primary" onclick={() => open('')}>{t('back')}</Button></Empty>
    {/await}
  {/key}
{:else}
  <Overview onopen={open} />
{/if}
