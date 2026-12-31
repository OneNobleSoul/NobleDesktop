import { attempt } from '$lib/components/toast.svelte';
import { call, on } from '$lib/ipc';
import type { DiskNode, DiskProgress } from '$lib/types';

interface DiskState {
  phase: 'idle' | 'scanning' | 'ready' | 'failed';
  root: string;
  job: string;
  progress: DiskProgress | null;
  /** Folder on display. */
  node: DiskNode | null;
  loading: boolean;
}

/** Outlives the page, a scan can take minutes. */
export const disk = $state<DiskState>({ phase: 'idle', root: '', job: '', progress: null, node: null, loading: false });

let stop: (() => void) | undefined;

export async function startScan(path: string): Promise<void> {
  await cancelScan();
  Object.assign(disk, { phase: 'scanning', root: path, job: '', progress: null, node: null });
  // Small folders can be done before the job id arrives, so events are collected from the start.
  const early: DiskProgress[] = [];
  stop?.();
  stop = on('disk:progress', (p) => (disk.job ? accept(p) : early.push(p)));
  const job = await attempt(() => call('disk_scan', { path }));
  if (!job) return void (disk.phase = 'failed');
  disk.job = job;
  early.forEach(accept);
}

function accept(p: DiskProgress): void {
  if (p.job !== disk.job || disk.phase !== 'scanning') return;
  disk.progress = p;
  if (!p.done) return;
  stop?.();
  stop = undefined;
  if (p.error) disk.phase = 'failed';
  else void openFolder(disk.root).then(() => (disk.phase = disk.node ? 'ready' : 'failed'));
}

export async function openFolder(path: string): Promise<void> {
  disk.loading = true;
  const node = await attempt(() => call('disk_node', { job: disk.job, path }));
  if (node) disk.node = node;
  disk.loading = false;
}

export async function cancelScan(): Promise<void> {
  if (disk.phase === 'scanning' && disk.job) await attempt(() => call('disk_cancel', { job: disk.job }));
  stop?.();
  stop = undefined;
  if (disk.phase === 'scanning') disk.phase = 'idle';
}

export function resetScan(): void {
  void cancelScan();
  Object.assign(disk, { phase: 'idle', node: null, progress: null });
}
