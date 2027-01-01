import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import VolumeRow from './VolumeRow.svelte';

const onvolume = vi.fn();
let row: Record<string, unknown>;
beforeEach(() => {
  app.settings = defaultSettings();
  onvolume.mockReset();
  row = mount(VolumeRow, { target: document.body, props: { name: 'Lautsprecher', volume: 0.5, muted: false, onvolume, onmute: () => {} } });
  flushSync();
});
afterEach(() => unmount(row));

/** True when the list below may scroll. */
function wheel(on: string, at: number): boolean {
  const event = new WheelEvent('wheel', { deltaY: 100, bubbles: true, cancelable: true });
  Object.defineProperty(event, 'timeStamp', { value: at });
  return document.querySelector(on)!.dispatchEvent(event);
}

it('leaves the wheel to the list, except on the slider', () => {
  expect(wheel('.name', 1000)).toBe(true);
  expect(onvolume).not.toHaveBeenCalled();
  expect(wheel('input', 5000)).toBe(false);
  expect(onvolume).toHaveBeenCalledWith(0.48);
});

it('does not let a slider take over that arrives below the pointer', () => {
  wheel('.name', 10_000);
  expect(wheel('input', 10_100)).toBe(true);
  expect(wheel('input', 10_300)).toBe(true);
  expect(onvolume).not.toHaveBeenCalled();
  expect(wheel('input', 11_000)).toBe(false);
});
