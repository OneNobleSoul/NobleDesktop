// An open board: its items, the way back, and saving.
import { toast } from '$lib/components/toast.svelte';
import { call } from '$lib/ipc';
import { translator } from '$lib/state/i18n.svelte';
import { Draft, draftKey, RETRY_MS, unsaved } from '$lib/state/unsaved.svelte';
import type { BoardDoc, BoardItem, BoardPaper } from '$lib/types';
import type { View } from './geometry';
import { cleanItems, MAX_ITEMS } from './items';
import type { TextItem } from './text';

const t = translator({ full: ['Mehr als {n} Dinge passen nicht auf eine Pinnwand.', 'A board holds at most {n} things.'] });

const SAVE_MS = 900;
/** Someone who draws without a break still gets a save this often. */
const MAX_WAIT_MS = 6000;
/** Looking around is no reason to hurry. */
const VIEW_MS = 4000;
const PREVIEW_MS = 20_000;
const MAX_STEPS = 200;
/** Steps with the same name that follow each other this quickly count as one, for example arrow keys. */
const SERIES_MS = 900;

/** Items are replaced and never changed in place, so a step of the history only keeps the old list. */
interface Step { items: BoardItem[]; selected: ReadonlySet<string> }

/** Saves the list and the next board have to wait for, for example that of the board just closed. */
let pending: Promise<unknown> = Promise.resolve();
export const closed = (): Promise<unknown> => pending;
export function follow<T>(save: Promise<T>): Promise<T> {
  // One that fails must not keep the other boards from opening.
  pending = Promise.allSettled([pending, save]);
  return save;
}

export class OpenBoard extends Draft {
  readonly kind = 'board';
  readonly id: string;
  name = $state('');
  paper = $state<BoardPaper>('glass');
  /** Back to front. */
  items = $state.raw<BoardItem[]>([]);
  selected = $state.raw<ReadonlySet<string>>(new Set());
  view = $state.raw<View>({ x: 0, y: 0, zoom: 1 });
  /** Id of the text that is being written. */
  writing = $state<string>();
  /** Draws the small picture for the list. Undefined while the photos it needs are still loading. */
  draw: () => string | undefined = () => undefined;

  readonly chosen = $derived(this.items.filter((item) => this.selected.has(item.id)));
  #past = $state.raw<Step[]>([]);
  #future = $state.raw<Step[]>([]);
  /** The board before the open text. Everything since then becomes one step when the text is closed. */
  #beforeWriting = $state.raw<Step>();
  readonly #written = $derived(this.#beforeWriting !== undefined && this.#beforeWriting.items !== this.items);
  readonly canUndo = $derived(this.#past.length > 0 || this.#written);
  readonly canRedo = $derived(this.#future.length > 0 && !this.#written);

  #series = { name: '', at: 0 };
  readonly #createdAt: number;
  #preview: string;
  /** What the preview shows. */
  #drawn: { items?: BoardItem[]; paper?: BoardPaper } = {};
  #drawnAt = 0;
  /** Counts changes, so a save knows whether something was added meanwhile. */
  #version = 0;
  #waitingSince = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #running: Promise<void> | undefined;
  /** Someone waits for the save, so it goes on until nothing is left. */
  #urgent = false;

  constructor(doc: BoardDoc) {
    super();
    this.id = doc.id;
    this.name = doc.name;
    this.paper = doc.paper;
    this.items = cleanItems(doc.items);
    this.view = { ...doc.view };
    this.#createdAt = doc.createdAt;
    this.#preview = doc.preview;
    if (doc.preview) this.#drawn = { items: this.items, paper: this.paper };
  }

  /** The board of that name if it was left before it could be saved. */
  static kept(id: string): OpenBoard | undefined {
    const draft = unsaved.get(draftKey('board', id));
    return draft instanceof OpenBoard ? draft : undefined;
  }
  /** Goes on with a board that is not saved yet, or loads it. */
  static async open(id: string): Promise<OpenBoard> {
    const kept = OpenBoard.kept(id);
    if (kept) {
      kept.place = 'open';
      return kept;
    }
    await closed();
    return new OpenBoard(await call('board_load', { id }));
  }

  get title(): string {
    return this.name;
  }
  /** As it would be saved right now. */
  get doc(): BoardDoc {
    const { id, name, paper, view, items } = this;
    return { id, name, paper, createdAt: this.#createdAt, updatedAt: 0, preview: this.#preview, view, items };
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

  #hasSpace(count: number): boolean {
    const fits = this.items.length + count <= MAX_ITEMS;
    if (!fits) toast(t('full', { n: MAX_ITEMS }), { tone: 'error' });
    return fits;
  }

  /** Puts something new on top and selects it. */
  add(items: BoardItem[]): boolean {
    if (!this.#hasSpace(items.length)) return false;
    this.change([...this.items, ...items], items.map((item) => item.id));
    return true;
  }

  /** Replaces single items, wherever they are now. */
  replace(changed: BoardItem[], series = ''): void {
    const byId = new Map(changed.map((item) => [item.id, item]));
    const items = this.items.map((item) => byId.get(item.id) ?? item);
    // The look of the open text belongs to its step.
    if (this.writing && changed.every((item) => item.id === this.writing)) this.show(items);
    else this.change(items, this.selected, series);
  }

  /** Opens a text for writing, and puts it on the board if it is new. */
  write(item: TextItem): void {
    this.finishWriting();
    const isNew = !this.items.some((other) => other.id === item.id);
    if (isNew && !this.#hasSpace(1)) return;
    this.#beforeWriting = this.mark();
    if (isNew) this.show([...this.items, item]);
    this.select([item.id]);
    this.writing = item.id;
  }
  /** Turns the open text into a step. Has to come before every other step, or they would end up in the wrong order. */
  finishWriting(): void {
    const before = this.#beforeWriting;
    const item = this.items.find((other) => other.id === this.writing);
    this.writing = this.#beforeWriting = undefined;
    if (!before) return;
    // An empty text could never be found again. An empty note is still a note.
    if (item?.type === 'text' && !item.text.trim()) this.show(this.items.filter((other) => other !== item));
    if (this.items.length === before.items.length && this.items.every((other, i) => other === before.items[i])) this.items = before.items;
    this.commit(before);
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
    const written = this.#written;
    const past = this.#past;
    this.finishWriting();
    // The open text was empty or as before, so closing it was all there is to take back.
    if (written && past === this.#past) return;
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
    // Once it is closed and saved, anything later would overwrite what the next one who opens this board does.
    if (this.place !== 'open' && !this.dirty) return;
    this.#version++;
    const now = Date.now();
    if (!this.dirty) this.#waitingSince = now;
    this.touched();
    // After a failure the next attempt is already planned. Trying with every change would pile up messages.
    if ((ms === VIEW_MS || this.problem) && this.#timer) return;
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

  /** Its editor is gone. What cannot be saved is tried again later. */
  close(): Promise<void> {
    this.finishWriting();
    // Only the editor can draw. The list should not show an older state than the board has.
    if (this.#redraw()) this.#touch(SAVE_MS);
    this.draw = () => undefined;
    this.place = 'left';
    return follow(this.flush());
  }

  discard(): void {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    this.settled();
  }

  /** Renews the preview when it shows something else than the board. Returns whether it did. */
  #redraw(): boolean {
    if (this.#drawn.items === this.items && this.#drawn.paper === this.paper) return false;
    try {
      const preview = this.draw();
      if (preview === undefined) return false;
      this.#preview = preview;
    } catch (e) {
      // Saving is more important than the picture.
      console.error('preview', e);
      return false;
    }
    this.#drawn = { items: this.items, paper: this.paper };
    this.#drawnAt = Date.now();
    return true;
  }

  async #save(): Promise<void> {
    while (this.dirty) {
      const version = this.#version;
      if (this.#urgent || Date.now() - this.#drawnAt > PREVIEW_MS) this.#redraw();
      const { doc } = this;
      const saved = await this.try(() => call('board_save', { doc }));
      // Thrown away meanwhile.
      if (!this.dirty) return;
      if (!saved) return this.#later(RETRY_MS);
      this.#waitingSince = Date.now();
      if (version === this.#version) this.settled();
      // Changes made meanwhile get their own quiet moment.
      else if (!this.#urgent) return this.#later(SAVE_MS);
    }
  }
}
