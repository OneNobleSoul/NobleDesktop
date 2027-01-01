// What the desktop panel shows, and what can be pinned from there.
import { fuzzy } from '$lib/tools/fuzzy';
import type { DesktopItem, PinnedApp } from '$lib/types';

/** The recycle bin is no file, so it has no path. */
export type Tile = DesktopItem | { kind: 'bin'; name: string; path: '' };

/** Best matches first. Without a query the order stays. */
export const findTiles = (tiles: Tile[], query: string): Tile[] =>
  tiles
    .map((tile) => ({ tile, match: fuzzy(query, tile.name) }))
    .filter((x) => x.match)
    .sort((a, b) => b.match!.score - a.match!.score)
    .map((x) => x.tile);

/** The dock starts programs and links from drives of this PC, see `launch` in apps.rs. */
export const canPin = (tile: Tile, pinned: readonly PinnedApp[]): boolean =>
  tile.kind === 'program' &&
  /^[a-z]:\\.*\.(exe|lnk)$/i.test(tile.path) &&
  // The same program may be pinned from the start menu, with another target.
  !pinned.some((p) => p.target.toLowerCase() === tile.path.toLowerCase() || p.name.toLowerCase() === tile.name.toLowerCase());
