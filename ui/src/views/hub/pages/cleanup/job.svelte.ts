import { call } from '$lib/ipc';
import type { CleanupCategory, CleanupResult } from '$lib/types';

interface CleanupState {
  phase: 'idle' | 'scanning' | 'ready' | 'cleaning' | 'failed';
  categories: CleanupCategory[];
  chosen: string[];
  result: CleanupResult | null;
  error: string;
}

/** Outlives the page, so a scan is not lost when the user looks something up elsewhere. */
export const cleanup = $state<CleanupState>({ phase: 'idle', categories: [], chosen: [], result: null, error: '' });

const failed = (e: unknown) => {
  cleanup.phase = 'failed';
  cleanup.error = e instanceof Error ? e.message : String(e);
};

/** Largest first. Without administrator rights Windows may not even show what a protected folder holds. */
const listed = (found: CleanupCategory[]) => found.filter((c) => !c.needsAdmin || c.files > 0).sort((a, b) => b.bytes - a.bytes);

export async function scan(): Promise<void> {
  if (cleanup.phase === 'scanning' || cleanup.phase === 'cleaning') return;
  cleanup.phase = 'scanning';
  cleanup.result = null;
  try {
    const found = await call('cleanup_scan');
    cleanup.categories = listed(found);
    cleanup.chosen = found.filter((c) => c.recommended && c.bytes > 0).map((c) => c.id);
    cleanup.phase = 'ready';
  } catch (e) {
    failed(e);
  }
}

export async function clean(): Promise<void> {
  if (cleanup.phase !== 'ready' || !cleanup.chosen.length) return;
  cleanup.phase = 'cleaning';
  try {
    const result = await call('cleanup_run', { ids: cleanup.chosen });
    const found = await call('cleanup_scan');
    cleanup.categories = listed(found);
    cleanup.chosen = [];
    cleanup.result = result;
    cleanup.phase = 'ready';
  } catch (e) {
    failed(e);
  }
}

export const RECYCLE_BIN = 'recycleBin';
