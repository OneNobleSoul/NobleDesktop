import type { Component } from 'svelte';
import { fold, fuzzy, type Match } from '$lib/tools/fuzzy';
import type { Palette } from '$lib/types';

export type ItemKind = 'window' | 'app' | 'look' | 'page' | 'action' | 'tool' | 'save' | 'snippet';

export interface PaletteItem {
  /** Stable, so used entries can be remembered. */
  id: string;
  kind: ItemKind;
  name: string;
  /** Second part of the row, also searched. */
  detail?: string;
  /** Searched, but not shown. */
  keywords?: string;
  icon: { app: string } | { glyph: Component } | { look: Palette };
  /** Key combination that does the same. */
  hotkey?: string;
  /** Changes the whole desktop. Nobody wants that by accident, so files always go first. */
  changesLook?: boolean;
  /** Resolves to `stay` when the palette should remain open. */
  run: () => void | Promise<unknown> | 'stay';
  /** What Ctrl+Enter does instead. */
  second?: { label: string; run: PaletteItem['run'] };
}

export interface Hit {
  item: PaletteItem;
  ranges: [number, number][];
  /** Files with a match go first: only a part of the entry matches and it was never used, or it changes the look. */
  weak?: boolean;
}

/** Below this score `fuzzy` has found letters instead of words. */
const WEAK = 40;
/** Below this score a hidden word was found inside of another one. */
const HIDDEN_WORD = 65;
/** Small preferences between kinds, only relevant for similar matches. */
const BIAS: Partial<Record<ItemKind, number>> = { window: 6, app: 5, action: 4, snippet: 3, page: 1 };

/** Whole parts only: the letters of a short word are somewhere in every longer text. */
function byKeywords(query: string, item: PaletteItem): Match | null {
  // The descriptions of looks are full of everyday words, so only the name counts.
  if (item.kind === 'look') return null;
  const text = `${item.name} ${item.detail ?? ''} ${item.keywords ?? ''}`;
  const folded = fold(text);
  return fold(query).split(' ').every((word) => folded.includes(word)) ? fuzzy(query, text) : null;
}

/** Best matches first. `uses` counts how often an entry was chosen. */
export function rank(items: PaletteItem[], query: string, uses: Record<string, number>, limit: number): Hit[] {
  const hits: (Hit & { score: number })[] = [];
  for (const item of items) {
    const byName = fuzzy(query, item.name);
    const hidden = byName ? null : byKeywords(query, item);
    const strong = byName ? byName.score >= WEAK : !!hidden && hidden.score >= HIDDEN_WORD;
    if ((!byName && !hidden) || (item.changesLook && !strong)) continue;
    const used = uses[item.id] ?? 0;
    const score = byName?.score ?? hidden!.score * 0.55;
    hits.push({ item, ranges: byName?.ranges ?? [], weak: item.changesLook || (!strong && !used), score: score + (BIAS[item.kind] ?? 0) + Math.min(12, used * 3) });
  }
  return hits.sort((a, b) => b.score - a.score || a.item.name.localeCompare(b.item.name)).slice(0, limit);
}

/** What the palette offers before anything is typed: the favourites, then useful starts. */
export function suggest(items: PaletteItem[], uses: Record<string, number>, defaults: string[], limit: number): Hit[] {
  const byId = new Map(items.map((i) => [i.id, i]));
  const favourites = Object.entries(uses).sort((a, b) => b[1] - a[1]).map(([id]) => id).filter((id) => byId.has(id)).slice(0, 4);
  return [...new Set([...favourites, ...defaults])].flatMap((id) => byId.get(id) ?? []).slice(0, limit).map((item) => ({ item, ranges: [] }));
}

/** Several windows of one program share an id. Later ones get a number. */
export function distinct(ids: string[]): string[] {
  const seen = new Map<string, number>();
  return ids.map((id) => {
    const n = seen.get(id) ?? 0;
    seen.set(id, n + 1);
    return n ? `${id}#${n}` : id;
  });
}
