import { toast } from '$lib/components/toast.svelte';
import { call } from '$lib/ipc';
import { flushSettings } from '$lib/state/app.svelte';
import type { Download, DownloadInfo, DownloadQuality, DownloadTools } from '$lib/types';
import { findLink } from './link';
import { problemText } from './problems';

interface DownloadsState {
  link: string;
  phase: 'idle' | 'looking' | 'ready' | 'failed';
  info: DownloadInfo | null;
  /** What the user has picked for `info`. */
  picked: DownloadQuality | null;
  problem: string;
  /** Null until they are known. */
  tools: DownloadTools | null;
  toolProblem: string;
  installing: boolean;
}

/** Outlives the page, so a link that is being looked up is not lost. */
export const downloads = $state<DownloadsState>({
  link: '', phase: 'idle', info: null, picked: null, problem: '', tools: null, toolProblem: '', installing: false,
});

/** Only the answer to the last link counts. */
let run = 0;
const reason = (e: unknown) => (e instanceof Error ? e.message : String(e));

export function reset(): void {
  run++;
  Object.assign(downloads, { link: '', phase: 'idle', info: null, picked: null, problem: '' });
}

/** The user has changed the link, so what was found for the one before no longer counts. */
export function edit(link: string): void {
  reset();
  downloads.link = link;
}

/** Takes any text with a link in it and asks what is behind it. */
export async function look(text: string): Promise<void> {
  const id = ++run;
  const link = findLink(text);
  Object.assign(downloads, { link: link ?? text.trim(), phase: link ? 'looking' : 'failed', info: null, picked: null, problem: link ? '' : 'link' });
  if (!link) return;
  try {
    const info = await call('dl_probe', { url: link });
    if (id === run) Object.assign(downloads, info.live ? { phase: 'failed', problem: 'live' } : { phase: 'ready', info });
  } catch (e) {
    if (id !== run) return;
    Object.assign(downloads, { phase: 'failed', problem: reason(e) });
    if (downloads.problem === 'tool') void checkTools();
  }
}

export async function checkTools(): Promise<void> {
  try {
    downloads.tools = await call('dl_tools');
    downloads.toolProblem = '';
  } catch (e) {
    downloads.toolProblem = reason(e);
  }
}

/** Like `attempt`, with the sentences for the codes of this page. */
async function tell<T>(work: () => Promise<T>): Promise<T | undefined> {
  try {
    return await work();
  } catch (e) {
    toast(problemText(reason(e)), { tone: 'error', ms: 7000 });
    return undefined;
  }
}

/** Resolves when the user has closed the window with the installation. */
export async function install(): Promise<void> {
  if (downloads.installing) return;
  downloads.installing = true;
  await tell(() => call('dl_install'));
  downloads.installing = false;
  await checkTools();
}

/** True when the download is in the list. */
export async function start(info: DownloadInfo, quality: DownloadQuality): Promise<boolean> {
  const added = await tell(async () => {
    // The backend reads the folder and the format from the settings.
    await flushSettings();
    return call('dl_start', { info: $state.snapshot(info), quality });
  });
  return added !== undefined;
}

export const retry = ({ url, title, quality }: Download): Promise<boolean> =>
  start({ url, title, uploader: '', site: '', durationSec: 0, live: false, audioOnly: false, heights: [], h264Heights: [] }, quality);
