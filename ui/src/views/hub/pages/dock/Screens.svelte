<!-- stub: P1 -->
<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import { translator } from '$lib/state/i18n.svelte';

  const t = translator({
    screens: ['Bildschirme', 'Screens'],
    hint: ['Rand, Größe und angeheftete Programme sind überall gleich.', 'Edge, size and pinned programs are the same everywhere.'],
  });
</script>

<Field label={t('screens')} hint={t('hint')}><span></span></Field>
