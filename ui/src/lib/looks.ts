// Built-in looks live as JSON files in /looks. The app embeds the same files.
import type { Look } from './types';
import { defaultSettings } from './defaults';
import { mergePatch } from './util/merge';

const files = import.meta.glob<Partial<Look>>('../../../looks/*.json', { eager: true, import: 'default' });

export function builtinLooks(): Look[] {
  const base = defaultSettings().appearance;
  return Object.entries(files)
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([, raw]) => ({
      format: 1, id: raw.id ?? '', name: raw.name ?? '', description: raw.description ?? '', author: raw.author ?? '',
      tags: raw.tags ?? [], builtin: true, appearance: mergePatch(base, raw.appearance ?? {}),
    }));
}
