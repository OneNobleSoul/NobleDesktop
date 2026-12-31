// An open board: its items, the way back, and saving.
import { attempt, toast } from '$lib/components/toast.svelte';
import { call } from '$lib/ipc';
import { translator } from '$lib/state/i18n.svelte';
import type { BoardDoc, BoardItem, BoardPaper } from '$lib/types';
import type { View } from './geometry';
import { cleanItems, MAX_ITEMS } from './items';

const t = translator({ full: ['Mehr als {n} Dinge passen nicht auf eine Pinnwand.', 'A board holds at most {n} things.'] });

const SAVE_MS = 900;
/** Someone who draws without a break still gets a save this often. */
const MAX_WAIT_MS = 6000;
/** Looking around is no reason to hurry. */
const VIEW_MS = 4000;
/** Longer than an error message stays, so a full disk does not pile them up. */
const RETRY_MS = 10_000;
const PREVIEW_MS = 20_000;
const MAX_STEPS = 200;
/** Steps with the same name that follow each other this quickly count as one, for example arrow keys. */
const SERIES_MS = 900;

/** Items are replaced and never changed in place, so a step of the history only keeps the old list. */
interface Step { items: BoardItem[]; selected: ReadonlySet<string> }

/** Boards that are closed but still being saved. The list and the next board wait for them. */
let closing: Promise<unknown> = Promise.resolve();
export const closed = (): Promise<unknown> => closing;

export class OpenBoard {
  readonly id: string;
  name = $state('');
  paper = $state<BoardPaper>('glass');
  /** Back to front. */
  items = $state.raw<BoardItem[]>([]);
  selected = $state.raw<ReadonlySet<string>>(new Set());
  view = $state.raw<View>({ x: 0, y: 0, zoom: 1 });
  /** True until everything is on the disk. */
  dirty = $state(false);
  /** Draws the small picture for the list. */
  draw: () => string = () => '';

  readonly chosen = $derived(this.items.filter((item) => this.selected.has(item.id)));
  #past = $state.raw<Step[]>([]);
  #future = $state.raw<Step[]>([]);
  readonly canUndo = $derived(this.#past.length > 0);
  readonly canRedo = $derived(this.#future.length > 0);

  #series = { name: '', at: 0 };
  readonly #createdAt: number;
  #preview: string;
  #drawnAt = 0;
  /** Counts changes, so a save knows whether something was added meanwhile. */
  #version = 0;
  #waitingSince = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #running: Promise<void> | undefined;
  /** Someone waits for the save, so it goes on until nothing is left. */
  #urgent = false;
  #closed = false;

  constructor(doc: BoardDoc) {
    this.id = doc.id;
    this.name = doc.name;
    this.paper = doc.paper;
    this.items = cleanItems(doc.items);
    this.view = { ...doc.view };
    this.#createdAt = doc.createdAt;
    this.#preview = doc.preview;
  }

  // Changes -------------------------------------------------------------------

  select(ids: Iterable<string>): void {
    this.selected = new Set(ids);
  }

  /** What a later `commit` can go back to. */
  mark(): Step {
    return { items: this.items, selected: this.selected };
  }

  /** Shows a change that is not finished, for example while dragging. */
  show(items: BoardItem[]): void {
    this.items = items;
    this.#touch(SAVE_MS);
  }

  /** Turns everything since `before` into one step. */
  commit(before: Step, series = ''): void {
    if (before.items === this.items) return;
    const now = Date.now();
    const goesOn = series !== '' && series === this.#series.name && now - this.#series.at < SERIES_MS && this.#past.length > 0;
    this.#series = { name: series, at: now };
    if (!goesOn) this.#past = [...this.#past.slice(1 - MAX_STEPS), before];
    this.#future = [];
    this.#touch(SAVE_MS);
  }

  change(items: BoardItem[], selected: Iterable<string> = this.selected, series = ''): void {
    const before = this.mark();
    this.items = items;
    this.select(selected);
    this.commit(before, series);
  }

  /** Puts something new on top and selects it. */
  add(items: BoardItem[]): boolean {
    if (this.items.length + items.length > MAX_ITEMS) {
      toast(t('full', { n: MAX_ITEMS }), { tone: 'error' });
      return false;
    }
    this.change([...this.items, ...items], items.map((item) => item.id));
    return true;
  }

  /** Replaces single items, wherever they are now. */
  replace(changed: BoardItem[], series = ''): void {
    const byId = new Map(changed.map((item) => [item.id, item]));
    this.change(this.items.map((item) => byId.get(item.id) ?? item), this.selected, series);
  }

  removeChosen(): void {
    if (this.selected.size) this.change(this.items.filter((item) => !this.selected.has(item.id)), []);
  }

  /** Moves the selection in front of or behind everything else. */
  restack(place: 'front' | 'back'): void {
    const rest = this.items.filter((item) => !this.selected.has(item.id));
    this.change(place === 'front' ? [...rest, ...this.chosen] : [...this.chosen, ...rest]);
  }

  undo(): void {
    this.#travel('undo');
  }
  redo(): void {
    this.#travel('redo');
  }
  #travel(way: 'undo' | 'redo'): void {
    const target = (way === 'undo' ? this.#past : this.#future).at(-1);
    if (!target) return;
    const here = this.mark();
    if (way === 'undo') [this.#past, this.#future] = [this.#past.slice(0, -1), [...this.#future, here]];
    else [this.#past, this.#future] = [[...this.#past, here], this.#future.slice(0, -1)];
    this.items = target.items;
    this.selected = target.selected;
    this.#series = { name: '', at: 0 };
    this.#touch(SAVE_MS);
  }

  rename(name: string): void {
    this.name = name;
    this.#touch(SAVE_MS);
  }
  usePaper(paper: BoardPaper): void {
    this.paper = paper;
    this.#touch(SAVE_MS);
  }
  look(view: View): void {
    this.view = view;
    this.#touch(VIEW_MS);
  }

  // Saving --------------------------------------------------------------------

  #touch(ms: number): void {
    // Anything later would overwrite what the next one who opens this board does.
    if (this.#closed) return;
    this.#version++;
    const now = Date.now();
    if (!this.dirty) this.#waitingSince = now;
    this.dirty = true;
    if (ms === VIEW_MS && this.#timer) return;
    this.#later(Math.min(ms, Math.max(0, this.#waitingSince + MAX_WAIT_MS - now)));
  }

  #later(ms: number): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.#start(), ms);
  }

  /** Saves at once, including what is changed while this runs. */
  flush(): Promise<void> {
    this.#urgent = true;
    return this.#start();
  }
  /** One save at a time, so that an older version never arrives last. */
  #start(): Promise<void> {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    return (this.#running ??= this.#save().finally(() => {
      this.#running = undefined;
      this.#urgent = false;
    }));
  }

  /** Saves for the last time. */
  close(): Promise<void> {
    this.#closed = true;
    const last = this.flush();
    closing = Promise.all([closing, last]);
    return last;
  }

  async #save(): Promise<void> {
    while (this.dirty) {
      const version = this.#version;
      if (this.#urgent || Date.now() - this.#drawnAt > PREVIEW_MS) {
        this.#preview = this.draw();
        this.#drawnAt = Date.now();
      }
      const doc: BoardDoc = {
        id: this.id, name: this.name, paper: this.paper, createdAt: this.#createdAt, updatedAt: 0, preview: this.#preview, view: this.view, items: this.items,
      };
      const saved = await attempt(() => call('board_save', { doc }));
      if (!saved) {
        if (!this.#closed) this.#later(RETRY_MS);
        return;
      }
      this.#waitingSince = Date.now();
      if (version === this.#version) this.dirty = false;
      // Changes made meanwhile get their own quiet moment.
      else if (!this.#urgent) return this.#later(SAVE_MS);
    }
  }
}
