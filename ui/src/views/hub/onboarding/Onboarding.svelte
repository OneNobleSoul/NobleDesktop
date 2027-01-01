<script lang="ts">
  import { tick } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call } from '$lib/ipc';
  import { app, flushSettings, patch } from '$lib/state/app.svelte';
  import { local, locale, translator } from '$lib/state/i18n.svelte';
  import type { HotkeyAction, Settings } from '$lib/types';
  import MiniDesk from '../mini/MiniDesk.svelte';
  import { library, watchLooks } from '../pages/looks/library.svelte';
  import BackupImport from '../pages/settings/BackupImport.svelte';
  import { hotkeyParts } from '../pages/settings/hotkeys';
  import Choices from '../parts/Choices.svelte';
  import { open } from '../state/hub.svelte';
  import FirstLook from './FirstLook.svelte';
  import Running from './Running.svelte';

  const t = translator({
    step: ['Schritt {n} von 3', 'Step {n} of 3'],
    language: ['Dein Desktop, wie du ihn magst', 'Your desktop, the way you like it'],
    languageText: ['Drei kurze Fragen, dann geht es los. Alles lässt sich später ändern.', 'Three short questions, then you are ready. Everything can be changed later.'],
    look: ['Womit fängst du an?', 'Where do you start?'],
    lookText: ['Ein Look bringt Hintergrund, Farben, Widgets, Dock und Tier zusammen. Die ganze Galerie wartet danach.', 'A look brings wallpaper, colours, widgets, dock and animal together. The whole gallery waits afterwards.'],
    run: ['Was soll laufen?', 'What should run?'],
    runText: ['Die Taskleiste bleibt, wie sie ist. Was du nicht magst, schaltest du hier aus.', 'The taskbar stays as it is. Switch off here what you do not like.'],
    updates: ['Nach Updates suchen', 'Check for updates'],
    updatesHint: ['Fragt einmal am Tag bei GitHub nach, ob es eine neue Version gibt, und installiert nichts von allein.', 'Asks GitHub once a day whether there is a new version, and installs nothing by itself.'],
    tour: ['Oben in der Mitte wohnt die Insel, fahr einfach mit der Maus hin. {quick} öffnet die Schnelleinstellungen, {palette} die Suche.', 'The island lives at the top in the middle, just move the mouse there. {quick} opens the quick settings, {palette} the search.'],
    back: ['Zurück', 'Back'], next: ['Weiter', 'Next'], done: ['Desktop einrichten', 'Set up desktop'],
    backup: ['Ich habe eine Sicherung', 'I have a backup'],
    pick: ['Sprache', 'Language'], auto: ['Wie Windows', 'Same as Windows'], autoText: ['Folgt der Anzeigesprache deines PCs.', 'Follows the display language of your PC.'],
  });

  let step = $state(0);
  let picked = $state('');
  /** Only proposals. They are stored when the user gets to the end. */
  let checkUpdates = $state(true);
  let hideIcons = $state(true);
  let busy = $state(false);
  let isImporting = $state(false);
  let heading = $state<HTMLElement>();
  const look = $derived(library.looks.find((l) => l.id === picked) ?? library.looks[0]);
  const titles = ['language', 'look', 'run'] as const;
  const languages: { value: Settings['language']; label: string; text: string }[] = $derived([
    { value: 'auto', label: t('auto'), text: t('autoText') },
    { value: 'de', label: 'Deutsch', text: 'Alle Texte auf Deutsch.' },
    { value: 'en', label: 'English', text: 'All texts in English.' },
  ]);

  const keys = (action: HotkeyAction) => hotkeyParts(app.settings.hotkeys[action], locale.current).join('+');

  $effect(watchLooks);

  async function go(to: number): Promise<void> {
    step = to;
    await tick();
    heading?.focus();
  }
  async function finish(): Promise<void> {
    busy = true;
    const chosen = look;
    await flushSettings();
    if (chosen) await attempt(() => call('apply_look', { id: chosen.id, keep: [] }));
    patch({ onboarded: true, startup: { checkUpdates }, desktop: { hideIcons } });
    await flushSettings();
    open('looks', { look: chosen?.id });
  }
</script>

<div class="onboarding">
  <div class="card">
    <div class={['side', { last: step === 2 }]}>
      <span>{t('step', { n: step + 1 })}</span>
      <h1 bind:this={heading} tabindex="-1">{t(titles[step]!)}</h1>
      <p>{t(`${titles[step]!}Text`)}</p>
      <div class="body">
        {#if step === 0}<Choices label={t('pick')} value={app.settings.language} options={languages} onchange={(language) => patch({ language })} />
        {:else if step === 1}<FirstLook looks={library.looks} picked={look?.id ?? ''} onpick={(id) => (picked = id)} />
        {:else}<Running bind:hideIcons />{/if}
      </div>
      <!-- Outside of the list, so that it is in sight in every window before it counts. -->
      {#if step === 2}<div class="updates"><Field label={t('updates')} hint={t('updatesHint')}><Toggle checked={checkUpdates} label={t('updates')} onchange={(on) => (checkUpdates = on)} /></Field></div>{/if}
      <footer>
        {#if step}<Button variant="ghost" disabled={busy} onclick={() => void go(step - 1)}>{t('back')}</Button>{/if}
        {#if step < 2}<Button variant="primary" onclick={() => void go(step + 1)}>{t('next')}</Button>
          {#if !step}<button type="button" class="link" onclick={() => (isImporting = true)}>{t('backup')}</button>{/if}
        {:else}<Button variant="primary" disabled={busy} onclick={() => void finish()}>{t('done')}</Button>{/if}
      </footer>
    </div>
    <div class="stage">
      {#if look}
        <div class="screen">{#key look.id}<MiniDesk appearance={look.appearance} live detailed respectModules={step === 2} />{/key}</div>
        <strong>{local(look.name)}</strong>
      {/if}
      {#if step === 2}<p>{t('tour', { quick: keys('quick'), palette: keys('palette') })}</p>{/if}
    </div>
  </div>
</div>

{#if isImporting}<BackupImport onclose={() => (isImporting = false)} />{/if}

<style>
  .onboarding { grid-column: 1 / -1; display: grid; min-height: 0; padding: 0 10px 10px; }
  .card { display: grid; grid-template-columns: minmax(380px, 0.8fr) minmax(0, 1fr); min-height: 0; border-radius: var(--r-sheet); background: var(--sheet); overflow: hidden; }
  .side { display: grid; grid-template-rows: auto auto auto minmax(0, 1fr) auto; gap: 10px; min-height: 0; padding: 44px 20px 32px 48px; }
  .last { grid-template-rows: auto auto auto minmax(0, auto) auto minmax(46px, 1fr); }
  span { color: var(--muted); }
  h1 { font: 740 clamp(30px, 3.4vw, 44px) / 1.08 var(--font-display); letter-spacing: -0.02em; text-wrap: balance; }
  h1:focus { outline: none; }
  p { max-width: 46ch; color: var(--muted); font-size: 16px; text-wrap: pretty; }
  .body { min-height: 0; margin: 14px 0 0 -14px; padding: 4px 14px 26px; overflow-y: auto; mask: linear-gradient(#000 calc(100% - 26px), transparent); }
  .last .body { padding-bottom: 0; mask: none; }
  .updates { margin: -10px 14px 0 0; border-top: 1px solid var(--line); }
  footer { display: flex; align-self: end; gap: 8px; }
  @media (max-height: 750px) {
    .side { padding-block: 24px 20px; }
    .body { margin-top: 0; }
    .last :global(.row) { min-height: 0; padding-block: 5px; }
  }
  footer :global(.ghost) { margin-left: -26px; }
  footer :global(.btn) { height: 46px; padding: 0 26px; font-size: 16px; }
  .link { margin-left: 14px; border: 0; background: none; color: var(--muted); text-decoration: underline; text-underline-offset: 3px; }
  .link:hover { color: var(--text); }
  .stage { display: grid; align-content: center; gap: 16px; min-width: 0; padding: 32px 48px 32px 28px; }
  .screen { border-radius: min(var(--radius), 16px); box-shadow: 0 24px 60px rgb(0 0 0 / 0.35); overflow: hidden; }
  strong { font: 680 20px/1.2 var(--font-display); }
</style>
