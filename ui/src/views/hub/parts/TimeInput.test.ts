import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import TimeInput from './TimeInput.svelte';

it.each([
  ['date', '2027-05-01', [['']]],
  ['time', '08:00', []],
  ['datetime-local', '2027-05-01T08:00', []],
] as const)('passes on an empty field only for a date: %s', async (type, value, expected) => {
  const onchange = vi.fn();
  const field = mount(TimeInput, { target: document.body, props: { label: 'x', value, type, onchange } });
  flushSync();
  const input = document.querySelector('input')!;
  input.value = '';
  input.dispatchEvent(new Event('change', { bubbles: true }));
  expect(onchange.mock.calls).toEqual(expected);
  await unmount(field);
});
