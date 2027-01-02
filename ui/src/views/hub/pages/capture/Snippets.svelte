<!-- stub: P7 -->
<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Textbausteine', 'Text snippets'],
    lead: [
      'Speichere Texte und Befehle, die du oft brauchst. Du findest sie in der Schnellsuche.',
      'Save texts and commands you need often. You find them in the quick search.',
    ],
  });
</script>

<Section title={t('title')} id="snippets"><p>{t('lead')}</p></Section>

<style>
  p { max-width: 64ch; color: var(--muted); text-wrap: pretty; }
</style>
