<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { translator } from '$lib/state/i18n.svelte';

  interface Props { onclose: () => void }
  let { onclose }: Props = $props();
  const t = translator({
    title: ['Maus und Tasten', 'Mouse and keys'], done: ['Fertig', 'Done'],
    move: ['Fläche verschieben', 'Move around'], moveKeys: ['Mausrad, mittlere Maustaste oder Leertaste und ziehen', 'Wheel, middle mouse button, or space and drag'],
    zoom: ['Zoomen', 'Zoom'], zoomKeys: ['Strg und Mausrad, Strg und + oder −', 'Ctrl and wheel, Ctrl and + or −'],
    all: ['Alles zeigen', 'Show everything'], allKeys: ['Pos1', 'Home'],
    more: ['Mehreres auswählen', 'Select several'], moreKeys: ['Rahmen ziehen oder Umschalt und klicken', 'Drag a frame, or Shift and click'],
    next: ['Nächstes auswählen', 'Select the next one'], nextKeys: ['Strg und Pfeil rechts oder links', 'Ctrl and right or left arrow'],
    nudge: ['Auswahl verschieben', 'Move the selection'], nudgeKeys: ['Pfeiltasten, mit Umschalt weiter', 'Arrow keys, further with Shift'],
    twin: ['Kopie ziehen', 'Drag a copy'], twinKeys: ['Alt und ziehen', 'Alt and drag'],
    straight: ['Gerade und gleichmäßig', 'Straight and even'], straightKeys: ['Umschalt beim Ziehen', 'Shift while dragging'],
    layers: ['Nach vorn oder hinten', 'To the front or back'], layersKeys: ['Bild auf, Bild ab', 'Page Up, Page Down'],
    write: ['Text schreiben', 'Write text'], writeKeys: ['Doppelklick', 'Double-click'],
    color: ['Farbe und Größe', 'Colour and size'], colorKeys: ['1 bis 8, S, M und L', '1 to 8, S, M and L'],
    undo: ['Rückgängig und wiederholen', 'Undo and redo'], undoKeys: ['Strg+Z, Strg+Y', 'Ctrl+Z, Ctrl+Y'],
  });
  const rows = ['move', 'zoom', 'all', 'more', 'next', 'nudge', 'twin', 'straight', 'layers', 'write', 'color', 'undo'] as const;
</script>

<Modal title={t('title')} {onclose}>
  <dl>{#each rows as row (row)}<dt>{t(row)}</dt><dd>{t(`${row}Keys`)}</dd>{/each}</dl>
  {#snippet actions()}<Button variant="primary" onclick={onclose}>{t('done')}</Button>{/snippet}
</Modal>

<style>
  dl { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 9px 22px; margin: 0; max-height: 60vh; overflow-y: auto; }
  dt { font-weight: 600; }
  dd { margin: 0; color: var(--muted); }
</style>
