<script lang="ts">
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import IconButton from '$lib/components/IconButton.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';
  import { open } from '../../state/hub.svelte';
  import { moduleInfos } from './modules';

  const t = translator({
    title: ['Nimm nur, was du brauchst', 'Take only what you need'],
    hint: ['Was ausgeschaltet ist, läuft auch nicht im Hintergrund.', 'What is switched off does not run in the background either.'],
    details: ['{name}: Einstellungen', '{name}: settings'],
  });
</script>

<Section title={t('title')} hint={t('hint')} id="modules">
  <ul>
    {#each moduleInfos as m (m.id)}
      {const name = $derived(local(m.name))}
      <li>
        <Toggle checked={app.settings.modules[m.id]} label={name} onchange={(on) => patch({ modules: { [m.id]: on } })} />
        <span><strong>{name}</strong>{local(m.text)}</span>
        {#if m.page !== 'settings'}<IconButton label={t('details', { name })} onclick={() => open(m.page, { tab: m.tab })}><ChevronRight /></IconButton>{/if}
      </li>
    {/each}
  </ul>
</Section>

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 18px; min-height: 58px; }
  li + li { border-top: 1px solid var(--line); }
  span { flex: 1; color: var(--muted); font-size: 13.5px; }
  strong { display: block; color: var(--text); font-size: 14.5px; font-weight: 650; }
</style>
