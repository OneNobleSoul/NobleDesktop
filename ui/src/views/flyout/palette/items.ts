import type { Component } from 'svelte';
import { fuzzy } from '$lib/tools/fuzzy';
import type { Palette } from '$lib/types';

export type ItemKind = 'window' | 'app' | 'look' | 'page' | 'action' | 'tool' | 'save';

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
  /** Resolves to `stay` when the palette should remain open. */
  run: () => void | Promise<unknown> | 'stay';
}

export interface Hit { item: PaletteItem; ranges: [number, number][] }

/** Small preferences between kinds, only relevant for similar matches. */
const BIAS: Partial<Record<ItemKind, number>> = { window: 6, app: 5, action: 4, page: 1 };

/** Best matches first. `uses` counts how often an entry was chosen. */
export function rank(items: PaletteItem[], query: string, uses: Record<string, number>, limit: number): Hit[] {
  const hits: (Hit & { score: number })[] = [];
  for (const item of items) {
    const byName = fuzzy(query, item.name);
    const hidden = byName ? null : fuzzy(query, `${item.name} ${item.detail ?? ''} ${item.keywords ?? ''}`);
    const score = byName ? byName.score : hidden && hidden.score > 40 ? hidden.score * 0.55 : null;
    if (score === null) continue;
    hits.push({ item, ranges: byName?.ranges ?? [], score: score + (BIAS[item.kind] ?? 0) + Math.min(12, (uses[item.id] ?? 0) * 3) });
  }
  return hits.sort((a, b) => b.score - a.score || a.item.name.localeCompare(b.item.name)).slice(0, limit);
}

/** What the palette offers before anything is typed: the favourites, then useful starts. */
export function suggest(items: PaletteItem[], uses: Record<string, number>, defaults: string[], limit: number): Hit[] {
  const byId = new Map(items.map((i) => [i.id, i]));
  const favourites = Object.entries(uses).sort((a, b) => b[1] - a[1]).map(([id]) => id).filter((id) => byId.has(id)).slice(0, 4);
  return [...new Set([...favourites, ...defaults])].flatMap((id) => byId.get(id) ?? []).slice(0, limit).map((item) => ({ item, ranges: [] }));
}
