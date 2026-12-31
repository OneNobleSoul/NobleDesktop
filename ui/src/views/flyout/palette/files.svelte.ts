import { attempt, toast } from '$lib/components/toast.svelte';
import { call, items } from '$lib/ipc';
import { enabled } from '$lib/state/app.svelte';
import { translator } from '$lib/state/i18n.svelte';
import { live } from '$lib/tools/live';
import type { FileHit, FileIndexState, ShelfItem } from '$lib/types';
import { kindOf, type FileFilter } from './files';

const t = translator({ gone: ['„{name}“ wurde verschoben oder gelöscht.', '“{name}” was moved or deleted.'] });

/** Short enough to feel instant, long enough to skip letters in the middle of a word. */
const DEBOUNCE_MS = 35;
export const SHORTEST = 2;
const LONGEST = 200;
const SHOWN = 100;
/** The index cannot leave out folders, so there have to be enough results behind them. */
const WITH_FOLDERS = 400;
const GONE = 'the file no longer exists';

/** Asks the index of file names while the user types. */
export class FileSearch {
  hits = $state.raw<FileHit[]>([]);
  index = $state.raw<FileIndexState | null>(null);
  readonly scannedAt = $derived(this.index?.scannedAt ?? 0);
  /** Set while the hits still belong to an older text. */
  private running: Promise<void> | null = null;
  private turn = 0;
  /** Files that vanished after the last scan. */
  private readonly gone = new Set<string>();

  /** Follows the index. Returns a function that stops listening. */
  start(): () => void {
    const stop = live('files', () => call('files_state'), (state) => {
      if (state.scannedAt !== this.index?.scannedAt) this.gone.clear();
      this.index = state;
    });
    return () => {
      stop();
      this.turn++;
    };
  }

  /** The previous hits stay until the answer arrives, so the list does not flicker. */
  find(query: string, filter: FileFilter): void {
    const turn = ++this.turn;
    const { length } = query.trim();
    if (!enabled('files') || length < SHORTEST || length > LONGEST) {
      this.hits = [];
      this.running = null;
      return;
    }
    const limit = filter === 'files' ? WITH_FOLDERS : SHOWN;
    this.running = (async () => {
      await new Promise((done) => setTimeout(done, DEBOUNCE_MS));
      if (turn !== this.turn) return;
      const found = await call('files_search', { query, kind: kindOf(filter), limit }).catch((e: unknown) => {
        console.error('files_search', e);
        return [];
      });
      if (turn !== this.turn) return;
      this.hits = found.filter((file) => !this.gone.has(file.path) && (filter !== 'files' || file.kind !== 'folder')).slice(0, SHOWN);
      this.running = null;
    })();
  }

  /** Waits until the hits belong to the current text. */
  async settled(): Promise<void> {
    const { running } = this;
    await running;
    if (this.running !== running) await this.settled();
  }

  /** Resolves to true when the action worked. A file that no longer exists leaves the list. */
  async act(file: FileHit, work: () => Promise<unknown>): Promise<boolean> {
    const error = await work().then(() => null, (e: unknown) => e);
    if (error === null) return true;
    if (error instanceof Error && /no longer exists$| does not exist$/.test(error.message)) {
      toast(t('gone', { name: file.name }));
      this.gone.add(file.path);
      this.hits = this.hits.filter((hit) => hit.path !== file.path);
      void call('files_rescan').catch((e: unknown) => console.error('files_rescan', e));
    } else await attempt(() => Promise.reject(error));
    return false;
  }

  async shelve({ path }: FileHit): Promise<ShelfItem> {
    await call('shelf_add', { paths: [path] });
    // Missing files are skipped without an error.
    const item = (await items('shelf').list()).find((i) => i.path === path);
    if (!item?.exists) throw new Error(GONE);
    return item;
  }

  /** Windows only drags files of the shelf, so the file lies there for a moment. */
  async drag(file: FileHit): Promise<void> {
    const shelf = items('shelf');
    const known = (await shelf.list()).some((i) => i.path === file.path);
    const { id } = await this.shelve(file);
    try {
      await call('shelf_drag', { ids: [id] });
    } finally {
      if (!known) await shelf.remove(id);
    }
  }
}
