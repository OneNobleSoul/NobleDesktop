<!-- stub: P2 -->
<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Profile für Spiele', 'Game profiles'],
    lead: [
      'Startet ein Spiel, stellt NobleDesktop alles so ein, wie du es hier wählst. Danach ist alles wie vorher.',
      'When a game starts, NobleDesktop sets everything the way you choose here. Afterwards everything is as it was.',
    ],
  });
</script>

<Section title={t('title')} id="profiles"><p>{t('lead')}</p></Section>

<style>
  p { max-width: 64ch; color: var(--muted); text-wrap: pretty; }
</style>
