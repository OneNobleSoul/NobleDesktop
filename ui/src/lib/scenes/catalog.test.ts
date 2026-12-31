import { describe, expect, it } from 'vitest';
import { catalog, SCENE_IDS, sceneSource } from './catalog';
import { scenes } from './index';
import { fragmentSource } from './prelude';
import { stillKey } from './still';
import { CYCLE } from './time';
import { SCENE_TAGS } from './types';

describe('catalog', () => {
  it('offers every scene exactly once', () => {
    expect(scenes.map((s) => s.id)).toEqual([...SCENE_IDS]);
    expect(new Set(SCENE_IDS).size).toBe(34);
    expect(new Set(scenes.map((s) => JSON.stringify(s.name))).size).toBe(34);
  });

  it.each(SCENE_IDS.map((id) => [id, catalog[id]] as const))('%s has texts, tags and a complete shader', (_, scene) => {
    for (const text of [scene.name.de, scene.name.en]) expect(text).toMatch(/^[A-ZÄÖÜ][^!]{2,30}$/);
    expect(scene.tags.length).toBeGreaterThan(0);
    for (const tag of scene.tags) expect(SCENE_TAGS).toContain(tag);
    expect(scene.glsl).toContain('vec3 scene(vec2 uv, vec2 p, float t)');
    expect(scene.glsl.split('{').length).toBe(scene.glsl.split('}').length);
    expect(scene.still ?? 0).toBeLessThan(CYCLE);
  });

  it('shows the first scene for ids it does not know', () => {
    expect(sceneSource('toString')).toBe(catalog.aurora);
    expect(sceneSource('ocean')).toBe(catalog.ocean);
  });
});

describe('fragmentSource', () => {
  it('starts with the version line, as WebGL2 requires', () => {
    expect(fragmentSource(catalog.silk.glsl).startsWith('#version 300 es\n')).toBe(true);
  });
});

describe('stillKey', () => {
  const palette = { scheme: 'dark', bg: '#000000', surface: '#111111', text: '#ffffff', muted: '#888888', accent: '#ff0000', accent2: '#00ff00' } as const;
  const base = { scene: 'ocean', seed: 1, palette };

  it('is the same for equal pictures', () => {
    expect(stillKey(base, 320, 180, 5)).toBe(stillKey({ ...base, speed: 1, palette: { ...palette } }, 320, 180, 5));
  });

  it('differs as soon as anything visible differs', () => {
    const keys = [
      stillKey(base, 320, 180, 5), stillKey(base, 180, 320, 5), stillKey(base, 320, 180, 6),
      stillKey({ ...base, seed: 2 }, 320, 180, 5), stillKey({ ...base, speed: 2 }, 320, 180, 5), stillKey({ ...base, scene: 'dunes' }, 320, 180, 5),
      stillKey({ ...base, palette: { ...palette, accent2: '#0000ff' } }, 320, 180, 5),
    ];
    expect(new Set(keys).size).toBe(keys.length);
  });
});
