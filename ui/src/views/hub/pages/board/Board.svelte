<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import Page from '../../parts/Page.svelte';

  const t = translator({ title: ['Pinnwand', 'Board'] });
</script>

<Page title={t('title')}><p></p></Page>
