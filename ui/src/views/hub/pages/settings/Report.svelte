<script lang="ts">
  import Bug from '@lucide/svelte/icons/bug';
  import Button from '$lib/components/Button.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import ReportDialog from '../../parts/ReportDialog.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Problem melden', 'Report a problem'],
    hint: ['Ein lesbarer Bericht über Version, Bildschirme, Grafikkarte, Einstellungen und die letzten Fehler.', 'A readable report about version, screens, graphics card, settings and the last errors.'],
    open: ['Bericht ansehen', 'View the report'],
  });
  let isOpen = $state(false);
</script>

<Section title={t('title')} hint={t('hint')} id="report">
  <div><Button onclick={() => (isOpen = true)}><Bug />{t('open')}</Button></div>
</Section>

{#if isOpen}<ReportDialog onclose={() => (isOpen = false)} />{/if}
