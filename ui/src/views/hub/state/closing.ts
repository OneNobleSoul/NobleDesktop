import { flushSettings } from '$lib/state/app.svelte';
import { unsaved } from '$lib/state/unsaved.svelte';

/** The window waits this long at most, even if the disk does not answer. */
const LIMIT_MS = 2000;

/**
 * Saves everything before the hub closes. Never fails and never takes longer than the limit.
 * What is still in `unsaved` afterwards would be lost.
 */
export async function finishWork(): Promise<void> {
  const jobs = [flushSettings, ...[...unsaved.values()].map((draft) => () => draft.flush())].map(async (job) => job());
  await Promise.race([Promise.allSettled(jobs), new Promise((done) => setTimeout(done, LIMIT_MS))]);
}
