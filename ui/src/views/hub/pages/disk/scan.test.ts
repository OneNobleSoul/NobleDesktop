import { beforeEach, expect, it, vi } from 'vitest';
import type { DiskProgress } from '$lib/types';
import { cancelScan, disk, resetScan, startScan } from './scan.svelte';

/** Answers `disk_scan` only when the test says so. */
const backend = vi.hoisted(() => ({ scans: [] as { path: string; answer: (job: string) => void; fail: (e: Error) => void }[], cancelled: [] as string[], listeners: new Set<(p: DiskProgress) => void>() }));

vi.mock('$lib/ipc', () => ({
  call: (cmd: string, args: { path: string; job: string }) => {
    if (cmd === 'disk_scan') return new Promise((answer, fail) => backend.scans.push({ path: args.path, answer, fail }));
    if (cmd === 'disk_cancel') backend.cancelled.push(args.job);
    return Promise.resolve(cmd === 'disk_node' ? { name: args.path, path: args.path, bytes: 1, files: 1, isDir: true, children: [] } : undefined);
  },
  on: (_: string, fn: (p: DiskProgress) => void) => (backend.listeners.add(fn), () => backend.listeners.delete(fn)),
}));

const settle = () => new Promise((r) => setTimeout(r));
const done = (job: string) => backend.listeners.forEach((fn) => fn({ job, files: 1, bytes: 1, current: '', done: true, error: '' }));

beforeEach(async () => {
  resetScan();
  await settle();
  backend.scans.length = backend.cancelled.length = 0;
});

it('stops a scan that was cancelled before it had an id', async () => {
  void startScan('C:\\');
  await settle();
  void cancelScan();
  expect(disk.phase).toBe('idle');
  backend.scans[0]!.answer('one');
  await settle();
  expect(backend.cancelled).toEqual(['one']);
  expect(disk).toMatchObject({ phase: 'idle', job: '' });
});

it('ignores the late answer of a scan that was replaced', async () => {
  void startScan('C:\\');
  await settle();
  void startScan('D:\\');
  await settle();
  backend.scans[1]!.answer('two');
  await settle();
  backend.scans[0]!.answer('one');
  await settle();
  expect(backend.cancelled).toEqual(['one']);
  expect(disk).toMatchObject({ phase: 'scanning', root: 'D:\\', job: 'two' });
  done('two');
  await settle();
  expect(disk).toMatchObject({ phase: 'ready', node: { path: 'D:\\' } });
});

it('does not fail because of a scan nobody waits for', async () => {
  void startScan('C:\\');
  await settle();
  void startScan('D:\\');
  await settle();
  backend.scans[0]!.fail(new Error('this folder does not exist'));
  await settle();
  expect(disk.phase).toBe('scanning');
  backend.scans[1]!.answer('two');
  await settle();
  void cancelScan();
  await settle();
  expect(backend.cancelled).toEqual(['two']);
});
