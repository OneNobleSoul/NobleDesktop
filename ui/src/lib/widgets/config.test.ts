import { describe, expect, it } from 'vitest';
import { flag, readField, shownFields, text } from './config';
import { WIDGET_KINDS, widgetDef, widgetDefs, type ConfigField } from './registry';
import type { WidgetInstance } from '../types';

const widget = (kind: string, config: Record<string, unknown> = {}): WidgetInstance => ({ id: 'w', kind, monitor: 0, x: 0, y: 0, w: 100, h: 100, config });

describe('widget options', () => {
  it('fall back to the default when the stored value has the wrong type', () => {
    expect(flag(widget('clock', { seconds: 'yes' }), 'seconds')).toBe(false);
    expect(flag(widget('clock', { seconds: true }), 'seconds')).toBe(true);
    expect(text(widget('clock', { style: 'nope' }), 'style')).toBe('large');
    expect(text(widget('clock', { style: 'words' }), 'style')).toBe('words');
    expect(text(widget('unknown'), 'style')).toBe('');
  });

  it('clamp numbers', () => {
    const field: ConfigField = { key: 'n', type: 'number', label: 'n', default: 3, min: 1, max: 5 };
    expect(readField(field, { n: 9 })).toBe(5);
    expect(readField(field, { n: Number.NaN })).toBe(3);
  });
});

it('hides options that belong to another choice', () => {
  const { config } = widgetDef('photo')!;
  const keys = (values: Record<string, unknown>) => shownFields(config, values).map((f) => f.key);
  expect(keys({})).not.toContain('path2');
  expect(keys({ frame: 'polaroid' })).toContain('path2');
  expect(keys({ frame: 7 })).not.toContain('path2');
});

describe('registry', () => {
  it('describes every kind once, with a default size inside the limits', () => {
    expect(widgetDefs.map((d) => d.kind)).toEqual([...WIDGET_KINDS]);
    for (const d of widgetDefs) {
      for (const side of ['w', 'h'] as const) {
        expect(d.min[side], d.kind).toBeLessThanOrEqual(d.size[side]);
        expect(d.size[side], d.kind).toBeLessThanOrEqual(d.max[side]);
      }
      expect(new Set(d.config.map((f) => f.key)).size, d.kind).toBe(d.config.length);
    }
  });
});
