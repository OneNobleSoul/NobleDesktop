<script lang="ts">
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import Move from '@lucide/svelte/icons/move';
  import Plus from '@lucide/svelte/icons/plus';
  import Button from '$lib/components/Button.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call, on } from '$lib/ipc';
  import { app, flushSettings, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { WidgetInstance } from '$lib/types';
  import { allWidgets, widgetName, type WidgetDef } from '$lib/widgets/registry';
  import { currentWidgets, saveWidgets } from '$lib/widgets/save.svelte';
  import { freePlace, fromRect, sizeFactor, toRect } from '../../../desk/layout';
  import { deskArea, primaryMonitor } from '../../mini/layout';
  import Empty from '../../parts/Empty.svelte';
  import Section from '../../parts/Section.svelte';
  import StylePage from '../../parts/StylePage.svelte';
  import GuestSection from './GuestSection.svelte';
  import { putBack } from './undo';
  import WidgetRow from './WidgetRow.svelte';
  import WidgetThumb from './WidgetThumb.svelte';

  const t = translator({
    title: ['Widgets', 'Widgets'],
    lead: ['Sie liegen auf dem Desktop, hinter deinen Fenstern.', 'They sit on the desktop, behind your windows.'],
    placed: ['Auf deinem Desktop', 'On your desktop'],
    arrange: ['Anordnen', 'Arrange'], done: ['Fertig', 'Done'],
    arranging: ['Zieh die Widgets auf dem Desktop an ihren Platz.', 'Drag the widgets into place on the desktop.'],
    empty: ['Noch leer', 'Still empty'], emptyText: ['Such dir unten aus, was du auf einen Blick sehen willst.', 'Pick below what you want to see at a glance.'],
    add: ['Hinzufügen', 'Add'], addOne: ['{name} hinzufügen', 'Add {name}'], own: ['Eigenes Widget', 'Custom widget'],
    added: ['{name} liegt jetzt auf dem Desktop', '{name} is now on the desktop'],
    removed: ['{name} entfernt', '{name} removed'], undo: ['Rückgängig', 'Undo'],
  });

  let selected = $state<string>();
  let arranging = $state(false);
  const widgets = $derived(app.settings.appearance.widgets);
  const save = (next: WidgetInstance[]) => patch({ appearance: { widgets: $state.snapshot(next) as WidgetInstance[] } });

  $effect(() => on('edit:mode', (value) => (arranging = value)));

  function add(def: WidgetDef): void {
    const monitor = primaryMonitor(app.env)?.index ?? 0;
    const area = deskArea(app.env);
    const f = sizeFactor(area);
    const taken = widgets.filter((w) => w.monitor === monitor).map((w) => toRect(w, area));
    const rect = freePlace({ w: def.size.w * f, h: def.size.h * f }, taken, area);
    const widget: WidgetInstance = { id: crypto.randomUUID(), kind: def.kind, monitor, ...fromRect(rect, area), config: {} };
    save([...widgets, widget]);
    selected = widget.id;
    if (!app.settings.modules.widgets) patch({ modules: { widgets: true } });
    toast(t('added', { name: local(def.name) }));
  }
  function remove(widget: WidgetInstance): void {
    const before = currentWidgets();
    const index = before.findIndex((w) => w.id === widget.id);
    const removed = before[index];
    if (!removed) return;
    saveWidgets(before.toSpliced(index, 1));
    toast(t('removed', { name: local(widgetName(widget.kind)) }), { action: { label: t('undo'), run: () => saveWidgets(putBack(currentWidgets(), removed, index)) } });
  }
  async function arrange(on: boolean): Promise<void> {
    await flushSettings();
    await attempt(() => call('set_edit_mode', { on }));
    arranging = on;
  }
</script>

<StylePage title={t('title')} lead={t('lead')} module="widgets" marked={selected}>
  <Section title={t('placed')} hint={arranging ? t('arranging') : ''} id="placed">
    {#snippet aside()}
      <Button variant="primary" disabled={!widgets.length || !app.settings.modules.widgets} onclick={() => void arrange(!arranging)}><Move />{t(arranging ? 'done' : 'arrange')}</Button>
    {/snippet}
    {#if widgets.length}
      <ul>
        {#each widgets as widget (widget.id)}
          <WidgetRow {widget} open={selected === widget.id} onopen={() => (selected = selected === widget.id ? undefined : widget.id)} onchange={(part) => save(widgets.map((w) => (w.id === widget.id ? { ...w, ...part } : w)))} onremove={() => remove(widget)} />
        {/each}
      </ul>
    {:else}
      <Empty icon={LayoutGrid} title={t('empty')} text={t('emptyText')} />
    {/if}
  </Section>

  <Section title={t('add')} id="add">
    <div class="gallery">
      {#each allWidgets() as def (def.kind)}
        <button type="button" aria-label={t('addOne', { name: local(def.name) })} onclick={() => add(def)}>
          <span class="tile"><WidgetThumb {def} width={190} height={120} /><i><Plus /></i></span>
          <strong>{local(def.name)}</strong>
          <small>{local(def.description)}</small>
          {#if def.guest}<small class="own">{t('own')}</small>{/if}
        </button>
      {/each}
    </div>
  </Section>
  <GuestSection onadd={add} />
</StylePage>

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  .gallery { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 24px 16px; }
  button { display: grid; align-content: start; gap: 2px; padding: 0; border: 0; border-radius: var(--r-tile); background: transparent; text-align: left; }
  .tile { position: relative; display: grid; place-items: center; height: 148px; margin-bottom: 8px; border-radius: var(--r-tile); background: rgb(var(--bg-rgb) / 0.55); overflow: hidden; }
  .tile i { position: absolute; right: 10px; bottom: 10px; display: grid; place-items: center; width: 32px; height: 32px; border-radius: 16px; background: var(--accent); color: var(--on-accent); opacity: 0; transform: scale(0.8); transition: opacity 0.15s, transform 0.2s var(--ease); }
  .tile i :global(svg) { width: 18px; height: 18px; }
  button:hover i, button:focus-visible i { opacity: 1; transform: none; }
  small { color: var(--muted); font-size: 13px; }
  .own { color: var(--accent); }
</style>
