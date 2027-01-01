<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';
  import PlacePicker from './PlacePicker.svelte';

  const t = translator({
    language: ['Sprache', 'Language'], auto: ['Wie Windows', 'Same as Windows'],
    startup: ['Start', 'Startup'],
    autostart: ['Mit Windows starten', 'Start with Windows'], autostartHint: ['Nur dann sind dein Look und deine Tastenkürzel nach dem Anmelden sofort da.', 'Only then are your look and hotkeys ready right after signing in.'],
    hidden: ['Dieses Fenster beim Start nicht zeigen', 'Do not show this window at startup'], hiddenHint: ['Du findest es im Infobereich neben der Uhr.', 'You find it in the notification area next to the clock.'],
    updates: ['Nach Updates suchen', 'Check for updates'],
    updatesHint: ['Fragt einmal am Tag bei GitHub nach, ob es eine neue Version gibt, und installiert nichts von allein.', 'Asks GitHub once a day whether there is a new version, and installs nothing by itself.'],
    weather: ['Ort und Wetter', 'Place and weather'], weatherHint: ['Der Ort bestimmt das Wetter und wann das Nachtlicht bei Sonnenuntergang angeht.', 'The place decides the weather and when the night light switches on at sunset.'],
    load: ['Wetter laden', 'Load weather'], loadHint: ['Schickt den Ort auf etwa einen Kilometer gerundet an Open-Meteo. Ohne Wetter bleibt alles auf deinem PC.', 'Sends the place, rounded to about one kilometre, to Open-Meteo. Without weather everything stays on your PC.'],
    unit: ['Einheit', 'Unit'],
  });
  const s = $derived(app.settings);
</script>

<Section id="language">
  <Field label={t('language')}>
    <Segmented label={t('language')} value={s.language} options={[{ value: 'auto', label: t('auto') }, { value: 'de', label: 'Deutsch' }, { value: 'en', label: 'English' }]} onchange={(language) => patch({ language })} />
  </Field>
</Section>

<Section title={t('startup')} id="startup">
  <div>
    <Field label={t('autostart')} hint={t('autostartHint')}><Toggle checked={s.startup.autostart} label={t('autostart')} onchange={(autostart) => patch({ startup: { autostart } })} /></Field>
    <Field label={t('hidden')} hint={t('hiddenHint')}><Toggle checked={s.startup.startHidden} label={t('hidden')} onchange={(startHidden) => patch({ startup: { startHidden } })} /></Field>
    <Field label={t('updates')} hint={t('updatesHint')}><Toggle checked={s.startup.checkUpdates} label={t('updates')} onchange={(checkUpdates) => patch({ startup: { checkUpdates } })} /></Field>
  </div>
</Section>

<Section title={t('weather')} hint={t('weatherHint')} id="weather">
  <PlacePicker />
  <div>
    <Field label={t('load')} hint={t('loadHint')}><Toggle checked={s.weather.enabled} label={t('load')} onchange={(enabled) => patch({ weather: { enabled } })} /></Field>
    <Field label={t('unit')}><Segmented label={t('unit')} value={s.weather.unit} options={[{ value: 'celsius', label: '°C' }, { value: 'fahrenheit', label: '°F' }]} onchange={(unit) => patch({ weather: { unit } })} /></Field>
  </div>
</Section>
