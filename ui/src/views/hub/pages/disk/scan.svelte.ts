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
/** Counts every start and cancel. What was started under an older number is no longer wanted. */
let run = 0;

export async function startScan(path: string): Promise<void> {
  const before = cancelScan();
  const mine = run;
  await before;
  if (mine !== run) return;
  Object.assign(disk, { phase: 'scanning', root: path, job: '', progress: null, node: null });
  // Small folders can be done before the job id arrives, so events are collected from the start.
  const early: DiskProgress[] = [];
  stop?.();
  stop = on('disk:progress', (p) => (disk.job ? accept(p) : early.push(p)));
  const job = await attempt(() => call('disk_scan', { path }));
  if (mine !== run) {
    if (job) await attempt(() => call('disk_cancel', { job }));
    return;
  }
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
  if (p.error) return void (disk.phase = 'failed');
  const mine = run;
  void openFolder(disk.root).then(() => {
    if (mine === run) disk.phase = disk.node ? 'ready' : 'failed';
  });
}

export async function openFolder(path: string): Promise<void> {
  disk.loading = true;
  const node = await attempt(() => call('disk_node', { job: disk.job, path }));
  if (node) disk.node = node;
  disk.loading = false;
}

export async function cancelScan(): Promise<void> {
  run++;
  stop?.();
  stop = undefined;
  if (disk.phase !== 'scanning') return;
  disk.phase = 'idle';
  const { job } = disk;
  if (job) await attempt(() => call('disk_cancel', { job }));
}

export function resetScan(): void {
  void cancelScan();
  Object.assign(disk, { phase: 'idle', node: null, progress: null });
}
