<script lang="ts">
  // Taking a picture of the screen: start it, its hotkey, where it goes and what is on it. Drawing on it happens
  // in a window of its own.
  import Camera from '@lucide/svelte/icons/camera';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import Keys from '../../parts/Keys.svelte';
  import Section from '../../parts/Section.svelte';
  import { pickFile } from '../../util/files';

  const t = translator({
    title: ['Bildschirmfoto', 'Screenshot'],
    hint: [
      'Rahmen ziehen und das Bild gleich bearbeiten: zuschneiden, Pfeile setzen, schwärzen. Gespeichert wird erst, wenn du es sagst.',
      'Drag a frame and edit the picture at once: crop, add arrows, black out. Nothing is saved until you say so.',
    ],
    start: ['Jetzt auswählen', 'Select now'],
    folder: ['Ordner', 'Folder'], pictures: ['Bilder\\NobleDesktop', 'Pictures\\NobleDesktop'], change: ['Ändern', 'Change'], reset: ['Zurücksetzen', 'Reset'],
    own: ['Dock, Insel und Begleiter mit aufs Bild', 'Include dock, island and companion'],
    discreet: ['Im Diskret-Modus fehlen alle Fenster von NobleDesktop auf dem Bild.', 'In discreet mode, all NobleDesktop windows are missing from the picture.'],
  });

  let isDiscreet = $state(false);
  $effect(() => live('discreet', () => call('discreet_state'), ({ status }) => (isDiscreet = status === 'on' || status === 'partly')));

  const keys = $derived(app.settings.hotkeys.screenshot);
  const { folder, keepOwn } = $derived(app.settings.screenshot);

  async function choose(): Promise<void> {
    const path = await pickFile('folder');
    if (path) patch({ screenshot: { folder: path } });
  }
</script>

<Section title={t('title')} hint={t('hint')} id="screenshot">
  <div class="start">
    <Button variant="primary" onclick={() => void attempt(() => call('screenshot'))}><Camera />{t('start')}</Button>
    {#if keys}<Keys {keys} />{/if}
  </div>
  <div>
    <Field label={t('folder')} hint={folder || t('pictures')}>
      {#if folder}<Button variant="ghost" onclick={() => patch({ screenshot: { folder: '' } })}>{t('reset')}</Button>{/if}
      <Button onclick={() => void choose()}><FolderOpen />{t('change')}</Button>
    </Field>
    <Field label={t('own')}><Toggle checked={keepOwn} label={t('own')} onchange={(on) => patch({ screenshot: { keepOwn: on } })} /></Field>
  </div>
  {#if isDiscreet}<p>{t('discreet')}</p>{/if}
</Section>

<style>
  .start { display: flex; align-items: center; gap: 12px; }
  p { max-width: 64ch; color: var(--muted); font-size: 13px; }
</style>
