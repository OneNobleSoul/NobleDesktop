import { flushSync, mount, unmount } from 'svelte';
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import { defaultSettings } from '../defaults';
import { app } from '../state/app.svelte';
import { WIDGET_KINDS, widgetDef, widgetDefs } from './registry';
import WidgetFrame from './WidgetFrame.svelte';

beforeAll(() => {
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal('IntersectionObserver', class { observe() {} unobserve() {} disconnect() {} });
  HTMLCanvasElement.prototype.getContext = (() => null) as never;
});
afterAll(() => vi.unstubAllGlobals());
afterEach(() => (document.body.innerHTML = ''));

async function show(kind: string, interactive: boolean): Promise<{ text: string; close: () => void }> {
  const { size } = widgetDef(kind)!;
  const widget = { id: 'w', kind, monitor: 0, x: 0, y: 0, ...size, config: {} };
  const frame = mount(WidgetFrame, { target: document.body, props: { widget, interactive, material: 'flat', radius: 12 } });
  await vi.waitFor(() => expect(document.querySelector('.content')?.childElementCount).toBeGreaterThan(0), { timeout: 8000 });
  await new Promise((done) => setTimeout(done, 20));
  flushSync();
  return { text: document.querySelector('.content')?.textContent?.trim() ?? '', close: () => void unmount(frame) };
}

it('knows every kind exactly once', () => {
  expect(widgetDefs.map((d) => d.kind).sort()).toEqual([...WIDGET_KINDS].sort());
});

describe.each([...WIDGET_KINDS])('%s', (kind) => {
  it('has sensible sizes and complete texts', () => {
    const { min, size, max, name, description, config } = widgetDef(kind)!;
    expect(min.w <= size.w && size.w <= max.w && min.h <= size.h && size.h <= max.h).toBe(true);
    for (const text of [name, description, ...config.map((f) => f.label)]) expect(text).toMatchObject({ de: expect.stringMatching(/\S/), en: expect.stringMatching(/\S/) });
    expect(new Set(config.map((f) => f.key)).size).toBe(config.length);
  });

  it('draws sample content', async () => {
    app.settings = defaultSettings();
    const { text, close } = await show(kind, false);
    if (kind !== 'analogClock' && kind !== 'photo') expect(text).not.toBe('');
    close();
  });

  it('shows live data and cleans up', async () => {
    app.settings = defaultSettings();
    const { close } = await show(kind, true);
    expect(document.body.textContent).not.toMatch(/undefined|NaN|\[object/);
    close();
    expect(document.body.children).toHaveLength(0);
  });
});
