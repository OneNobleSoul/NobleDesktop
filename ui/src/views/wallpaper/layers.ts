import type { Fit, Wallpaper } from '$lib/types';

/** One picture in the stack. The newest lies on top and fades in as soon as it has something to show. */
export interface Layer {
  id: number;
  key: string;
  ready: boolean;
  wallpaper: Wallpaper;
}

/** A new key means a new layer. Everything else about a wallpaper changes inside the running layer. */
export function layerKey(w: Wallpaper): string {
  if (w.kind === 'image' || w.kind === 'video') return w.path ? `${w.kind}:${w.path}` : 'color';
  return w.kind;
}

/** Puts a wallpaper on top. Layers that never became visible are dropped. */
export function stack(layers: Layer[], wallpaper: Wallpaper, id: number): Layer[] {
  const key = layerKey(wallpaper);
  const top = layers.at(-1);
  if (top?.key === key) return layers.map((l) => (l === top ? { ...l, wallpaper } : l));
  return [...layers.filter((l) => l.ready), { id, key, ready: false, wallpaper }];
}

export const markReady = (layers: Layer[], id: number): Layer[] => layers.map((l) => (l.id === id ? { ...l, ready: true } : l));

/** Removes everything below a layer that has finished fading in. */
export function settle(layers: Layer[], id: number): Layer[] {
  const from = layers.findIndex((l) => l.id === id);
  return from > 0 ? layers.slice(from) : layers;
}

/** A blurred picture hides its details, so the scene is calculated with fewer pixels. */
export const blurScale = (blur: number): number => (blur <= 3 ? 1 : Math.max(0.1, 3 / blur));

export const objectFit = (fit: Fit): 'cover' | 'contain' | 'fill' | 'none' =>
  ({ cover: 'cover', contain: 'contain', stretch: 'fill', center: 'none' } as const)[fit];

export interface Point { x: number; y: number }

/** Pointer as fraction of the monitor, or null when it is somewhere else. */
export function pointerIn(x: number, y: number, width: number, height: number): Point | null {
  if (width <= 0 || height <= 0 || x < 0 || y < 0 || x > width || y > height) return null;
  return { x: x / width, y: y / height };
}
