<!-- stub: P6 -->
<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Bildschirmfoto', 'Screenshot'],
    lead: [
      'Rahmen ziehen und das Bild gleich bearbeiten: zuschneiden, Pfeile setzen, schwärzen.',
      'Drag a frame and edit the picture at once: crop, add arrows, black out.',
    ],
  });
</script>

<Section title={t('title')} id="screenshot"><p>{t('lead')}</p></Section>

<style>
  p { max-width: 64ch; color: var(--muted); text-wrap: pretty; }
</style>
