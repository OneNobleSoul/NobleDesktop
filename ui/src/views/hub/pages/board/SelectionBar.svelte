<script lang="ts">
  // Actions for what is selected. Floats above the selection, or below it when there is no space.
  import BringToFront from '@lucide/svelte/icons/bring-to-front';
  import Copy from '@lucide/svelte/icons/copy';
  import CopyPlus from '@lucide/svelte/icons/copy-plus';
  import Download from '@lucide/svelte/icons/download';
  import Globe from '@lucide/svelte/icons/globe';
  import ImageUpscale from '@lucide/svelte/icons/image-upscale';
  import Scissors from '@lucide/svelte/icons/scissors';
  import SendToBack from '@lucide/svelte/icons/send-to-back';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import IconButton from '$lib/components/IconButton.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { OpenBoard } from './openboard.svelte';
  import { around, boxOf, isImage, toScreen, type ImageItem, type Size } from './geometry';

  export type PictureAction = 'save' | 'copy' | 'cutout' | 'enlarge' | 'source';
  interface Props {
    board: OpenBoard;
    size: Size;
    jobs: ReadonlyMap<string, string>;
    onpicture: (item: ImageItem, action: PictureAction) => void;
    onduplicate: () => void;
  }
  let { board, size, jobs, onpicture, onduplicate }: Props = $props();
  const t = translator({
    label: ['Auswahl', 'Selection'],
    save: ['Bild speichern', 'Save picture'], copy: ['Bild kopieren', 'Copy picture'],
    cutout: ['Hintergrund entfernen', 'Remove background'], enlarge: ['Vergrößern und schärfen', 'Enlarge and sharpen'],
    source: ['Seite im Browser öffnen', 'Open page in the browser'],
    duplicate: ['Verdoppeln', 'Duplicate'], front: ['Nach vorn', 'Bring to front'], back: ['Nach hinten', 'Send to back'], remove: ['Löschen', 'Delete'],
    ctrl: ['Strg', 'Ctrl'], up: ['Bild auf', 'Page Up'], down: ['Bild ab', 'Page Down'], del: ['Entf', 'Del'],
  });

  const picture = $derived(board.chosen.length === 1 && isImage(board.chosen[0]!) ? board.chosen[0] : undefined);
  const busy = $derived(picture !== undefined && jobs.has(picture.id));
  const area = $derived(around(board.chosen.map(boxOf)));
  let width = $state(0);

  const HEIGHT = 42;
  const TOP = 62;
  /** In a narrow window colours and zoom lie on top of each other. */
  const bottom = $derived(size.w <= 760 ? 120 : 66);
  const place = $derived.by(() => {
    if (!area) return undefined;
    const { x, y } = toScreen(board.view, size, area);
    const [w, h] = [area.w * board.view.zoom, area.h * board.view.zoom];
    if (x > size.w || y > size.h || x + w < 0 || y + h < 0) return undefined;
    const above = y - HEIGHT - 16;
    const below = y + h + 16;
    const top = above >= TOP ? above : below + HEIGHT <= size.h - bottom ? below : TOP;
    const left = Math.min(size.w - width - 12, Math.max(64, x + w / 2 - width / 2));
    return { left: Math.round(left), top: Math.round(top) };
  });
</script>

{#if place}
  <div class="bar" role="toolbar" aria-label={t('label')} bind:offsetWidth={width} style:transform="translate({place.left}px, {place.top}px)" style:visibility={width ? 'visible' : 'hidden'}>
    {#if picture}
      <IconButton label={t('save')} onclick={() => onpicture(picture, 'save')}><Download /></IconButton>
      <IconButton label={t('copy')} onclick={() => onpicture(picture, 'copy')}><Copy /></IconButton>
      <IconButton label={t('cutout')} disabled={busy} onclick={() => onpicture(picture, 'cutout')}><Scissors /></IconButton>
      <IconButton label={t('enlarge')} disabled={busy} onclick={() => onpicture(picture, 'enlarge')}><ImageUpscale /></IconButton>
      {#if picture.source}<IconButton label={t('source')} onclick={() => onpicture(picture, 'source')}><Globe /></IconButton>{/if}
      <hr />
    {/if}
    <IconButton label={t('duplicate')} title="{t('duplicate')} ({t('ctrl')}+D)" onclick={onduplicate}><CopyPlus /></IconButton>
    <IconButton label={t('front')} title="{t('front')} ({t('up')})" onclick={() => board.restack('front')}><BringToFront /></IconButton>
    <IconButton label={t('back')} title="{t('back')} ({t('down')})" onclick={() => board.restack('back')}><SendToBack /></IconButton>
    <hr />
    <IconButton label={t('remove')} title="{t('remove')} ({t('del')})" onclick={() => board.removeChosen()}><Trash2 /></IconButton>
  </div>
{/if}

<style>
  .bar { position: absolute; top: 0; left: 0; }
</style>
