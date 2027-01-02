<script lang="ts">
  import FileIcon from '@lucide/svelte/icons/file';
  import Folder from '@lucide/svelte/icons/folder';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Inbox from '@lucide/svelte/icons/inbox';
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call, items } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { formatBytes, translator } from '$lib/state/i18n.svelte';
  import { useShelf } from '$lib/widgets/data/sources';
  import Empty from '../../parts/Empty.svelte';
  import { focusNext } from '../../parts/focusRow.svelte';
  import Keys from '../../parts/Keys.svelte';
  import Section from '../../parts/Section.svelte';
  import { pickFile } from '../../util/files';

  const t = translator({
    title: ['Dateien griffbereit', 'Files at hand'], hint: ['Die Ablage merkt sich nur, wo eine Datei liegt. Sie kopiert und verschiebt nichts.', 'The shelf only remembers where a file is. It copies and moves nothing.'],
    on: ['Dateiablage verwenden', 'Use the file shelf'], show: ['Ablage öffnen', 'Open shelf'], open: ['Öffnen', 'Open'],
    add: ['Datei ablegen', 'Add file'],
    empty: ['Die Ablage ist leer', 'The shelf is empty'], emptyText: ['Zieh Dateien auf die Ablage und später von dort in jedes andere Programm.', 'Drag files onto the shelf and later from there into any other program.'],
    reveal: ['{name} im Explorer zeigen', 'Show {name} in Explorer'], remove: ['{name} aus der Ablage nehmen', 'Take {name} off the shelf'],
    missing: ['Datei nicht mehr da', 'File is gone'], folder: ['Ordner', 'Folder'],
    failed: ['Die Ablage lässt sich nicht laden: {error}', 'The shelf cannot be loaded: {error}'],
  });

  const shelf = useShelf();
  async function add(): Promise<void> {
    const path = await pickFile('any');
    if (path) await attempt(() => call('shelf_add', { paths: [path] }));
  }
  let rows = $state<HTMLElement>();
  const leave = focusNext(() => rows, () => shelf.value.map(({ id }) => id));
  function remove(id: string): void {
    leave(id);
    void attempt(() => items('shelf').remove(id));
  }
</script>

<Section title={t('title')} hint={t('hint')} id="shelf">
  {#snippet aside()}<Button onclick={() => void add()}><Plus />{t('add')}</Button>{/snippet}
  {#if shelf.status === 'error'}
    <p role="alert">{t('failed', { error: shelf.error })}</p>
  {:else if shelf.value.length}
    <ul bind:this={rows}>
      {#each shelf.value as item (item.id)}
        <li class={{ gone: !item.exists }}>
          {#if item.isDir}<Folder />{:else}<FileIcon />{/if}
          <span><strong>{item.name}</strong><small>{!item.exists ? t('missing') : item.isDir ? t('folder') : formatBytes(item.size)}</small></span>
          {#if item.exists}<IconButton label={t('reveal', { name: item.name })} onclick={() => void attempt(() => call('shelf_reveal', { id: item.id }))}><FolderOpen /></IconButton>{/if}
          <IconButton label={t('remove', { name: item.name })} onclick={() => remove(item.id)}><X /></IconButton>
        </li>
      {/each}
    </ul>
  {:else if shelf.status === 'ready'}
    <Empty icon={Inbox} title={t('empty')} text={t('emptyText')} />
  {/if}
  <div>
    <Field label={t('show')}>
      {#if app.settings.hotkeys.shelf}<Keys keys={app.settings.hotkeys.shelf} />{/if}
      <Button size="sm" onclick={() => void attempt(() => call('flyout_toggle', { id: 'shelf' }))}>{t('open')}</Button>
    </Field>
    <Field label={t('on')}><Toggle checked={app.settings.modules.shelf} label={t('on')} onchange={(on) => patch({ modules: { shelf: on } })} /></Field>
  </div>
</Section>

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 8px; min-height: 54px; }
  li + li { border-top: 1px solid var(--line); }
  li > :global(svg) { flex: none; width: 20px; height: 20px; margin-right: 8px; color: var(--accent); stroke-width: 1.8; }
  span { display: grid; flex: 1; min-width: 0; }
  strong { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  small, p { color: var(--muted); }
  .gone strong { color: var(--muted); text-decoration: line-through; }
</style>
