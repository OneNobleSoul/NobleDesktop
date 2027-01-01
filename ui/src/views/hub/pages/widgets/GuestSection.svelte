<script lang="ts">
  // Own widgets from files: open one or a folder that is being tested, also by dropping it on the page,
  // and reload, share or remove the installed ones.
  import BookOpen from '@lucide/svelte/icons/book-open';
  import FilePlus from '@lucide/svelte/icons/file-plus';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Puzzle from '@lucide/svelte/icons/puzzle';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import Share2 from '@lucide/svelte/icons/share-2';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt, toast, translated } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { REPO } from '$lib/repo';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { onFileDrop } from '$lib/tools/fileDrop';
  import type { GuestOffer, GuestWidget } from '$lib/types';
  import GuestCard from '$lib/widgets/guest/GuestCard.svelte';
  import { guests } from '$lib/widgets/guests.svelte';
  import type { WidgetDef } from '$lib/widgets/registry';
  import { currentWidgets, saveWidgets } from '$lib/widgets/save.svelte';
  import Confirm from '../../parts/Confirm.svelte';
  import Empty from '../../parts/Empty.svelte';
  import Section from '../../parts/Section.svelte';
  import InstallGuest from './InstallGuest.svelte';

  interface Props { onadd: (def: WidgetDef) => void }
  let { onadd }: Props = $props();

  const t = translator({
    title: ['Eigene Widgets', 'Custom widgets'],
    hint: ['Von dir oder von anderen gemacht, aus einer Datei mit der Endung .noblewidget.', 'Made by you or by others, from a file ending in .noblewidget.'],
    file: ['Datei öffnen', 'Open file'], folder: ['Ordner testen', 'Test a folder'], guide: ['Selbst bauen', 'Make your own'], drop: ['Loslassen zum Hinzufügen', 'Drop to add'],
    none: ['Noch keine', 'None yet'], noneText: ['Öffne eine Datei mit der Endung .noblewidget oder zieh sie hierher.', 'Open a .noblewidget file or drag it here.'],
    old: ['Hier laufen sie noch nicht. Sie brauchen WebView2 152 oder neuer, auf diesem PC ist {version}. Windows aktualisiert es normalerweise von selbst.', 'They do not run here yet. They need WebView2 152 or newer, this PC has {version}. Windows usually updates it by itself.'],
    unknown: ['Hier laufen sie nicht. Sie brauchen Windows mit WebView2 152 oder neuer.', 'They do not run here. They need Windows with WebView2 152 or newer.'],
    by: ['von {author}, Version {version}', 'by {author}, version {version}'], version: ['Version {version}', 'Version {version}'], test: ['Test', 'Test'],
    broken: ['Diese Datei ist beschädigt: {reason}', 'This file is damaged: {reason}'],
    reload: ['Neu laden', 'Reload'], reloaded: ['{name} ist neu geladen', '{name} is reloaded'],
    share: ['Weitergeben', 'Share'], shared: ['Gespeichert unter {path}', 'Saved to {path}'], show: ['Im Explorer zeigen', 'Show in Explorer'],
    remove: ['Entfernen', 'Remove'], removeTitle: ['„{name}“ entfernen?', 'Remove “{name}”?'],
    removeText: ['Auch vom Desktop und mit allem, was es gespeichert hat.', 'Also from the desktop, with everything it has stored.'],
  });

  let offer = $state.raw<GuestOffer | null>(null);
  let removing = $state.raw<GuestWidget | null>(null);
  let isDropping = $state(false);
  /** One at a time: another dialog or a second click would only get in the way. */
  let isBusy = $state(false);
  /** Dropped together with others. Each one gets its own question, until the user cancels one. */
  let waiting = $state.raw<string[]>([]);

  const about = ({ broken, author, version }: GuestWidget) => (broken ? t('broken', { reason: translated(broken) ?? broken }) : t(author ? 'by' : 'version', { author, version }));

  async function once<T>(work: () => Promise<T>): Promise<T | undefined> {
    if (isBusy) return undefined;
    isBusy = true;
    const result = await attempt(work);
    isBusy = false;
    return result;
  }
  const open = (from: { path?: string; folder?: boolean }) => once(async () => (offer = await call('open_guest', from)));
  function drop(paths: string[]): void {
    const files = paths.filter((path) => path.toLowerCase().endsWith('.noblewidget'));
    // One of the others is enough, either it is a folder or there is a message why it does not work.
    waiting = [...waiting, ...(files.length ? files : paths.slice(0, 1))];
  }
  $effect(() => onFileDrop({ hover: (over) => (isDropping = over), drop }));
  $effect(() => {
    const [path, ...rest] = waiting;
    if (path === undefined || offer || removing || isBusy) return;
    waiting = rest;
    void open({ path });
  });

  async function reload({ id, name }: GuestWidget): Promise<void> {
    if (await once(() => call('reload_guest', { id }))) toast(t('reloaded', { name: local(name) }));
  }
  async function share({ id }: GuestWidget): Promise<void> {
    const path = await once(() => call('export_guest', { id }));
    if (path) toast(t('shared', { path }), { action: { label: t('show'), run: () => void attempt(() => call('reveal_path', { path })) } });
  }
  async function remove({ id, kind }: GuestWidget): Promise<void> {
    await call('remove_guest', { id });
    saveWidgets(currentWidgets().filter((w) => w.kind !== kind));
  }
</script>

<Section title={t('title')} hint={t('hint')} id="own-widgets">
  <div class="actions">
    <Button disabled={isBusy} onclick={() => void open({ folder: false })}><FilePlus />{t('file')}</Button>
    <Button variant="ghost" disabled={isBusy} onclick={() => void open({ folder: true })}><FolderOpen />{t('folder')}</Button>
    <Button variant="ghost" onclick={() => void attempt(() => call('open_url', { url: `${REPO}/wiki/Eigene-Widgets` }))}><BookOpen />{t('guide')}</Button>
  </div>
  {#if guests.known && !guests.supported}<p>{t(guests.webview ? 'old' : 'unknown', { version: guests.webview })}</p>{/if}
  {#if guests.widgets.length}
    <ul>
      {#each guests.widgets as guest (guest.id)}
        {const name = $derived(local(guest.name))}
        <li>
          <span class="picture">{#if guest.broken}<Puzzle />{:else}<GuestCard {guest} />{/if}</span>
          <div class="text">
            <strong>{name}{#if guest.linked}<i>{t('test')}</i>{/if}</strong>
            <small>{about(guest)}</small>
          </div>
          {#if guest.linked}<IconButton label="{name}: {t('reload')}" disabled={isBusy} onclick={() => void reload(guest)}><RotateCw /></IconButton>{/if}
          {#if !guest.broken}<IconButton label="{name}: {t('share')}" disabled={isBusy} onclick={() => void share(guest)}><Share2 /></IconButton>{/if}
          <IconButton label="{name}: {t('remove')}" disabled={isBusy} onclick={() => (removing = guest)}><Trash2 /></IconButton>
        </li>
      {/each}
    </ul>
  {:else if guests.known}
    <Empty icon={Puzzle} title={t('none')} text={t('noneText')} />
  {/if}
</Section>

{#if isDropping}<div class="drop"><strong>{t('drop')}</strong></div>{/if}
{#if offer}<InstallGuest {offer} {onadd} oncancel={() => (waiting = [])} onclose={() => (offer = null)} />{/if}
{#if removing}
  {const guest = $derived(removing)}
  <Confirm title={t('removeTitle', { name: local(guest.name) })} text={t('removeText')} confirm={t('remove')} danger onconfirm={() => void once(() => remove(guest))} onclose={() => (removing = null)} />
{/if}

<style>
  .actions { display: flex; flex-wrap: wrap; gap: 8px; }
  p { max-width: 64ch; padding: 12px 16px; border-radius: 12px; background: var(--hover); color: var(--muted); text-wrap: pretty; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 4px; min-height: 72px; padding: 8px 0; }
  li + li { border-top: 1px solid var(--line); }
  .picture { flex: none; display: grid; place-items: center; width: 56px; height: 56px; margin-right: 14px; border-radius: 12px; background: rgb(var(--bg-rgb) / 0.55); overflow: hidden; container-type: size; }
  .picture > :global(svg) { width: 24px; height: 24px; color: var(--muted); }
  .text { flex: 1; display: grid; gap: 2px; min-width: 0; margin-right: 12px; overflow-wrap: anywhere; }
  .text strong { font-weight: 600; }
  i { display: inline-block; margin-left: 8px; padding: 1px 8px; border-radius: 9px; background: rgb(var(--accent-rgb) / 0.16); color: var(--accent); font-style: normal; font-size: 12px; }
  small { color: var(--muted); font-size: 13px; }
  .drop { position: fixed; z-index: 40; inset: 10px; display: grid; place-items: center; border: 2px dashed var(--accent); border-radius: var(--r-tile); background: rgb(var(--bg-rgb) / 0.6); pointer-events: none; }
  .drop strong { padding: 14px 26px; border-radius: 14px; background: var(--surface); font: 650 20px/1.3 var(--font-display); box-shadow: 0 0 0 1px var(--line); }
</style>
