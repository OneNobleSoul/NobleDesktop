<script lang="ts">
  // Whether the second animal lives with the first one or on a screen of its own.
  import Field from '$lib/components/Field.svelte';
  import Select from '$lib/components/Select.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { monitorOptions } from '$lib/tools/screens';
  import type { SecondCompanion } from '$lib/types';
  import Choices from '../../parts/Choices.svelte';

  const t = translator({
    title: ['Wo {name} lebt', 'Where {name} lives'],
    together: ['Zusammen mit {name}', 'Together with {name}'], togetherText: ['Beide sind immer auf demselben Bildschirm.', 'Both are always on the same screen.'],
    apart: ['Eigener Bildschirm', 'Own screen'], apartText: ['{name} bleibt dort und läuft nicht von selbst hinüber.', '{name} stays there and does not walk over by itself.'],
    one: ['Gerade ist nur ein Bildschirm angeschlossen.', 'Only one screen is connected right now.'],
    monitor: ['Bildschirm', 'Screen'], monitorHint: ['Hier ist {name} zu Hause.', 'The home of {name}.'],
  });
  const second = $derived(app.settings.companion.second);
  const name = $derived(second.look.name);
  const set = (change: Partial<SecondCompanion>) => void patch({ companion: { second: change } });
  const apartText = $derived(app.env.monitors.length > 1 ? t('apartText', { name }) : `${t('apartText', { name })} ${t('one')}`);
</script>

<div>
  <h3>{t('title', { name })}</h3>
  <Choices
    label={t('title', { name })}
    value={second.apart ? 'apart' : 'together'}
    options={[
      { value: 'together', label: t('together', { name: app.settings.appearance.companion.name }), text: t('togetherText') },
      { value: 'apart', label: t('apart'), text: apartText },
    ]}
    onchange={(where) => set({ apart: where === 'apart' })}
  />
  {#if second.apart}
    <Field label={t('monitor')} hint={t('monitorHint', { name })} stacked={second.monitor >= app.env.monitors.length}>
      <Select label={`${t('title', { name })}: ${t('monitor')}`} value={String(second.monitor)} options={monitorOptions(app.env.monitors, second.monitor)} onchange={(v) => set({ monitor: Number(v) })} />
    </Field>
  {/if}
</div>

<style>
  div { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; }
  h3 { font-size: 15px; font-weight: 650; overflow-wrap: anywhere; }
</style>
