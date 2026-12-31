import type { Component } from 'svelte';
import File from '@lucide/svelte/icons/file';
import FileArchive from '@lucide/svelte/icons/file-archive';
import FileCode from '@lucide/svelte/icons/file-code';
import FileMusic from '@lucide/svelte/icons/file-music';
import FileSpreadsheet from '@lucide/svelte/icons/file-spreadsheet';
import FileText from '@lucide/svelte/icons/file-text';
import FileVideo from '@lucide/svelte/icons/file-video';
import Folder from '@lucide/svelte/icons/folder';
import Image from '@lucide/svelte/icons/image';
import type { ShelfItem } from '$lib/types';

const KINDS: [extensions: string, glyph: Component][] = [
  ['pdf doc docx odt rtf txt md pages', FileText],
  ['png jpg jpeg gif webp svg bmp heic avif tif tiff psd', Image],
  ['mp4 mkv mov avi webm m4v', FileVideo],
  ['mp3 wav flac ogg m4a aac opus', FileMusic],
  ['zip rar 7z tar gz iso', FileArchive],
  ['xls xlsx csv ods', FileSpreadsheet],
  ['js ts rs py cs java c cpp h html css json xml yml yaml toml sh ps1 svelte', FileCode],
];

export const extension = (name: string): string => (/\.([^.\\/]{1,12})$/.exec(name)?.[1] ?? '').toLowerCase();

export function fileGlyph(item: Pick<ShelfItem, 'name' | 'isDir'>): Component {
  if (item.isDir) return Folder;
  const own = extension(item.name);
  return (own && KINDS.find(([list]) => list.split(' ').includes(own))?.[1]) || File;
}

export interface Selection { ids: ReadonlySet<string>; /** Start of a range with Shift. */ anchor: string | null }

/** Selection after a click, with the rules of the Explorer. */
export function select(order: string[], before: Selection, id: string, keys: { toggle: boolean; range: boolean }): Selection {
  if (keys.range && before.anchor && order.includes(before.anchor)) {
    const [a, b] = [order.indexOf(before.anchor), order.indexOf(id)].sort((x, y) => x - y) as [number, number];
    const range = order.slice(a, b + 1);
    return { ids: new Set(keys.toggle ? [...before.ids, ...range] : range), anchor: before.anchor };
  }
  if (!keys.toggle) return { ids: new Set([id]), anchor: id };
  const ids = new Set(before.ids);
  if (!ids.delete(id)) ids.add(id);
  return { ids, anchor: id };
}

/** Next tile for an arrow key in a grid with `columns` columns. */
export function nextTile(key: string, at: number, count: number, columns: number): number | null {
  const delta = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: columns, ArrowUp: -columns }[key];
  if (delta === undefined) return null;
  const next = at + delta;
  return next >= 0 && next < count ? next : at;
}
