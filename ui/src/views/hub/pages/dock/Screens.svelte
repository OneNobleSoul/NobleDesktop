<script lang="ts">
  // Which screens have a dock. A fact about this computer, so it does not change with the look.
  import Field from '$lib/components/Field.svelte';
  import Select from '$lib/components/Select.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { monitorOptions, withMonitor } from '$lib/tools/screens';
  import type { DockScreens } from '$lib/types';

  const t = translator({
    screens: ['Bildschirme', 'Screens'],
    hint: ['Rand, Größe und angeheftete Programme sind überall gleich.', 'Edge, size and pinned programs are the same everywhere.'],
    one: ['Gerade ist nur ein Bildschirm angeschlossen.', 'Only one screen is connected right now.'],
    gone: ['Bis ein gewählter Bildschirm da ist, zeigt der Hauptbildschirm das Dock.', 'Until a chosen screen is connected, the main screen has the dock.'],
    last: ['Ein Bildschirm bleibt immer.', 'One screen always stays.'],
    main: ['Nur der Hauptbildschirm', 'Only the main screen'],
    all: ['Alle Bildschirme', 'All screens'],
    chosen: ['Ausgewählte', 'Chosen ones'],
  });
  const choices: DockScreens[] = ['main', 'all', 'chosen'];

  const dock = $derived(app.settings.dock);
  const monitors = $derived(app.env.monitors);
  const missing = $derived(dock.screens === 'chosen' && !dock.monitors.some((i) => i < monitors.length));
  const hint = $derived(missing ? t('gone') : monitors.length < 2 ? `${t('hint')} ${t('one')}` : t('hint'));
</script>

<Field label={t('screens')} {hint}>
  <Select label={t('screens')} value={dock.screens} options={choices.map((value) => ({ value, label: t(value) }))} onchange={(screens) => patch({ dock: { screens } })} />
</Field>
{#if dock.screens === 'chosen'}
  {#each monitorOptions(monitors, ...dock.monitors) as { value, label } (value)}
    {const on = $derived(dock.monitors.includes(Number(value)))}
    {const last = $derived(on && dock.monitors.length === 1)}
    <Field {label} hint={last ? t('last') : ''}>
      <Toggle checked={on} disabled={last} {label} onchange={(next) => patch({ dock: { monitors: withMonitor(dock.monitors, Number(value), next) } })} />
    </Field>
  {/each}
{/if}
