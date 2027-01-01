import { describe, expect, it } from 'vitest';
import type { Wallpaper } from '$lib/types';
import { blurScale, type Layer, layerKey, markReady, objectFit, pointerIn, settle, stack } from './layers';

const base: Wallpaper = { kind: 'scene', scene: 'aurora', path: '', fit: 'cover', speed: 1, seed: 1, dim: 0, blur: 0, parallax: true };
const image = (path: string): Wallpaper => ({ ...base, kind: 'image', path });

describe('layerKey', () => {
  it('is shared by all scenes, which fade into each other by themselves', () => {
    expect(layerKey(base)).toBe(layerKey({ ...base, scene: 'ocean', seed: 5 }));
  });

  it('differs per file and falls back to the plain colour without one', () => {
    expect(layerKey(image('a.png'))).not.toBe(layerKey(image('b.png')));
    expect(layerKey(image(''))).toBe('color');
  });
});

describe('stack', () => {
  it('changes settings inside the running layer', () => {
    const first = stack([], base, 1);
    const next = stack(first, { ...base, scene: 'ocean' }, 2);
    expect(next).toHaveLength(1);
    expect(next[0]).toMatchObject({ id: 1, wallpaper: { scene: 'ocean' } });
  });

  it('keeps the old picture until the new one has faded in', () => {
    let layers: Layer[] = markReady(stack([], base, 1), 1);
    layers = stack(layers, image('a.png'), 2);
    expect(layers.map((l) => [l.id, l.ready])).toEqual([[1, true], [2, false]]);
    layers = settle(markReady(layers, 2), 2);
    expect(layers.map((l) => l.id)).toEqual([2]);
  });

  it('drops pictures that were replaced before they appeared', () => {
    let layers = markReady(stack([], base, 1), 1);
    layers = stack(layers, image('a.png'), 2);
    layers = stack(layers, image('b.png'), 3);
    expect(layers.map((l) => l.id)).toEqual([1, 3]);
  });

  it('ignores the end of a fade whose layer is gone or has something on top', () => {
    let layers = markReady(stack([], base, 1), 1);
    layers = markReady(stack(layers, image('a.png'), 2), 2);
    layers = stack(layers, image('b.png'), 3);
    expect(settle(layers, 2).map((l) => l.id)).toEqual([2, 3]);
    expect(settle(layers, 9)).toBe(layers);
  });
});

describe('blurScale', () => {
  it('keeps full resolution without blur and never goes below a tenth', () => {
    expect(blurScale(0)).toBe(1);
    expect(blurScale(6)).toBe(0.5);
    expect(blurScale(60)).toBe(0.1);
  });
});

describe('objectFit', () => {
  it('translates the names of the settings to CSS', () => {
    expect((['cover', 'contain', 'stretch', 'center'] as const).map(objectFit)).toEqual(['cover', 'contain', 'fill', 'none']);
  });
});

describe('pointerIn', () => {
  it('returns fractions of the monitor', () => {
    expect(pointerIn(480, 270, 1920, 1080)).toEqual({ x: 0.25, y: 0.25 });
  });

  it('ignores pointers on other monitors', () => {
    expect(pointerIn(-1, -1, 1920, 1080)).toBeNull();
    expect(pointerIn(2000, 5, 1920, 1080)).toBeNull();
    expect(pointerIn(5, 5, 0, 0)).toBeNull();
  });
});
