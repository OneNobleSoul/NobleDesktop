import { afterAll, expect, it, vi } from 'vitest';

interface Sent { command: string; width?: number; answer: () => void; refuse: () => void }
const sent: Sent[] = [];
vi.stubGlobal('__TAURI_INTERNALS__', {
  invoke: (command: string, { width }: { width?: number }) =>
    new Promise((resolve, reject) => sent.push({ command, width, answer: () => resolve(null), refuse: () => reject('no dock') })),
});
const { call } = await import('./ipc');
const widths = () => sent.filter((s) => s.command === 'dock_resize').map((s) => s.width);
const resized = (width: number) => vi.waitFor(() => sent.find((s) => s.width === width) ?? Promise.reject(new Error(`no ${width}`)));

afterAll(() => vi.unstubAllGlobals());

it('tells the size of the dock one after another, also after an error', async () => {
  const sizes = [1, 2, 3].map((width) => call('dock_resize', { width, height: 80 }));
  const env = call('get_env');
  await vi.waitFor(() => expect(sent).toHaveLength(2));
  expect(widths(), 'other commands do not wait').toEqual([1]);
  (await resized(1)).refuse();
  await expect(sizes[0]).rejects.toThrow('no dock');
  const second = await resized(2);
  expect(widths()).toEqual([1, 2]);
  second.answer();
  (await resized(3)).answer();
  sent.find((s) => s.command === 'get_env')!.answer();
  await Promise.all([sizes[1], sizes[2], env]);
});
