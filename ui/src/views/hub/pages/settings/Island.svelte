<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled, flushSettings, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { NotificationState, Settings } from '$lib/types';
  import Note from '../../parts/Note.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Insel', 'Island'],
    hint: ['Fahr mit der Maus in die Mitte des oberen Bildschirmrands, dann geht sie auf. Geschlossen zeigt sie nur, was gerade läuft.', 'Move the mouse to the middle of the top screen edge and it opens. Closed, it only shows what is going on right now.'],
    show: ['Insel zeigen', 'Show the island'],
    hover: ['Ohne Klick öffnen', 'Open without a click'], hoverHint: ['Der Zeiger muss nur kurz am oberen Rand ruhen. Ausgeschaltet öffnest du die Insel mit einem Klick.', 'The pointer only has to rest at the top edge for a moment. Switched off, you open the island with a click.'],
    announce: ['Neues ankündigen', 'Announce news'], announceHint: ['Nachrichten, Erinnerungen und Benachrichtigungen stehen fünf Sekunden in der Insel. Ein Klick öffnet sie.', 'Messages, reminders and notifications stay in the island for five seconds. A click opens them.'],
    quiet: ['Bei maximierten Fenstern klein bleiben', 'Stay small above maximized windows'], quietHint: ['Dann bleibt nur eine dünne Linie, und du erreichst Tabs und Titelleiste.', 'Only a thin line remains, so you reach tabs and title bar.'],
    lyrics: ['Songtexte', 'Lyrics'], lyricsHint: ['Die Insel zeigt die Zeile, die gerade gesungen wird.', 'The island shows the line that is being sung.'],
    load: ['Songtexte laden', 'Load lyrics'], loadHint: ['Schickt Titel, Interpret, Album und Länge der Lieder, die du hörst, an lrclib.net. Ausgeschaltet wird nichts gesendet.', 'Sends title, artist, album and length of the songs you play to lrclib.net. Switched off, nothing is sent.'],
    notifications: ['Benachrichtigungen von Windows', 'Notifications of Windows'], notificationsHint: ['Was andere Programme melden, erscheint auch in der Insel und in den Schnelleinstellungen. Es bleibt auf diesem PC.', 'What other programs report also shows up in the island and in quick settings. It stays on this PC.'],
    read: ['Benachrichtigungen lesen', 'Read notifications'], readHint: ['Das geht nur, wenn Windows es NobleDesktop erlaubt.', 'This only works if Windows allows NobleDesktop to do it.'],
    denied: ['Windows gibt die Benachrichtigungen nicht frei. Öffne die Windows-Einstellungen und erlaube NobleDesktop dort den Zugriff.', 'Windows does not share the notifications. Open Windows settings and allow NobleDesktop access there.'],
    unknown: ['NobleDesktop darf die Benachrichtigungen noch nicht lesen.', 'NobleDesktop may not read the notifications yet.'],
    unsupported: ['Diese Windows-Version gibt Benachrichtigungen nicht an andere Programme weiter.', 'This version of Windows does not share notifications with other programs.'],
    open: ['Windows-Einstellungen öffnen', 'Open Windows settings'], ask: ['Zugriff erlauben', 'Allow access'],
  });

  const island = $derived(app.settings.island);
  const set = (change: Partial<Settings['island']>) => patch({ island: change });

  let access = $state<NotificationState['access']>();
  let asking = $state(false);
  /** Windows has no question for some programs and stays undecided. Then its settings are the only way. */
  let asked = $state(false);
  $effect(() => {
    if (enabled('notifications') && !asking) return live('notifications', () => call('notifications_state'), (state) => (access = state.access));
    access = undefined;
  });
  async function request(): Promise<void> {
    asking = true;
    await attempt(async () => {
      // Nothing is read before the switch is saved.
      await flushSettings();
      await call('notifications_request');
      asked = true;
    });
    asking = false;
  }
  /** The user may have allowed it in the Windows settings in the meantime. */
  async function recheck(): Promise<void> {
    if (!access || asking) return;
    const state = await call('notifications_state').catch(() => undefined);
    if (state && access) access = state.access;
  }
  function read(on: boolean): void {
    patch({ modules: { notifications: on } });
    if (on) void request();
  }
</script>

<svelte:window onfocus={recheck} />

<Section title={t('title')} hint={t('hint')} id="island">
  <div>
    <Field label={t('show')}><Toggle checked={enabled('island')} label={t('show')} onchange={(on) => patch({ modules: { island: on } })} /></Field>
    {#if enabled('island')}
      <Field label={t('hover')} hint={t('hoverHint')}><Toggle checked={island.hover} label={t('hover')} onchange={(hover) => set({ hover })} /></Field>
      <Field label={t('announce')} hint={t('announceHint')}><Toggle checked={island.announce} label={t('announce')} onchange={(announce) => set({ announce })} /></Field>
      <Field label={t('quiet')} hint={t('quietHint')}><Toggle checked={island.quietWhenCovered} label={t('quiet')} onchange={(quietWhenCovered) => set({ quietWhenCovered })} /></Field>
    {/if}
  </div>
</Section>

<Section title={t('lyrics')} hint={t('lyricsHint')} id="lyrics">
  <Field label={t('load')} hint={t('loadHint')}><Toggle checked={enabled('lyrics')} label={t('load')} onchange={(on) => patch({ modules: { lyrics: on } })} /></Field>
</Section>

<Section title={t('notifications')} hint={t('notificationsHint')} id="notifications">
  <Field label={t('read')} hint={t('readHint')}><Toggle checked={enabled('notifications')} label={t('read')} onchange={read} /></Field>
  {#if access === 'denied' || (access === 'unknown' && asked)}
    <Note tone="warn">{t('denied')}{#snippet action()}<Button onclick={() => void attempt(() => call('open_windows_settings', { page: 'privacyNotifications' }))}>{t('open')}</Button>{/snippet}</Note>
  {:else if access === 'unknown'}
    <Note>{t('unknown')}{#snippet action()}<Button onclick={() => void request()}>{t('ask')}</Button>{/snippet}</Note>
  {:else if access === 'unsupported'}
    <Note tone="warn">{t('unsupported')}</Note>
  {/if}
</Section>
