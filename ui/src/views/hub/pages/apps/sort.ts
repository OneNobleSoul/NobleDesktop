import { fold } from '$lib/tools/fuzzy';
import type { InstalledApp } from '$lib/types';

export type AppOrder = 'size' | 'name' | 'date';

/** Installed programs that match the search, in the wanted order. Unknown sizes and dates go last. */
export function listApps(apps: readonly InstalledApp[], query: string, order: AppOrder): InstalledApp[] {
  const words = fold(query).split(/\s+/).filter(Boolean);
  const byName = (a: InstalledApp, b: InstalledApp) => a.name.localeCompare(b.name, undefined, { sensitivity: 'base', numeric: true });
  return apps
    .filter((a) => {
      const text = fold(`${a.name} ${a.publisher}`);
      return words.every((w) => text.includes(w));
    })
    .sort((a, b) => (order === 'size' ? b.bytes - a.bytes : order === 'date' ? b.installedAt.localeCompare(a.installedAt) : 0) || byName(a, b));
}
