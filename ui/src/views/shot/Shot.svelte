<!-- stub: P6 -->
<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';

  const t = translator({
    title: ['Bildschirmfoto', 'Screenshot'],
    lead: ['Zuschneiden, Pfeile setzen, schwärzen.', 'Crop, add arrows, black out.'],
  });
</script>

<main>
  <h1>{t('title')}</h1>
  <p>{t('lead')}</p>
</main>

<style>
  main { display: grid; place-content: center; gap: 8px; height: 100%; padding: 24px; background: var(--bg); color: var(--text); text-align: center; }
  h1 { font: 680 24px/1.25 var(--font-display); }
  p { color: var(--muted); }
</style>
