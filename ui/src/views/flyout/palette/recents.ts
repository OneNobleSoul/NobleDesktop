// How often palette entries were used. Stays in the storage of the webview, never leaves the PC.
const KEY = 'palette-uses';
const LIMIT = 60;

export type Uses = Record<string, number>;

export function addUse(uses: Uses, id: string): Uses {
  const next = { ...uses, [id]: (uses[id] ?? 0) + 1 };
  const ids = Object.keys(next);
  if (ids.length <= LIMIT) return next;
  const rarest = ids.filter((k) => k !== id).sort((a, b) => next[a]! - next[b]!)[0]!;
  delete next[rarest];
  return next;
}

export function readUses(): Uses {
  try {
    const value: unknown = JSON.parse(localStorage.getItem(KEY) ?? '{}');
    if (typeof value !== 'object' || value === null) return {};
    return Object.fromEntries(Object.entries(value).filter((e): e is [string, number] => typeof e[1] === 'number'));
  } catch {
    return {};
  }
}

export function countUse(id: string): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(addUse(readUses(), id)));
  } catch {
    // Without storage the order simply stays the same.
  }
}
