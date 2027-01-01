import { expect, it } from 'vitest';
import { HUB } from './desktop';
import { Windows } from './windows.svelte';

const area = { x: 0, y: 0, w: 1280, h: 648 };
const screen = { x: 0, y: 0, w: 1280, h: 720 };

it('lets a maximized window reach below a floating dock and puts it back', () => {
  const windows = new Windows(() => area, () => screen);
  windows.openHub();
  const [before] = windows.frames(false);
  expect(before!.rect.y + before!.rect.h).toBeLessThanOrEqual(area.h);
  windows.maximize(HUB);
  windows.move(HUB, 300, 300);
  expect(windows.frames(false)[0]).toMatchObject({ maximized: true, rect: screen });
  windows.maximize(HUB);
  expect(windows.frames(false)).toEqual([before]);
});
