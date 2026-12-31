<script lang="ts">
  import type { FileHit } from '$lib/types';
  import { changed, hitGlyph, mark, place, shownName, sizeOf } from './files';
  import Marked from './Marked.svelte';
  import Row from './Row.svelte';

  interface Props {
    file: FileHit;
    /** Words of the query, see `wordsOf`. */
    words: string[];
    searched: string[];
    id: string;
    selected: boolean;
    onselect: () => void;
    onrun: () => void;
    ondrag: () => void;
  }
  let { file, words, searched, id, selected, onselect, onrun, ondrag }: Props = $props();

  const Glyph = $derived(hitGlyph(file));
  const name = $derived(shownName(file));
  const folder = $derived(place(file, searched));
  const inName = $derived(mark(name, words));
</script>

<Row {id} {selected} title={file.path} {onselect} {onrun} {ondrag}>
  <span class={['icon', { folder: file.kind === 'folder' }]}><Glyph /></span>
  <span class="text">
    <strong><Marked text={name} ranges={inName.ranges} /></strong>
    <small><Marked text={folder} ranges={mark(folder, inName.rest).ranges} /></small>
  </span>
  <span class="facts"><span>{changed(file, Date.now())}</span><small>{sizeOf(file)}</small></span>
</Row>

<style>
  .icon { display: grid; place-items: center; }
  .icon > :global(svg) { width: 21px; height: 21px; stroke-width: 1.7; }
  .folder > :global(svg) { color: var(--accent); fill: rgb(var(--accent-rgb) / 0.22); }
  .text, .facts { display: grid; gap: 1px; min-width: 0; line-height: 1.25; }
  strong, .text small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { font-size: 14.5px; font-weight: 550; }
  small { font-size: 12.5px; color: var(--muted); }
  .facts { justify-items: end; align-self: center; font-size: 12.5px; color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }
</style>
