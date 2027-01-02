<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { CalendarInfo } from '$lib/types';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Deine Daten bleiben bei dir', 'Your data stays with you'],
    account: ['Kein Konto, keine Statistik, keine Werbung.', 'No account, no statistics, no ads.'],
    local: ['Notizen, Aufgaben, Pinnwände, Arbeitsbereiche, Zwischenablage und Einstellungen liegen als Dateien auf diesem PC.', 'Notes, tasks, boards, workspaces, clipboard and settings are files on this PC.'],
    calendarFiles: ['Kalenderlinks und geladene Termine liegen verschlüsselt auf diesem PC.', 'Calendar links and loaded appointments are stored encrypted on this PC.'],
    titles: ['Der Wächter liest Fenstertitel nur, um Stichwörter zu vergleichen. Er speichert sie nicht.', 'The guard reads window titles only to compare keywords. It does not store them.'],
    screenText: ['Text vom Bildschirm: die Erkennung läuft auf diesem PC. Das Bild wird nicht gespeichert.', 'Text from the screen: recognition runs on this PC. The picture is not stored.'],
    screenshot: ['Bildschirmfotos: bleiben im Arbeitsspeicher, bis du sie speicherst. Was du schwärzt, steht nicht in der Datei. Ein Ordner mit OneDrive kann ältere Fassungen behalten, also schwärze vor dem ersten Speichern.', 'Screenshots: stay in memory until you save them. What you black out is not in the file. A folder with OneDrive may keep older versions, so black out before you save for the first time.'],
    guests: ['Eigene Widgets: NobleDesktop gibt ihnen keinen Zugang zum Internet, zu deinen Dateien und zur Zwischenablage.', 'Custom widgets: NobleDesktop gives them no access to the internet, your files or the clipboard.'],
    backup: ['Sicherungen liegen dort, wo du sie speicherst, und sind nicht verschlüsselt. Kalenderlinks, Zwischenablage und Anmeldungen sind nie dabei.', 'Backups are where you save them, and they are not encrypted. Calendar links, clipboard and sign-ins are never included.'],
    report: ['Problembericht: wird nur auf diesem PC erstellt. Du entscheidest, ob du ihn weitergibst.', 'Problem report: is made on this PC only. You decide whether to share it.'],
    net: ['Diese Verbindungen gibt es', 'These are the connections'],
    weatherOn: ['Wetter: dein Ort geht auf einen Kilometer gerundet an Open-Meteo. Gerade eingeschaltet.', 'Weather: your place goes to Open-Meteo, rounded to one kilometre. Currently switched on.'],
    weatherOff: ['Wetter: gerade ausgeschaltet, es wird nichts geladen.', 'Weather: currently switched off, nothing is loaded.'],
    place: ['Ortssuche: das Wort, nach dem du suchst, geht an Open-Meteo.', 'Place search: the word you search for goes to Open-Meteo.'],
    updatesOn: ['Updates: etwa einmal am Tag eine Anfrage an GitHub, und wenn du selbst suchst oder installierst. GitHub sieht dabei deine IP-Adresse. Gerade eingeschaltet.', 'Updates: about once a day a request to GitHub, and when you check or install yourself. GitHub sees your IP address. Currently switched on.'],
    updatesOff: ['Updates: gerade ausgeschaltet. GitHub wird nur gefragt, wenn du selbst suchst oder installierst.', 'Updates: currently switched off. GitHub is only asked when you check or install yourself.'],
    calendarOn: ['Kalender: etwa alle 30 Minuten eine Anfrage an {hosts}. Dort sieht man deine IP-Adresse und den Link.', 'Calendars: about every 30 minutes a request to {hosts}. They see your IP address and the link.'],
    calendarNone: ['Kalender: kein Link eingetragen, es wird nichts geladen.', 'Calendars: no link added, nothing is loaded.'],
    calendarOff: ['Kalender: gerade ausgeschaltet, es wird nichts geladen.', 'Calendars: currently switched off, nothing is loaded.'],
    calendarAny: ['Kalender: geladen werden nur die Links, die du selbst einträgst.', 'Calendars: only the links you add yourself are loaded.'],
    messages: ['Nachrichtendienste: nur die Webseiten, die du selbst öffnest. Dort gelten deren Regeln.', 'Message services: only the websites you open yourself. Their rules apply there.'],
    lyricsOn: ['Songtexte: Titel, Interpret, Album und Länge der Lieder gehen an lrclib.net. Gerade eingeschaltet.', 'Lyrics: title, artist, album and length of the songs go to lrclib.net. Currently switched on.'],
    lyricsOff: ['Songtexte: gerade ausgeschaltet, es wird nichts gesendet.', 'Lyrics: currently switched off, nothing is sent.'],
    web: ['Bilder aus dem Netz und Downloads: nur die Seiten, die du selbst öffnest oder einfügst.', 'Pictures from the web and downloads: only the pages you open or paste yourself.'],
    links: ['Links öffnen sich in deinem Browser, wenn du sie anklickst oder einen Arbeitsbereich mit ihnen startest.', 'Links open in your browser when you click them or start a workspace that contains them.'],
    where: ['Speicherort', 'Location'], show: ['Ordner zeigen', 'Show folder'],
  });
  const facts = $derived((['account', 'local', 'calendarFiles', 'titles', 'screenText', 'screenshot', 'guests', 'backup', 'report'] as const).map((id) => t(id)));

  /** Null until they are known. */
  let calendars = $state.raw<CalendarInfo[] | null>(null);
  $effect(() => live('calendars', () => call('calendar_list'), (list) => (calendars = list)));
  const calendarText = $derived.by(() => {
    if (!enabled('calendar')) return t('calendarOff');
    if (!calendars) return t('calendarAny');
    // One that is not shown is loaded as well.
    const hosts = new Set(calendars.filter((c) => c.kind === 'link').map((c) => c.place));
    return hosts.size ? t('calendarOn', { hosts: [...hosts].join(', ') }) : t('calendarNone');
  });
  const connections = $derived([
    t(app.settings.weather.enabled ? 'weatherOn' : 'weatherOff'), t('place'), t(enabled('lyrics') ? 'lyricsOn' : 'lyricsOff'), t(app.settings.startup.checkUpdates ? 'updatesOn' : 'updatesOff'),
    calendarText, t('messages'), t('web'), t('links'),
  ]);
</script>

<Section title={t('title')} id="privacy"><ul>{#each facts as fact (fact)}<li>{fact}</li>{/each}</ul></Section>
<Section title={t('net')}><ul>{#each connections as fact (fact)}<li>{fact}</li>{/each}</ul></Section>
<Section title={t('where')}>
  <div>
    <code class="selectable">{app.env.dataDir}</code>
    <Button onclick={() => void attempt(() => call('reveal_path', { path: app.env.dataDir }))}><FolderOpen />{t('show')}</Button>
  </div>
</Section>

<style>
  ul { display: grid; gap: 10px; margin: 0; padding: 0 0 0 18px; }
  li { max-width: 66ch; padding-left: 4px; font-size: 15px; }
  li::marker { color: var(--accent); }
  div { display: flex; align-items: center; gap: 16px; }
  code { font: 14px/1.5 'JetBrains Mono Variable', monospace; color: var(--muted); overflow-wrap: anywhere; }
</style>
