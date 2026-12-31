import type { DiskNode } from '$lib/types';

/** Name the backend gives to the summed up rest of a folder. */
export const REST = '…';

export interface Crumb { name: string; path: string }

/** Way from the scanned folder down to `path`. */
export function crumbs(root: string, path: string): Crumb[] {
  const separator = root.includes('/') && !root.includes('\\') ? '/' : '\\';
  const base = root.length > 1 ? root.replace(/[\\/]+$/, '') : root;
  const first: Crumb = { name: base.split(/[\\/]/).pop() || base, path: root };
  if (!path.toLowerCase().startsWith(base.toLowerCase())) return [first];
  const parts = path.slice(base.length).split(/[\\/]/).filter(Boolean);
  return [first, ...parts.map((name, i) => ({ name, path: [base === '/' ? '' : base, ...parts.slice(0, i + 1)].join(separator) }))];
}

/** Largest first, the rest always at the end. */
export const bySize = (nodes: readonly DiskNode[]): DiskNode[] =>
  nodes.filter((n) => n.bytes > 0).sort((a, b) => Number(a.name === REST) - Number(b.name === REST) || b.bytes - a.bytes);
