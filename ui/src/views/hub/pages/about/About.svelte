<script lang="ts">
  import BookOpen from '@lucide/svelte/icons/book-open';
  import Bug from '@lucide/svelte/icons/bug';
  import Code from '@lucide/svelte/icons/code';
  import Button from '$lib/components/Button.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { REPO } from '$lib/repo';
  import { app } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import ReportDialog from '../../parts/ReportDialog.svelte';
  import Section from '../../parts/Section.svelte';
  import { hub } from '../../state/hub.svelte';
  import Updates from './Updates.svelte';

  const t = translator({
    version: ['Version {v}', 'Version {v}'],
    lead: ['Komplette Looks für deinen Windows-Desktop, ein Begleiter und kleine Werkzeuge für jeden Tag. Von OneNobleSoul, quelloffen und kostenlos.', 'Complete looks for your Windows desktop, a companion and small tools for every day. By OneNobleSoul, open source and free.'],
    code: ['Quellcode', 'Source code'], docs: ['Dokumentation', 'Documentation'], bug: ['Problem melden', 'Report a problem'],
    licence: ['Lizenz', 'Licence'],
    licenceText: ['NobleDesktop steht unter der MIT-Lizenz. Du darfst es benutzen, ändern und weitergeben, auch kommerziell, solange der Lizenztext dabeibleibt.', 'NobleDesktop is released under the MIT licence. You may use, change and share it, also commercially, as long as the licence text stays with it.'],
    ai: ['Dokumentation aus KI', 'Documentation by AI'],
    aiText: ['Anleitungen und Wiki wurden mit KI (Claude) geschrieben, um Arbeit zu sparen, und werden noch überarbeitet. Wenn etwas nicht stimmt, freue ich mich über einen Hinweis im Repository.', 'The guides and the wiki were written with AI (Claude) to save work and are still being revised. If something is wrong, a note in the repository is welcome.'],
    art: ['Was drinsteckt', 'What is inside'],
    artText: ['Hintergründe, Tiere und Mauszeiger sind im Code gezeichnet, ohne fremde Bilder. Gebaut mit Tauri und Svelte, Symbole von Lucide (ISC). Schriften unter der SIL Open Font License: Hanken Grotesk, Bricolage Grotesque, Nunito, Fraunces, JetBrains Mono und Pixelify Sans. Wetterdaten von Open-Meteo (CC BY 4.0).', 'Wallpapers, animals and pointers are drawn in code, without artwork by others. Built with Tauri and Svelte, icons by Lucide (ISC). Fonts under the SIL Open Font License: Hanken Grotesk, Bricolage Grotesque, Nunito, Fraunces, JetBrains Mono and Pixelify Sans. Weather data by Open-Meteo (CC BY 4.0).'],
    system: ['Windows-Build {build}', 'Windows build {build}'],
  });
  let reporting = $state(false);
  $effect(() => {
    // Chosen in the quick search.
    if (hub.tabs.about !== 'report') return;
    delete hub.tabs.about;
    reporting = true;
  });
  const visit = (url: string) => void attempt(() => call('open_url', { url }));
</script>

<div class="about">
  <header>
    <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3 16V4l14 12V4" /></svg>
    <h1 tabindex="-1">NobleDesktop</h1>
    <span class="selectable">{t('version', { v: app.env.version })}{#if app.env.osBuild}, {t('system', { build: app.env.osBuild })}{/if}</span>
    <p>{t('lead')}</p>
    <div>
      <Button variant="primary" onclick={() => visit(REPO)}><Code />{t('code')}</Button>
      <Button onclick={() => visit(`${REPO}/wiki`)}><BookOpen />{t('docs')}</Button>
      <Button onclick={() => (reporting = true)}><Bug />{t('bug')}</Button>
    </div>
  </header>
  <Updates />
  <div class="texts">
    <Section title={t('licence')} id="licence"><p>{t('licenceText')}</p></Section>
    <Section title={t('ai')} id="ai"><p>{t('aiText')}</p></Section>
    <Section title={t('art')} id="credits"><p>{t('artText')}</p></Section>
  </div>
</div>

{#if reporting}<ReportDialog onclose={() => (reporting = false)} />{/if}

<style>
  .about { display: grid; align-content: start; gap: 56px; max-width: 1080px; margin: 0 auto; padding: 64px 40px 48px; }
  header { display: grid; justify-items: start; gap: 10px; }
  header svg { width: 58px; margin: 0 0 14px -4px; fill: none; stroke: var(--accent); stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; }
  h1 { font: 760 clamp(44px, 7cqi, 76px) / 1 var(--font-display); letter-spacing: -0.03em; outline: none; }
  span { color: var(--muted); font-variant-numeric: tabular-nums; }
  header p { max-width: 54ch; margin: 10px 0 14px; font-size: 18px; line-height: 1.5; text-wrap: pretty; }
  header div { display: flex; flex-wrap: wrap; gap: 8px; }
  .texts { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 36px 48px; align-items: start; }
  .texts p { color: var(--muted); text-wrap: pretty; }
</style>
