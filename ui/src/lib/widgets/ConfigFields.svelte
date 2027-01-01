<script lang="ts">
  // Form for the options of one widget kind, built from its field list.
  import Button from '../components/Button.svelte';
  import Field from '../components/Field.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Select from '../components/Select.svelte';
  import Slider from '../components/Slider.svelte';
  import TextField from '../components/TextField.svelte';
  import { attempt } from '../components/toast.svelte';
  import Toggle from '../components/Toggle.svelte';
  import { call } from '../ipc';
  import { local, translator } from '../state/i18n.svelte';
  import { readField, shownFields } from './config';
  import { baseName } from './data/files';
  import LinesField from './parts/LinesField.svelte';
  import ZoneField from './parts/ZoneField.svelte';
  import type { ConfigField } from './registry';

  interface Props { fields: ConfigField[]; config: Record<string, unknown>; onchange: (change: Record<string, unknown>) => void }
  let { fields, config, onchange }: Props = $props();
  const t = translator({ choose: ['Wählen', 'Choose'], remove: ['Entfernen', 'Remove'] });

  const values = $derived(Object.fromEntries(fields.map((f) => [f.key, readField(f, config)])));
  const string = (key: string): string => String(values[key] ?? '');
  /** Few short names fit side by side, everything else opens a list. */
  const sideBySide = (names: string[]): boolean => names.length <= 3 && names.join('').length <= 24;

  async function pick(key: string): Promise<void> {
    const path = await attempt(() => call('pick_file', { kind: 'image' }));
    if (path) onchange({ [key]: path });
  }
</script>

{#each shownFields(fields, config) as f (f.key)}
  {const label = $derived(local(f.label))}
  <Field {label} hint={f.type === 'lines' ? local(f.hint) : ''} stacked={f.type === 'lines'}>
    {#if f.type === 'toggle'}
      <Toggle {label} checked={values[f.key] === true} onchange={(v) => onchange({ [f.key]: v })} />
    {:else if f.type === 'choice'}
      {const options = $derived(f.options.map((o) => ({ value: o.value, label: local(o.label) })))}
      {#if sideBySide(options.map((o) => o.label))}
        <Segmented {label} value={string(f.key)} {options} onchange={(v) => onchange({ [f.key]: v })} />
      {:else}
        <Select {label} value={string(f.key)} {options} onchange={(v) => onchange({ [f.key]: v })} />
      {/if}
    {:else if f.type === 'number'}
      <Slider {label} min={f.min} max={f.max} value={Number(values[f.key])} oninput={(v) => onchange({ [f.key]: v })} />
      <output>{values[f.key]}</output>
    {:else if f.type === 'timezone'}
      <ZoneField {label} value={string(f.key)} onchange={(zone) => onchange({ [f.key]: zone })} />
    {:else if f.type === 'lines'}
      <LinesField {label} value={string(f.key)} onchange={(v) => onchange({ [f.key]: v })} />
    {:else if f.type === 'date'}
      <input type="date" aria-label={label} value={string(f.key)} onchange={(e) => onchange({ [f.key]: e.currentTarget.value })} />
    {:else if f.type === 'image'}
      {#if string(f.key)}
        <span class="file" title={string(f.key)}>{baseName(string(f.key))}</span>
        <Button size="sm" variant="ghost" onclick={() => onchange({ [f.key]: '' })}>{t('remove')}</Button>
      {/if}
      <Button size="sm" onclick={() => pick(f.key)}>{t('choose')}</Button>
    {:else}
      <TextField {label} value={string(f.key)} maxlength={120} oninput={(e) => onchange({ [f.key]: e.currentTarget.value })} />
    {/if}
  </Field>
{/each}

<style>
  output { min-width: 2.5ch; text-align: right; font-variant-numeric: tabular-nums; }
  .file { min-width: 0; max-width: 140px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--muted); font-size: 13px; }
  input { height: 34px; padding: 0 10px; border: 1px solid var(--line); border-radius: 10px; background: rgb(var(--bg-rgb) / 0.35); }
</style>
