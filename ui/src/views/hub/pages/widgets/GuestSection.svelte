<script lang="ts">
  // Own widgets from files: open one or a folder that is being tested, also by dropping it on the page,
  // and reload, share or remove the installed ones.
  import FilePlus from '@lucide/svelte/icons/file-plus';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Puzzle from '@lucide/svelte/icons/puzzle';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt, translated } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { GuestOffer, GuestWidget } from '$lib/types';
  import { guests, watchGuests } from '$lib/widgets/guests.svelte';
  import { currentWidgets, saveWidgets } from '$lib/widgets/save.svelte';
  import Confirm from '../../parts/Confirm.svelte';
  import Empty from '../../parts/Empty.svelte';
  import Section from '../../parts/Section.svelte';
  import InstallGuest from './InstallGuest.svelte';

  const t = translator({
    title: ['Eigene Widgets', 'Custom widgets'],
    hint: ['Von dir oder von anderen gemacht, aus einer Datei mit der Endung .noblewidget.', 'Made by you or by others, from a file ending in .noblewidget.'],
    file: ['Datei öffnen', 'Open file'], folder: ['Ordner testen', 'Test a folder'],
    none: ['Noch keine', 'None yet'], noneText: ['Öffne eine Datei mit der Endung .noblewidget.', 'Open a .noblewidget file.'],
    by: ['von {author}, Version {version}', 'by {author}, version {version}'], version: ['Version {version}', 'Version {version}'],
    broken: ['Diese Datei ist beschädigt: {reason}', 'This file is damaged: {reason}'],
    remove: ['Entfernen', 'Remove'], removeOne: ['{name} entfernen', 'Remove {name}'], removeTitle: ['„{name}“ entfernen?', 'Remove “{name}”?'],
    removeText: ['Auch vom Desktop und mit allem, was es gespeichert hat.', 'Also from the desktop, with everything it has stored.'],
  });

  let offer = $state.raw<GuestOffer | null>(null);
  let removing = $state.raw<GuestWidget | null>(null);

  $effect(watchGuests);

  const about = ({ broken, author, version }: GuestWidget) => (broken ? t('broken', { reason: translated(broken) ?? broken }) : t(author ? 'by' : 'version', { author, version }));

  async function open(folder: boolean): Promise<void> {
    offer = (await attempt(() => call('open_guest', { folder }))) ?? null;
  }
  async function remove({ id, kind }: GuestWidget): Promise<void> {
    await call('remove_guest', { id });
    saveWidgets(currentWidgets().filter((w) => w.kind !== kind));
  }
</script>

<Section title={t('title')} hint={t('hint')} id="own-widgets">
  <div class="actions">
    <Button onclick={() => void open(false)}><FilePlus />{t('file')}</Button>
    <Button variant="ghost" onclick={() => void open(true)}><FolderOpen />{t('folder')}</Button>
  </div>
  {#if guests.widgets.length}
    <div>
      {#each guests.widgets as guest (guest.id)}
        <Field label={local(guest.name)} hint={about(guest)}>
          <IconButton label={t('removeOne', { name: local(guest.name) })} onclick={() => (removing = guest)}><X /></IconButton>
        </Field>
      {/each}
    </div>
  {:else}
    <Empty icon={Puzzle} title={t('none')} text={t('noneText')} />
  {/if}
</Section>

{#if offer}<InstallGuest {offer} onclose={() => (offer = null)} />{/if}
{#if removing}
  {const guest = $derived(removing)}
  <Confirm title={t('removeTitle', { name: local(guest.name) })} text={t('removeText')} confirm={t('remove')} danger onconfirm={() => void attempt(() => remove(guest))} onclose={() => (removing = null)} />
{/if}

<style>
  .actions { display: flex; gap: 8px; }
</style>
