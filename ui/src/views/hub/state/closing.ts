import { flushSettings } from '$lib/state/app.svelte';

/** The window closes after this time at the latest, even if the disk does not answer. */
const LIMIT_MS = 2000;

const work = new Set<() => Promise<unknown>>();

/** Adds work that has to end before the hub closes. The returned function takes it back. */
export function beforeClose(job: () => Promise<unknown>): () => void {
  work.add(job);
  return () => void work.delete(job);
}

/** Never fails and never takes longer than the limit, because the window waits for it. */
export async function finishWork(): Promise<void> {
  const jobs = [...work, flushSettings].map(async (job) => job());
  await Promise.race([Promise.allSettled(jobs), new Promise((done) => setTimeout(done, LIMIT_MS))]);
}
