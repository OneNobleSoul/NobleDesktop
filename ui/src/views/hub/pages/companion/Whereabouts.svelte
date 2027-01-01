<script lang="ts">
  // Where the companion may go. Habits of this computer, so they do not change with the look.
  import Field from '$lib/components/Field.svelte';
  import Select from '$lib/components/Select.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Settings } from '$lib/types';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Wo es unterwegs ist', 'Where it goes'],
    monitor: ['Bildschirm', 'Screen'],
    monitorHint: ['Hier ist es zu Hause. Mit der Maus trägst du es auch hinüber.', 'Its home. You can also carry it over with the mouse.'],
    main: ['Haupt', 'main'],
    gone: ['nicht angeschlossen', 'not connected'],
    everywhere: ['Darf auf alle Bildschirme', 'May visit all screens'],
    everywhereHint: [
      'Läuft ab und zu hinüber, folgt dir, wenn es der Maus folgt, und weicht Spielen im Vollbild aus.',
      'Walks over now and then, comes along when it follows the mouse, and makes room for fullscreen games.',
    ],
    one: ['Gerade ist nur ein Bildschirm angeschlossen.', 'Only one screen is connected right now.'],
    climb: ['Klettert auf Fenster', 'Climbs on windows'],
    climbHint: ['Sonst bleibt es unten am Rand.', 'Otherwise it stays at the bottom edge.'],
  });

  const c = $derived(app.settings.companion);
  const set = (companion: Partial<Settings['companion']>) => patch({ companion });
  const monitors = $derived([
    ...app.env.monitors.map((m) => ({ value: String(m.index), label: `${t('monitor')} ${m.index + 1}${m.primary ? ` (${t('main')})` : ''}` })),
    // The choice stays while that screen is switched off.
    ...(app.env.monitors.some((m) => m.index === c.monitor) ? [] : [{ value: String(c.monitor), label: `${t('monitor')} ${c.monitor + 1} (${t('gone')})` }]),
  ]);
</script>

<Section title={t('title')} id="where">
  <div>
    <Field label={t('monitor')} hint={t('monitorHint')}><Select label={t('monitor')} value={String(c.monitor)} options={monitors} onchange={(v) => set({ monitor: Number(v) })} /></Field>
    <Field label={t('everywhere')} hint={app.env.monitors.length > 1 ? t('everywhereHint') : `${t('everywhereHint')} ${t('one')}`}><Toggle checked={c.everywhere} label={t('everywhere')} onchange={(everywhere) => set({ everywhere })} /></Field>
    <Field label={t('climb')} hint={t('climbHint')}><Toggle checked={c.climb} label={t('climb')} onchange={(climb) => set({ climb })} /></Field>
  </div>
</Section>
