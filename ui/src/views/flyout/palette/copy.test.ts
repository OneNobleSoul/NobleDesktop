import { beforeEach, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { toolbox } from '$lib/tools/toolbox';
import { Copier } from './copy.svelte';

const call = vi.hoisted(() => vi.fn());
vi.mock('$lib/ipc', () => ({ call }));
const writeText = vi.fn();

beforeEach(() => {
  vi.stubGlobal('navigator', { language: 'de', clipboard: { writeText } });
  call.mockReset().mockResolvedValue(undefined);
  writeText.mockReset().mockResolvedValue(undefined);
  toasts.length = 0;
});

const rows = async (id: string) => (await toolbox.find((t) => t.id === id)!.run(id === 'password' ? '16' : 'text', { now: 0, locale: 'de' })).rows;

it('copies passwords and the PIN past the clipboard history', async () => {
  const copier = new Copier();
  const secrets = await rows('password');
  for (const row of secrets) expect(await copier.copy('a', row)).toBe(true);
  expect(call.mock.calls).toEqual(secrets.map((row) => ['copy_secret', { text: row.value }]));
  expect(writeText).not.toHaveBeenCalled();
  copier.destroy();
});

it('copies everything else as usual', async () => {
  const copier = new Copier();
  for (const id of ['uuid', 'sha256']) for (const row of await rows(id)) await copier.copy('a', row);
  await copier.copy('b', { label: 'x', value: '1.000', copy: '1000' });
  expect(writeText).toHaveBeenCalledTimes(4);
  expect(writeText).toHaveBeenLastCalledWith('1000');
  expect(copier.done).toBe('b');
  expect(call).not.toHaveBeenCalled();
  copier.destroy();
});

it('says when a password could not be copied', async () => {
  call.mockRejectedValue(new Error('busy'));
  const copier = new Copier();
  expect(await copier.copy('a', { label: 'x', value: 'geheim', secret: true })).toBe(false);
  expect(copier.done).toBeNull();
  expect(toasts).toHaveLength(1);
});
