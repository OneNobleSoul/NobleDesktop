<!-- stub: P3 -->
<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Zweiter Bildschirm', 'Second screen'],
    lead: [
      'Füllt ein Spiel einen Bildschirm, zeigt ein anderer Uhr, Musik, Mixer, Nachrichten und Spielzeit in groß.',
      'While a game fills one screen, another one shows clock, music, mixer, messages and playtime in large.',
    ],
  });
</script>

<Section title={t('title')} id="second-screen"><p>{t('lead')}</p></Section>

<style>
  p { max-width: 64ch; color: var(--muted); text-wrap: pretty; }
</style>
