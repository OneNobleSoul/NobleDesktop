import { SCENE_IDS } from '$lib/scenes';

export type Cover = { kind: 'scene'; scene: string; seed: number } | { kind: 'file'; path: string };

/** Null when there is no cover, or one this version cannot read. */
export function parseCover(cover: string): Cover | null {
  if (cover.startsWith('file:')) return cover.length > 5 ? { kind: 'file', path: cover.slice(5) } : null;
  const m = /^scene:([\w-]+):(\d{1,12})$/.exec(cover);
  return m && { kind: 'scene', scene: m[1]!, seed: +m[2]! };
}

export const sceneCover = (scene: string, seed: number): string => `scene:${scene}:${seed}`;
export const fileCover = (path: string): string => `file:${path}`;

const SEEDS = 9999;

/** Cover of a new plan. The same id always gets the same picture. */
export function autoCover(id: string): string {
  let hash = 0x811c9dc5;
  for (let i = 0; i < id.length; i++) hash = Math.imul(hash ^ id.charCodeAt(i), 0x01000193) >>> 0;
  return sceneCover(SCENE_IDS[hash % SCENE_IDS.length]!, 1 + (Math.floor(hash / SCENE_IDS.length) % SEEDS));
}

/** Another seed than the given one. `random` is a number from 0 up to 1. */
export const otherSeed = (seed: number, random = Math.random()): number => ((seed + Math.floor(random * (SEEDS - 1))) % SEEDS) + 1;
