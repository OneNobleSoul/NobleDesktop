<script lang="ts">
  // Two rows: the tools with copy and save, and what belongs to the chosen tool with the zoom.
  import ArrowUpRight from '@lucide/svelte/icons/move-up-right';
  import Copy from '@lucide/svelte/icons/copy';
  import Crop from '@lucide/svelte/icons/crop';
  import Highlighter from '@lucide/svelte/icons/highlighter';
  import Redo from '@lucide/svelte/icons/redo-2';
  import Save from '@lucide/svelte/icons/save';
  import Slash from '@lucide/svelte/icons/slash';
  import Square from '@lucide/svelte/icons/square';
  import Type from '@lucide/svelte/icons/type';
  import Undo from '@lucide/svelte/icons/undo-2';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { formatNumber, translator } from '$lib/state/i18n.svelte';
  import type { Editor } from './editor.svelte';
  import { TOOL_KEYS } from './keys';
  import { COLORS, type ColorName, type Thickness, type Tool } from './marks';

  interface Props {
    /** Missing until the picture is there. */
    editor?: Editor;
    /** Copying or saving. */
    busy: boolean;
    zoom: number | 'fit';
    shown: number;
    onzoom: (zoom: number | 'fit') => void;
    oncopy: () => void;
    onsave: () => void;
  }
  let { editor, busy, zoom, shown, onzoom, oncopy, onsave }: Props = $props();

  const t = translator({
    tools: ['Werkzeuge', 'Tools'],
    crop: ['Zuschneiden', 'Crop'], arrow: ['Pfeil', 'Arrow'], line: ['Linie', 'Line'], box: ['Rahmen', 'Box'], text: ['Text', 'Text'],
    highlight: ['Markieren', 'Highlight'], black: ['Schwärzen', 'Black out'], mosaic: ['Verpixeln', 'Pixelate'],
    undo: ['Rückgängig (Strg+Z)', 'Undo (Ctrl+Z)'], redo: ['Wiederholen (Strg+Y)', 'Redo (Ctrl+Y)'],
    copy: ['Kopieren', 'Copy'], copyKey: ['Strg+C', 'Ctrl+C'], save: ['Speichern', 'Save'], saveKey: ['Strg+S', 'Ctrl+S'],
    color: ['Farbe', 'Colour'], size: ['Größe', 'Size'],
    red: ['Rot', 'Red'], yellow: ['Gelb', 'Yellow'], green: ['Grün', 'Green'], blue: ['Blau', 'Blue'], white: ['Weiß', 'White'], ink: ['Schwarz', 'Black'],
    zoom: ['Ansicht', 'View'], fit: ['Einpassen', 'Fit'], fitKey: ['Strg+0', 'Ctrl+0'], fullKey: ['Strg+1', 'Ctrl+1'], wheel: ['Strg und Mausrad ändern die Größe', 'Ctrl and the mouse wheel change the size'],
    apply: ['Übernehmen', 'Apply'], cancel: ['Abbrechen', 'Cancel'],
    blackHint: [
      'Die Fläche ist in der Datei wirklich schwarz. Zieh sie größer als das Wort, sonst verrät die Breite seine Länge.',
      'The area is really black in the file. Draw it larger than the word, or its width tells the length.',
    ],
    mosaicHint: ['Das Muster ist zufällig. Vom Inhalt bleiben nur zwei grobe Farben.', 'The pattern is random. Only two rough colours of the content remain.'],
  });

  const tools: { id: Tool; icon?: typeof Crop }[] = [
    { id: 'crop', icon: Crop }, { id: 'arrow', icon: ArrowUpRight }, { id: 'line', icon: Slash }, { id: 'box', icon: Square }, { id: 'text', icon: Type },
    { id: 'highlight', icon: Highlighter }, { id: 'black' }, { id: 'mosaic' },
  ];
  const sizes = (['s', 'm', 'l'] as const).map((value) => ({ value, label: value.toUpperCase() }));
  const names = Object.keys(COLORS) as ColorName[];
  // White or black ink would leave nothing on most grounds.
  const colors = $derived(editor?.tool === 'highlight' ? names.slice(0, 4) : names);
  const hasColor = $derived(editor && !['crop', 'black', 'mosaic'].includes(editor.tool));
  const nameOf = (color: ColorName) => t(color === 'black' ? 'ink' : color);
</script>

<div class="bar">
  <div class="tools" role="toolbar" aria-label={t('tools')}>
    {#each tools as { id, icon: Icon } (id)}
      <button
        type="button" class="tool" title="{t(id)} ({TOOL_KEYS[id].toUpperCase()})" aria-label={t(id)} aria-pressed={editor?.tool === id} aria-keyshortcuts={TOOL_KEYS[id]}
        data-tool={id} disabled={!editor} onclick={() => editor?.use(id)}
      >
        {#if Icon}<Icon />
        {:else if id === 'black'}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 5h11M3 19h8" /><rect x="3" y="8.5" width="18" height="7" rx="1" class="full" /></svg>
        {:else}<svg viewBox="0 0 24 24" aria-hidden="true" class="tiles"><path d="M4 4h5.3v5.3H4zM14.7 4H20v5.3h-5.300zM9.300 9.300h5.400v5.400H9.300zM4 14.700h5.300V20H4zM14.700 14.700H20V20h-5.300z" /></svg>{/if}
        <span>{t(id)}</span>
      </button>
    {/each}
  </div>
  <span class="gap"></span>
  <IconButton label={t('undo')} size={36} disabled={!editor?.canUndo} onclick={() => editor?.undo()}><Undo /></IconButton>
  <IconButton label={t('redo')} size={36} disabled={!editor?.canRedo} onclick={() => editor?.redo()}><Redo /></IconButton>
  <Button title={t('copyKey')} disabled={!editor || busy} onclick={oncopy}><Copy />{t('copy')}</Button>
  <Button title={t('saveKey')} variant="primary" disabled={!editor || busy} onclick={onsave}><Save />{t('save')}</Button>
</div>

<!-- A text that is being typed keeps the focus while its colour changes. -->
<div class="bar options" role="presentation" onmousedown={(e) => e.preventDefault()}>
  {#if editor && hasColor}
    <div class="colors" role="group" aria-label={t('color')}>
      {#each colors as name (name)}
        <button type="button" title={nameOf(name)} aria-label={nameOf(name)} aria-pressed={editor.colorName === name} style:--color={COLORS[name]} onclick={() => (editor.colorName = name)}></button>
      {/each}
    </div>
    {#if editor.tool !== 'highlight'}
      <Segmented label={t('size')} value={editor.thickness} options={sizes} onchange={(size: Thickness) => (editor.thickness = size)} />
    {/if}
  {:else if editor?.tool === 'crop'}
    <Button size="sm" variant="primary" onclick={() => editor.applyCrop()}>{t('apply')}</Button>
    <Button size="sm" onclick={() => editor.drop()}>{t('cancel')}</Button>
  {:else if editor}
    <p>{t(editor.tool === 'black' ? 'blackHint' : 'mosaicHint')}</p>
  {/if}
  <span class="gap"></span>
  {#if editor}
    <div class="zoom" role="group" aria-label={t('zoom')} title={t('wheel')}>
      <span>{formatNumber(shown * 100)} %</span>
      <Button size="sm" variant="ghost" title={t('fitKey')} aria-pressed={zoom === 'fit'} onclick={() => onzoom('fit')}>{t('fit')}</Button>
      <Button size="sm" variant="ghost" title={t('fullKey')} aria-pressed={zoom === 1} onclick={() => onzoom(1)}>100 %</Button>
    </div>
  {/if}
</div>

<style>
  .bar { display: flex; align-items: center; gap: 6px; height: 44px; padding: 0 12px; }
  .options { height: 36px; padding-bottom: 4px; }
  .gap { flex: 1; }
  .tools { display: flex; gap: 2px; }
  .tool {
    display: flex; align-items: center; justify-content: center; gap: 7px; min-width: 38px; height: 36px; padding: 0 9px; border: 0; border-radius: 10px;
    background: transparent; font-weight: 600; white-space: nowrap; transition: background 0.15s;
  }
  .tool :global(svg) { flex: none; width: 19px; height: 19px; }
  .tool:hover { background: var(--hover); }
  .tool[aria-pressed='true'] { background: var(--accent); color: var(--on-accent); }
  .tool:disabled { opacity: 0.4; pointer-events: none; }
  .tool span { display: none; }
  .tool > svg { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .tool > svg .full, .tool > .tiles { fill: currentColor; stroke: none; }
  .colors { display: flex; gap: 2px; }
  .colors button { display: grid; place-items: center; width: 28px; height: 28px; padding: 0; border: 0; border-radius: 9px; background: transparent; }
  .colors button::after { content: ''; width: 18px; height: 18px; border-radius: 50%; background: var(--color); box-shadow: 0 0 0 1px rgb(var(--text-rgb) / 0.35); transition: transform 0.15s var(--ease); }
  .colors button:hover { background: var(--hover); }
  .colors button[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--accent); }
  .colors button[aria-pressed='true']::after { transform: scale(0.85); }
  p { min-width: 0; max-width: 62ch; color: var(--muted); font-size: 12.5px; line-height: 1.25; text-wrap: pretty; }
  .zoom { display: flex; align-items: center; gap: 2px; flex: none; }
  .zoom span { padding-right: 8px; color: var(--muted); font-size: 13px; font-variant-numeric: tabular-nums; }
  .zoom :global([aria-pressed='true']) { background: var(--press); }
  @media (min-width: 1280px) {
    .tool { padding: 0 12px 0 10px; }
    .tool span { display: inline; }
  }
</style>
