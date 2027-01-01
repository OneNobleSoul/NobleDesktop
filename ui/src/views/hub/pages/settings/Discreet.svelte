<script lang="ts">
  // Leaving our own windows out of recordings and shared screens: by hand, during calls, a picture of what
  // others see, and what stays visible. Promises nothing beyond that.
  import Eye from '@lucide/svelte/icons/eye';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { DiscreetState, ScreenPicture } from '$lib/types';
  import Note from '../../parts/Note.svelte';
  import Section from '../../parts/Section.svelte';
  import { windowNames } from './discreet';

  const t = translator({
    title: ['Diskret-Modus', 'Discreet mode'],
    hint: ['Nimmt NobleDesktop aus Bildschirmaufnahmen und geteilten Bildschirmen heraus. Wer neben dir sitzt, sieht weiter alles.', 'Leaves NobleDesktop out of recordings and shared screens. Someone next to you still sees everything.'],
    on: ['Diskret-Modus einschalten', 'Switch on discreet mode'],
    byCall: ['An, {app} nutzt das Mikrofon. Schaltest du es aus, bleibt es bis zum Ende dieses Anrufs aus.', 'On, {app} uses the microphone. If you switch it off, it stays off until this call ends.'],
    someApp: ['ein Programm', 'a program'],
    old: ['Der Diskret-Modus braucht Windows 10 ab Version 2004.', 'Discreet mode needs Windows 10 version 2004 or later.'],
    remote: ['Über Remotedesktop geht es nicht. Windows würde die Fenster auch vor dir verbergen.', 'This does not work over Remote Desktop. Windows would hide the windows from you as well.'],
    partly: ['Nicht alles ist ausgeblendet.', 'Not everything is left out.'],
    refused: ['Windows blendet das nicht aus: {names}. Es bleibt verborgen, bis du Diskret ausschaltest.', 'Windows does not leave this out: {names}. It stays hidden until you switch discreet mode off.'],
    unproven: ['Auf deiner Windows-Version klappt das nicht immer. Sieh vorher nach, was andere sehen.', 'On your version of Windows this does not always work. Check what others see before you share.'],
    auto: ['Automatisch im Anruf', 'Automatically during calls'],
    autoHint: ['Schaltet sich ein, sobald ein anderes Programm dein Mikrofon nutzt. Eine Bildschirmfreigabe ohne Mikrofon wird nicht erkannt.', 'Turns on as soon as another program uses your microphone. Sharing your screen without a microphone is not noticed.'],
    preview: ['So sehen es andere', 'What others see'],
    previewHint: ['Macht ein Bildschirmfoto und zeigt es nur hier.', 'Takes a screenshot and shows it only here.'],
    show: ['Ansehen', 'Show'], renew: ['Neu aufnehmen', 'Take again'], close: ['Schließen', 'Close'], taking: ['Einen Moment', 'One moment'],
    picture: ['Dein Bildschirm, wie ihn andere sehen', 'Your screen as others see it'],
    stays: ['Was sichtbar bleibt', 'What stays visible'],
    notices: ['Benachrichtigungen von Windows. Schalte dafür „Nicht stören“ ein.', 'Notifications of Windows. Turn on “Do not disturb” for that.'],
    menus: ['Menüs und Auswahlfenster von Windows, zum Beispiel beim Öffnen einer Datei, für ein Datum oder eine Farbe.', 'Menus and dialogs of Windows, for example when you open a file or pick a date or a colour.'],
    lists: ['Auswahllisten in Nachrichtendiensten sowie Auswahllisten und Hinweise in eigenen Widgets.', 'Lists of choices in message services, and lists and tooltips in custom widgets.'],
    taskbar: ['Die Taskleiste mit den Namen offener Fenster.', 'The taskbar with the names of open windows.'],
    wallpaper: ['Der Hintergrund von NobleDesktop. Er gehört für Windows zum Desktop.', 'The wallpaper of NobleDesktop. To Windows it is part of the desktop.'],
    photo: ['Alles, wenn jemand den Bildschirm fotografiert oder ein Beamer angeschlossen ist.', 'Everything, if someone takes a photo of the screen or a projector is connected.'],
    malware: ['Gegen Schadsoftware auf diesem PC hilft der Modus nicht.', 'The mode does not help against malware on this PC.'],
    failed: ['Der Zustand lässt sich gerade nicht lesen.', 'The state cannot be read right now.'], again: ['Erneut versuchen', 'Try again'],
  });
  /** Since this build a program can leave its windows out. */
  const FIRST_BUILD = 19041;
  const STAYS = ['notices', 'menus', 'lists', 'taskbar', 'wallpaper', 'photo', 'malware'] as const;

  let now = $state.raw<DiscreetState | null>(null);
  let failed = $state(false);
  let attempts = $state(0);
  let busy = $state(false);
  let picture = $state.raw<ScreenPicture | null>(null);
  let taking = $state(false);

  $effect(() => {
    void attempts;
    failed = false;
    const load = () => call('discreet_state').catch((e: unknown) => {
      failed = true;
      throw e;
    });
    return live('discreet', load, (next) => ((now = next), (failed = false)));
  });

  const cannot = $derived(now?.status === 'unsupported');
  const isOn = $derived(now?.status === 'on' || now?.status === 'partly');
  const remark = $derived(now?.reason === 'call' && isOn ? t('byCall', { app: now.app || t('someApp') }) : '');
  const names = $derived(windowNames(now?.hidden ?? []));
  const warning = $derived(
    !now ? ''
    : cannot ? t(app.env.osBuild >= FIRST_BUILD ? 'remote' : 'old')
    : now.status === 'partly' ? (names ? t('refused', { names }) : t('partly'))
    : now.proven ? '' : t('unproven'),
  );

  async function set(on: boolean): Promise<void> {
    busy = true;
    now = (await attempt(() => call('discreet_set', { on }))) ?? now;
    busy = false;
  }
  async function take(): Promise<void> {
    taking = true;
    picture = (await attempt(() => call('discreet_preview'))) ?? picture;
    taking = false;
  }
</script>

<Section title={t('title')} hint={t('hint')} id="discreet">
  {#if failed && !now}
    <Note tone="warn">{t('failed')}{#snippet action()}<Button size="sm" onclick={() => attempts++}>{t('again')}</Button>{/snippet}</Note>
  {:else if warning}
    <Note tone="warn">{warning}</Note>
  {/if}
  <div aria-busy={!now && !failed}>
    <Field label={t('on')} hint={remark}><Toggle checked={isOn} label={t('on')} disabled={!now || busy || (cannot && !isOn)} onchange={(on) => void set(on)} /></Field>
    <Field label={t('auto')} hint={t('autoHint')}><Toggle checked={app.settings.discreet.auto} label={t('auto')} disabled={!now || cannot} onchange={(auto) => patch({ discreet: { auto } })} /></Field>
    <Field label={t('preview')} hint={t('previewHint')}>
      {#if picture}<Button variant="ghost" onclick={() => (picture = null)}>{t('close')}</Button>{/if}
      <Button disabled={taking} onclick={() => void take()}><Eye />{t(taking ? 'taking' : picture ? 'renew' : 'show')}</Button>
    </Field>
  </div>
  {#if picture}<img src={picture.image} width={picture.width} height={picture.height} alt={t('picture')} />{/if}
  <details>
    <summary>{t('stays')}</summary>
    <ul>{#each STAYS as id (id)}<li>{t(id)}</li>{/each}</ul>
  </details>
</Section>

<style>
  img { display: block; width: 100%; height: auto; border: 1px solid var(--line); border-radius: var(--r-tile); }
  details { border-radius: var(--r-tile); background: var(--hover); }
  summary { padding: 11px 16px; border-radius: inherit; font-weight: 600; cursor: pointer; }
  ul { display: grid; gap: 8px; margin: 0; padding: 2px 16px 14px 34px; }
  li { max-width: 66ch; }
  li::marker { color: var(--accent); }
</style>
