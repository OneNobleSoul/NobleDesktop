import { expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { maximizedOf, maximizedPatch } from './maximized';

it('lets the dock float until the user chooses something else', () => {
  expect(maximizedOf(defaultSettings().dock)).toBe('below');
});

it('reads back every choice', () => {
  for (const choice of ['below', 'end', 'hide'] as const) expect(maximizedOf({ autohide: true, reserve: true, ...maximizedPatch(choice) })).toBe(choice);
});

it('keeps the choice behind a dock that hides itself', () => {
  const hidden = { ...defaultSettings().dock, ...maximizedPatch('end'), ...maximizedPatch('hide') };
  expect(maximizedOf({ ...hidden, autohide: false })).toBe('end');
});
