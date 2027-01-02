<!-- stub: P5 -->
<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Belohnungen', 'Rewards'],
    lead: [
      'Fokus, Wasser und Gewohnheiten bringen Leckerli. Damit kommen neue Hüte und Spielsachen dazu. Verlieren kannst du nichts davon.',
      'Focus, water and habits earn treats. They bring new hats and toys. You cannot lose any of it.',
    ],
  });
</script>

<Section title={t('title')} id="rewards"><p>{t('lead')}</p></Section>

<style>
  p { max-width: 64ch; color: var(--muted); text-wrap: pretty; }
</style>
