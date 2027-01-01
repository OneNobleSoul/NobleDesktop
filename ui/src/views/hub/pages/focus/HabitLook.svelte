<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Habit, LocalText } from '$lib/types';
  import { toneOf } from '$lib/widgets/data/habits';
  import { glyphs } from '$lib/widgets/parts/glyphs';
  import ColorInput from '../../parts/ColorInput.svelte';

  interface Props { habit: Habit; onchange: (part: Pick<Partial<Habit>, 'icon' | 'color'>) => void; onclose: () => void }
  let { habit, onchange, onclose }: Props = $props();
  const t = translator({
    symbol: ['Symbol', 'Symbol'],
    color: ['Farbe', 'Colour'],
    own: ['Eigene Farbe', 'Your own colour'],
    done: ['Fertig', 'Done'],
  });
  const colors: { hex: string; name: LocalText }[] = [
    { hex: '', name: { de: 'Wie der Look', en: 'Like the look' } },
    { hex: '#e5736b', name: { de: 'Rot', en: 'Red' } },
    { hex: '#f0a35e', name: { de: 'Orange', en: 'Orange' } },
    { hex: '#dcb84c', name: { de: 'Gelb', en: 'Yellow' } },
    { hex: '#7cbf74', name: { de: 'Grün', en: 'Green' } },
    { hex: '#58c1b8', name: { de: 'Türkis', en: 'Teal' } },
    { hex: '#6ba6f0', name: { de: 'Blau', en: 'Blue' } },
    { hex: '#a48bf5', name: { de: 'Violett', en: 'Violet' } },
    { hex: '#e487b6', name: { de: 'Rosa', en: 'Pink' } },
  ];
</script>

<Modal title={habit.title} {onclose}>
  <div class="look" style={toneOf(habit.color)}>
    <h3>{t('symbol')}</h3>
    <div class="glyphs" role="radiogroup" aria-label={t('symbol')}>
      {#each glyphs as { id, name, icon: Icon } (id)}
        <!-- svelte-ignore a11y_autofocus -->
        <label title={local(name)}><input type="radio" name="glyph" autofocus={(habit.icon || 'star') === id} value={id} checked={(habit.icon || 'star') === id} aria-label={local(name)} onchange={() => onchange({ icon: id })} /><Icon /></label>
      {/each}
    </div>
    <h3>{t('color')}</h3>
    <div class="colors" role="radiogroup" aria-label={t('color')}>
      {#each colors as { hex, name } (hex)}
        <label title={local(name)} style={toneOf(hex)}><input type="radio" name="color" value={hex} checked={habit.color === hex} aria-label={local(name)} onchange={() => onchange({ color: hex })} /></label>
      {/each}
      <ColorInput label={t('own')} value={habit.color || '#7c8cf8'} onchange={(color) => onchange({ color })} />
    </div>
  </div>
  {#snippet actions()}<Button variant="primary" onclick={onclose}>{t('done')}</Button>{/snippet}
</Modal>

<style>
  .look { display: grid; gap: 10px; }
  h3 { font-size: 14px; font-weight: 600; color: var(--muted); }
  .colors { margin-bottom: 4px; display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  .glyphs { display: grid; grid-template-columns: repeat(auto-fill, minmax(44px, 1fr)); gap: 4px; margin: 0 -6px 8px; }
  label { position: relative; display: grid; place-items: center; }
  input { position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; }
  .glyphs label { height: 44px; border-radius: 12px; }
  .glyphs label:hover { background: var(--hover); }
  .glyphs label:has(:checked) { background: var(--tone); color: var(--on-tone); }
  .glyphs :global(svg) { width: 20px; height: 20px; }
  .colors label { width: 30px; height: 30px; border-radius: 50%; background: var(--tone); }
  .colors label:has(:checked) { box-shadow: 0 0 0 3px var(--surface), 0 0 0 5px var(--tone); }
  label:has(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 3px; }
</style>
