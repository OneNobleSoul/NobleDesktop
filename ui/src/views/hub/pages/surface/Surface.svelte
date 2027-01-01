<script lang="ts">
  import { translator } from '$lib/state/i18n.svelte';
  import StylePage from '../../parts/StylePage.svelte';
  import Tabs from '../../parts/Tabs.svelte';
  import { openTab } from '../../parts/tabs';
  import Colors from './Colors.svelte';
  import EffectSettings from './EffectSettings.svelte';
  import MaterialSettings from './MaterialSettings.svelte';
  import PointerSettings from './PointerSettings.svelte';

  const t = translator({
    title: ['Oberfläche', 'Surface'],
    lead: ['Woraus Widgets, Dock und Fenster von NobleDesktop gemacht sind.', 'What the widgets, dock and windows of NobleDesktop are made of.'],
    material: ['Material', 'Material'], colors: ['Farben', 'Colours'], effects: ['Effekte', 'Effects'], pointer: ['Mauszeiger', 'Pointer'],
  });
  const tabs = $derived((['material', 'colors', 'effects', 'pointer'] as const).map((id) => ({ id, label: t(id) })));
  const tab = $derived(openTab('surface', tabs));
</script>

<StylePage title={t('title')} lead={t('lead')}>
  {#snippet top()}<Tabs page="surface" label={t('title')} {tabs} current={tab} />{/snippet}
  {#if tab === 'material'}<MaterialSettings />{:else if tab === 'colors'}<Colors />{:else if tab === 'effects'}<EffectSettings />{:else}<PointerSettings />{/if}
</StylePage>
