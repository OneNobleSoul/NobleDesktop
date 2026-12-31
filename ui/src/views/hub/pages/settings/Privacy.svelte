<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Deine Daten bleiben bei dir', 'Your data stays with you'],
    account: ['Kein Konto, keine Statistik, keine Werbung.', 'No account, no statistics, no ads.'],
    local: ['Notizen, Aufgaben, Pinnwände, Zwischenablage und Einstellungen liegen als Dateien auf diesem PC.', 'Notes, tasks, boards, clipboard and settings are files on this PC.'],
    titles: ['Der Wächter liest Fenstertitel nur, um Stichwörter zu vergleichen. Er speichert sie nicht.', 'The guard reads window titles only to compare keywords. It does not store them.'],
    net: ['Diese Verbindungen gibt es', 'These are the connections'],
    weatherOn: ['Wetter: dein Ort geht auf einen Kilometer gerundet an Open-Meteo. Gerade eingeschaltet.', 'Weather: your place goes to Open-Meteo, rounded to one kilometre. Currently switched on.'],
    weatherOff: ['Wetter: gerade ausgeschaltet, es wird nichts geladen.', 'Weather: currently switched off, nothing is loaded.'],
    place: ['Ortssuche: das Wort, nach dem du suchst, geht an Open-Meteo.', 'Place search: the word you search for goes to Open-Meteo.'],
    messages: ['Nachrichtendienste: nur die Webseiten, die du selbst öffnest. Dort gelten deren Regeln.', 'Message services: only the websites you open yourself. Their rules apply there.'],
    lyricsOn: ['Songtexte: Titel, Interpret, Album und Länge der Lieder gehen an lrclib.net. Gerade eingeschaltet.', 'Lyrics: title, artist, album and length of the songs go to lrclib.net. Currently switched on.'],
    lyricsOff: ['Songtexte: gerade ausgeschaltet, es wird nichts gesendet.', 'Lyrics: currently switched off, nothing is sent.'],
    web: ['Bilder aus dem Netz und Downloads: nur die Seiten, die du selbst öffnest oder einfügst.', 'Pictures from the web and downloads: only the pages you open or paste yourself.'],
    links: ['Links öffnen sich in deinem Browser, wenn du sie anklickst.', 'Links open in your browser when you click them.'],
    where: ['Speicherort', 'Location'], show: ['Ordner zeigen', 'Show folder'],
  });
  const facts = $derived([t('account'), t('local'), t('titles')]);
  const connections = $derived([t(app.settings.weather.enabled ? 'weatherOn' : 'weatherOff'), t('place'), t(enabled('lyrics') ? 'lyricsOn' : 'lyricsOff'), t('messages'), t('web'), t('links')]);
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
