<script lang="ts">
  // Form for the options a widget declares in the registry.
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Select from '$lib/components/Select.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { WidgetInstance } from '$lib/types';
  import { readField, shownFields } from '$lib/widgets/config';
  import { allZones } from '$lib/widgets/data/zones';
  import LinesField from '$lib/widgets/parts/LinesField.svelte';
  import type { ConfigField } from '$lib/widgets/registry';
  import Range from '../../parts/Range.svelte';
  import TimeInput from '../../parts/TimeInput.svelte';
  import { fileName, pickFile } from '../../util/files';

  interface Props { widget: WidgetInstance; fields: ConfigField[]; onchange: (config: Record<string, unknown>) => void }
  let { widget, fields, onchange }: Props = $props();

  const t = translator({ choose: ['Bild wählen', 'Choose picture'], remove: ['Entfernen', 'Remove'], none: ['Keins', 'None'] });
  const zones = allZones().map((zone) => ({ value: zone, label: zone.replaceAll('_', ' ') }));
  const set = (field: ConfigField, value: string | number | boolean) => onchange({ ...widget.config, [field.key]: value });

  async function picture(field: ConfigField): Promise<void> {
    const path = await pickFile('image');
    if (path) set(field, path);
  }
</script>

<div>
  {#each shownFields(fields, widget.config) as field (field.key)}
    {const value = $derived(readField(field, widget.config))}
    {const label = $derived(local(field.label))}
    <Field {label} hint={field.type === 'lines' ? local(field.hint) : field.type === 'image' && value ? fileName(String(value)) : ''} stacked={field.type === 'lines'}>
      {#if field.type === 'toggle'}
        <Toggle checked={value === true} {label} onchange={(on) => set(field, on)} />
      {:else if field.type === 'number'}
        <Range {label} value={Number(value)} min={field.min} max={field.max} oninput={(n) => set(field, n)} />
      {:else if field.type === 'choice'}
        <Select {label} value={String(value)} options={field.options.map((o) => ({ value: o.value, label: local(o.label) }))} onchange={(v) => set(field, v)} />
      {:else if field.type === 'timezone'}
        <Select {label} value={String(value)} options={[{ value: '', label: t('none') }, ...zones]} onchange={(v) => set(field, v)} />
      {:else if field.type === 'date'}
        <TimeInput type="date" {label} value={String(value)} onchange={(v) => set(field, v)} />
      {:else if field.type === 'lines'}
        <LinesField {label} value={String(value)} onchange={(lines) => set(field, lines)} />
      {:else if field.type === 'image'}
        {#if value}<Button size="sm" variant="ghost" onclick={() => set(field, '')}>{t('remove')}</Button>{/if}
        <Button size="sm" onclick={() => void picture(field)}>{t('choose')}</Button>
      {:else}
        <TextField {label} value={String(value)} onchange={(e) => set(field, e.currentTarget.value)} />
      {/if}
    </Field>
  {/each}
</div>
