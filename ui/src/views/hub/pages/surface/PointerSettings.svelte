<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { CURSOR_SHAPES, type Cursor } from '$lib/types';
  import { cursorNames } from '../../names';
  import ColorInput from '../../parts/ColorInput.svelte';
  import Range from '../../parts/Range.svelte';
  import Section from '../../parts/Section.svelte';
  import { pixels } from '../../util/format';
  import PointerShape from './PointerShape.svelte';

  const t = translator({
    shape: ['Form', 'Shape'],
    use: ['Eigenen Mauszeiger verwenden', 'Use an own pointer'],
    useHint: ['Dein bisheriger Zeiger wird gemerkt und kommt beim Ausschalten zurück.', 'Your previous pointer is remembered and comes back when you switch this off.'],
    color: ['Farbe', 'Colour'],
    size: ['Größe', 'Size'],
  });

  const c = $derived(app.settings.appearance.cursor);
  const on = $derived(app.settings.modules.cursor);
  const set = (cursor: Partial<Cursor>) => patch({ appearance: { cursor } });
</script>

<Section title={t('shape')} id="pointer">
  <div class="shapes" role="group" aria-label={t('shape')}>
    {#each CURSOR_SHAPES as shape (shape)}
      <button type="button" aria-pressed={c.shape === shape} onclick={() => set({ shape })}>
        <PointerShape {shape} color={shape === 'system' ? '#111111' : c.color} size={34} />
        {local(cursorNames[shape])}
      </button>
    {/each}
  </div>
  <div>
    <Field label={t('color')}><ColorInput label={t('color')} value={c.color} onchange={(color) => set({ color })} /></Field>
    <Field label={t('size')}><Range label={t('size')} value={c.size} min={24} max={96} step={4} disabled={c.shape === 'system'} format={pixels} oninput={(size) => set({ size })} /></Field>
    <Field label={t('use')} hint={t('useHint')}><Toggle checked={on} label={t('use')} onchange={(cursor) => patch({ modules: { cursor } })} /></Field>
  </div>
</Section>

<style>
  .shapes { display: grid; grid-template-columns: repeat(auto-fill, minmax(100px, 1fr)); gap: 8px; }
  .shapes button { display: grid; justify-items: center; gap: 12px; padding: 20px 8px 12px; border: 0; border-radius: var(--r-tile); background: var(--hover); color: var(--muted); font-size: 13px; font-weight: 600; }
  .shapes button:hover { background: var(--press); }
  .shapes button[aria-pressed='true'] { background: rgb(var(--accent-rgb) / 0.2); color: var(--text); }
</style>
