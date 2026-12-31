<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Video from '@lucide/svelte/icons/video';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call } from '$lib/ipc';
  import { app, flushSettings, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Settings } from '$lib/types';
  import Section from '../../parts/Section.svelte';
  import { pickFile } from '../../util/files';

  const t = translator({
    start: ['Aufnahme vorbereiten', 'Prepare recording'],
    startText: ['Es öffnet sich eine kleine Leiste. Dort wählst du Bildschirm oder Fenster und startest. Aufnahmen bleiben auf deinem PC.', 'A small bar opens. There you choose a screen or window and start. Recordings stay on your PC.'],
    sound: ['Bild und Ton', 'Picture and sound'],
    fps: ['Bilder pro Sekunde', 'Frames per second'], fpsHint: ['60 lohnt sich nur für Spiele und schnelle Bewegung.', '60 is only worth it for games and fast movement.'],
    system: ['Ton vom PC aufnehmen', 'Record sound from the PC'],
    mic: ['Mikrofon aufnehmen', 'Record the microphone'], micHint: ['Windows fragt beim ersten Mal nach.', 'Windows asks the first time.'],
    folder: ['Ordner', 'Folder'], videos: ['Dein Videoordner', 'Your videos folder'], change: ['Ändern', 'Change'], reset: ['Zurücksetzen', 'Reset'],
    off: ['Die Aufnahme ist als Funktion ausgeschaltet.', 'Recording is switched off as a feature.'], on: ['Einschalten', 'Switch on'],
  });

  const r = $derived(app.settings.recorder);
  const set = (recorder: Partial<Settings['recorder']>) => patch({ recorder });
  const active = $derived(app.settings.modules.recorder);

  async function start(): Promise<void> {
    await flushSettings();
    await attempt(() => call('open_recorder'));
  }
  async function folder(): Promise<void> {
    const path = await pickFile('folder');
    if (path) set({ folder: path });
  }
</script>

<div class="start">
  {#if active}
    <Button variant="primary" onclick={() => void start()}><Video />{t('start')}</Button>
    <p>{t('startText')}</p>
  {:else}
    <Button variant="primary" onclick={() => patch({ modules: { recorder: true } })}>{t('on')}</Button>
    <p>{t('off')}</p>
  {/if}
</div>

<Section title={t('sound')} id="recorder">
  <div>
    <Field label={t('fps')} hint={t('fpsHint')}><Segmented label={t('fps')} value={r.fps > 30 ? '60' : '30'} options={[{ value: '30', label: '30' }, { value: '60', label: '60' }]} onchange={(v) => set({ fps: Number(v) })} /></Field>
    <Field label={t('system')}><Toggle checked={r.systemAudio} label={t('system')} onchange={(systemAudio) => set({ systemAudio })} /></Field>
    <Field label={t('mic')} hint={t('micHint')}><Toggle checked={r.microphone} label={t('mic')} onchange={(microphone) => set({ microphone })} /></Field>
    <Field label={t('folder')} hint={r.folder || t('videos')}>
      {#if r.folder}<Button variant="ghost" onclick={() => set({ folder: '' })}>{t('reset')}</Button>{/if}
      <Button onclick={() => void folder()}><FolderOpen />{t('change')}</Button>
    </Field>
  </div>
</Section>

<style>
  .start { display: flex; align-items: center; gap: 24px; }
  .start :global(.btn) { flex: none; height: 48px; padding: 0 24px; font-size: 16px; border-radius: var(--r-tile); }
  p { max-width: 58ch; color: var(--muted); text-wrap: pretty; }
</style>
