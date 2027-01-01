<script lang="ts">
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { slide } from 'svelte/transition';
  import IconButton from '$lib/components/IconButton.svelte';
  import Select from '$lib/components/Select.svelte';
  import { app } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { WidgetInstance } from '$lib/types';
  import { widgetDef, widgetName } from '$lib/widgets/registry';
  import { reducedMotion } from '../../state/visuals.svelte';
  import WidgetConfig from './WidgetConfig.svelte';

  interface Props { widget: WidgetInstance; open: boolean; onopen: () => void; onchange: (part: Partial<WidgetInstance>) => void; onremove: () => void }
  let { widget, open, onopen, onchange, onremove }: Props = $props();

  const t = translator({ options: ['Einstellungen', 'Options'], remove: ['Entfernen', 'Remove'], monitor: ['Bildschirm', 'Screen'] });
  const def = $derived(widgetDef(widget.kind));
  const name = $derived(local(widgetName(widget.kind)));
</script>

<li class={{ open }}>
  <div class="line">
    {#if def}<def.icon />{/if}
    <span>{name}</span>
    {#if app.env.monitors.length > 1}
      <Select label={t('monitor')} value={String(widget.monitor)} options={app.env.monitors.map((m) => ({ value: String(m.index), label: `${t('monitor')} ${m.index + 1}` }))} onchange={(v) => onchange({ monitor: Number(v) })} />
    {/if}
    {#if def?.config.length}<IconButton label={`${name}: ${t('options')}`} active={open} aria-expanded={open} onclick={onopen}><SlidersHorizontal /></IconButton>{/if}
    <IconButton label={`${name}: ${t('remove')}`} onclick={onremove}><Trash2 /></IconButton>
  </div>
  {#if open && def}
    <div class="config" transition:slide={{ duration: reducedMotion() ? 0 : 180 }}><WidgetConfig {widget} fields={def.config} onchange={(config) => onchange({ config })} /></div>
  {/if}
</li>

<style>
  li + :global(li) { border-top: 1px solid var(--line); }
  .line { display: flex; align-items: center; gap: 6px; min-height: 46px; }
  .line > :global(svg) { width: 18px; height: 18px; margin-right: 8px; color: var(--accent); }
  span { flex: 1; font-weight: 600; }
  .config { padding: 0 0 12px 32px; }
</style>
