// Checks every file in /looks: known ids, readable colours, and widgets that fit on common screens.
import { describe, expect, it } from 'vitest';
import { overlaps, toRect } from '../../views/desk/layout';
import { SKIN_IDS } from '../companion/skins';
import { builtinLooks } from '../looks';
import { SCENE_IDS } from '../scenes';
import { contrast } from '../theme';
import { CURSOR_SHAPES, EFFECTS, MATERIALS, type LocalText, type Look } from '../types';
import { widgetDef } from '../widgets/registry';

const looks = builtinLooks();
const files = Object.keys(import.meta.glob('../../../../looks/*.json')).map((path) => path.split('/').at(-1)!).sort();
const texts = (text: LocalText): string[] => (typeof text === 'string' ? [text] : [text.de, text.en]);

/** Work areas: full HD without and with a taskbar, a small laptop, and a large screen. */
const SCREENS = [{ w: 1920, h: 1080 }, { w: 1920, h: 1032 }, { w: 1366, h: 768 }, { w: 2560, h: 1440 }];
const DOCK = 110;
const ICONS = 110;

const rects = (look: Look, screen: { w: number; h: number }) =>
  look.appearance.widgets.map((w) => ({ id: w.id, ...toRect(w, { x: 0, y: 0, ...screen }) }));

describe('built-in looks', () => {
  it('are 24, numbered like their ids, and unique', () => {
    expect(looks).toHaveLength(24);
    looks.forEach((look, i) => expect(files[i]).toBe(`${String(i + 1).padStart(2, '0')}-${look.id}.json`));
    expect(new Set(looks.map((l) => l.id)).size).toBe(24);
    expect(new Set(looks.flatMap((l) => texts(l.name))).size).toBeGreaterThanOrEqual(24);
  });

  it('offer enough light looks and every material and font', () => {
    expect(looks.filter((l) => l.appearance.palette.scheme === 'light').length).toBeGreaterThanOrEqual(8);
    expect(new Set(looks.map((l) => l.appearance.surface.material)).size).toBe(MATERIALS.length);
    expect(new Set(looks.map((l) => l.appearance.surface.font)).size).toBe(5);
    expect(new Set(looks.map((l) => l.appearance.wallpaper.scene)).size).toBe(24);
  });

  it('leave the left edge free for desktop icons in at least half of the looks', () => {
    const free = looks.filter((look) => rects(look, SCREENS[0]!).every((r) => r.x >= ICONS));
    expect(free.length).toBeGreaterThanOrEqual(12);
  });
});

describe.each(looks.map((look) => [look.id, look] as const))('look %s', (_, look) => {
  const { wallpaper, palette, surface, effects, companion, cursor, dock, widgets } = look.appearance;

  it('has texts in both languages and names its parts correctly', () => {
    expect(look.id).toMatch(/^[a-z0-9-]{1,48}$/);
    for (const text of [look.name, look.description]) for (const t of texts(text)) expect(t.length).toBeGreaterThan(2);
    for (const t of [...texts(look.name), ...texts(look.description)]) expect(t).not.toMatch(/[!–—]/);
    expect(look.author).toBe('OneNobleSoul');
    expect(look.tags).toContain(palette.scheme);
    expect(SCENE_IDS).toContain(wallpaper.scene);
    expect(SKIN_IDS).toContain(companion.skin);
    expect(MATERIALS).toContain(surface.material);
    expect(EFFECTS).toContain(effects.kind);
    expect(CURSOR_SHAPES).toContain(cursor.shape);
  });

  it('has readable colours', () => {
    for (const value of Object.values(palette).slice(1)) expect(value).toMatch(/^#[0-9a-f]{6}$/);
    for (const ground of [palette.surface, palette.bg]) {
      expect(contrast(palette.text, ground)).toBeGreaterThanOrEqual(7);
      expect(contrast(palette.muted, ground)).toBeGreaterThanOrEqual(4.5);
    }
  });

  it('stays inside of the allowed ranges', () => {
    const inside = (value: number, min: number, max: number) => {
      expect(value).toBeGreaterThanOrEqual(min);
      expect(value).toBeLessThanOrEqual(max);
    };
    inside(wallpaper.speed, 0, 3);
    inside(wallpaper.dim, 0, 1);
    inside(wallpaper.blur, 0, 60);
    inside(surface.radius, 0, 40);
    inside(surface.opacity, 0, 1);
    inside(effects.intensity, 0, 1);
    inside(effects.wind, -1, 1);
    inside(companion.size, 0.5, 2.5);
    inside(cursor.size, 24, 96);
    inside(dock.iconSize, 28, 80);
  });

  it('has 4 to 7 known widgets with sizes and options they support', () => {
    expect(widgets.length).toBeGreaterThanOrEqual(4);
    expect(widgets.length).toBeLessThanOrEqual(7);
    expect(new Set(widgets.map((w) => w.id)).size).toBe(widgets.length);
    for (const w of widgets) {
      const def = widgetDef(w.kind);
      expect(def, w.kind).toBeDefined();
      if (!def) continue;
      expect(w.w).toBeGreaterThanOrEqual(def.min.w);
      expect(w.h).toBeGreaterThanOrEqual(def.min.h);
      expect(w.w).toBeLessThanOrEqual(def.max.w);
      expect(w.h).toBeLessThanOrEqual(def.max.h);
      for (const [key, value] of Object.entries(w.config)) {
        const field = def.config.find((f) => f.key === key);
        expect(field, `${w.kind}.${key}`).toBeDefined();
        if (field?.type === 'choice') expect(field.options.map((o) => o.value)).toContain(value);
        else expect(typeof value).toBe(typeof field?.default);
      }
    }
  });

  it.each(SCREENS)('fits on $w x $h without overlaps and leaves room for the dock', (screen) => {
    const list = rects(look, screen);
    for (const [i, a] of list.entries()) {
      const w = widgets[i]!;
      expect(a.x, `${a.id} is pushed back from the right edge`).toBe(Math.round(w.x * screen.w));
      expect(a.y + a.h, `${a.id} reaches into the dock`).toBeLessThanOrEqual(screen.h - DOCK);
      for (const b of list.slice(i + 1)) expect(overlaps(a, b, 6), `${a.id} and ${b.id}`).toBe(false);
    }
  });
});
