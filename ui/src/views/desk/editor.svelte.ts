// Everything the edit mode changes: position, size, options, adding and removing, with undo.
import { toast } from '$lib/components/toast.svelte';
import { translator } from '$lib/state/i18n.svelte';
import type { Rect, WidgetInstance } from '$lib/types';
import { widgetDef } from '$lib/widgets/registry';
import { currentWidgets, saveWidgets } from '$lib/widgets/save.svelte';
import { freePlace, fromRect, keepInside, limits, sizeFactor, toRect } from './layout';
import type { Guide } from './snapping';

const t = translator({
  removed: ['Widget entfernt', 'Widget removed'],
  undo: ['Rückgängig', 'Undo'],
});

const MAX_STEPS = 50;
/** Repeated steps of the keyboard within this time count as one. */
const MERGE_MS = 1200;
const COPY_SHIFT = 24;

/** One change of one widget. Other monitors are edited in their own windows and stay untouched. */
interface Step { id: string; index: number; before: WidgetInstance | null; after: WidgetInstance | null }

function apply(id: string, index: number, state: WidgetInstance | null): void {
  const list = currentWidgets();
  const at = list.findIndex((w) => w.id === id);
  if (at >= 0) list.splice(at, 1);
  if (state) list.splice(at >= 0 ? at : index, 0, state);
  saveWidgets(list);
}

export class Editor {
  selected = $state<string | null>(null);
  /** Position during a drag. It is saved once, when the pointer is released. */
  draft = $state.raw<{ id: string; rect: Rect } | null>(null);
  guides = $state.raw<Guide[]>([]);
  panel = $state<'options' | 'gallery' | null>(null);
  #past = $state.raw<Step[]>([]);
  #future = $state.raw<Step[]>([]);
  #last = { key: '', at: 0 };

  constructor(readonly monitor: number, private readonly area: () => Rect) {}

  get canUndo(): boolean { return this.#past.length > 0; }
  get canRedo(): boolean { return this.#future.length > 0; }

  #commit(id: string, after: WidgetInstance | null, key = ''): void {
    const list = currentWidgets();
    const at = list.findIndex((w) => w.id === id);
    const index = at < 0 ? list.length : at;
    const now = Date.now();
    const last = this.#past.at(-1);
    if (last?.id === id && key && key === this.#last.key && now - this.#last.at < MERGE_MS) {
      this.#past = [...this.#past.slice(0, -1), { ...last, after }];
    } else {
      this.#past = [...this.#past.slice(1 - MAX_STEPS), { id, index, before: list[at] ?? null, after }];
    }
    this.#last = { key, at: now };
    this.#future = [];
    apply(id, index, after);
  }

  #change(id: string, change: Partial<WidgetInstance>, key = ''): void {
    const old = currentWidgets().find((w) => w.id === id);
    if (old) this.#commit(id, { ...old, ...change }, key);
  }

  /** Saves a new place. `key` merges repeated steps of the keyboard. */
  place(id: string, rect: Rect, key = ''): void {
    this.#change(id, fromRect(rect, this.area()), key);
  }

  configure(id: string, config: Record<string, unknown>): void {
    const old = currentWidgets().find((w) => w.id === id);
    if (old) this.#change(id, { config: { ...old.config, ...config } }, `config ${Object.keys(config).join()}`);
  }

  toMonitor(id: string, monitor: number): void {
    this.#change(id, { monitor });
    this.close();
  }

  rects(except?: string): Rect[] {
    return currentWidgets().filter((w) => w.monitor === this.monitor && w.id !== except).map((w) => toRect(w, this.area()));
  }

  add(kind: string): void {
    const def = widgetDef(kind);
    if (!def) return;
    const area = this.area();
    const f = sizeFactor(area);
    const rect = freePlace({ w: Math.round(def.size.w * f), h: Math.round(def.size.h * f) }, this.rects(), area);
    const id = crypto.randomUUID();
    this.#commit(id, { id, kind, monitor: this.monitor, ...fromRect(rect, area), config: {} });
    this.selected = id;
    this.panel = null;
  }

  duplicate(id: string): void {
    const original = currentWidgets().find((w) => w.id === id);
    if (!original) return;
    const area = this.area();
    const rect = toRect(original, area);
    const copy = { ...original, id: crypto.randomUUID(), ...fromRect(keepInside({ ...rect, x: rect.x + COPY_SHIFT, y: rect.y + COPY_SHIFT }, area), area) };
    this.#commit(copy.id, copy);
    this.selected = copy.id;
    this.panel = null;
  }

  remove(id: string): void {
    this.#commit(id, null);
    this.close();
    const step = this.#past.at(-1);
    // The button in the message only takes back this step, not a later one.
    toast(t('removed'), { action: { label: t('undo'), run: () => this.#past.at(-1) === step && this.undo() } });
  }

  undo(): void {
    const step = this.#past.at(-1);
    if (!step) return;
    this.#past = this.#past.slice(0, -1);
    this.#future = [...this.#future, step];
    this.#restore(step.id, step.index, step.before);
  }

  redo(): void {
    const step = this.#future.at(-1);
    if (!step) return;
    this.#future = this.#future.slice(0, -1);
    this.#past = [...this.#past, step];
    this.#restore(step.id, step.index, step.after);
  }

  #restore(id: string, index: number, state: WidgetInstance | null): void {
    this.#last = { key: '', at: 0 };
    apply(id, index, state);
    if (state?.monitor === this.monitor) this.selected = id;
    else if (this.selected === id) this.close();
  }

  limits(kind: string) {
    return limits(kind, this.area());
  }

  toggleGallery(): void {
    const open = this.panel !== 'gallery';
    this.close();
    if (open) this.panel = 'gallery';
  }

  /** Closes panels and drops the selection. */
  close(): void {
    this.selected = null;
    this.panel = null;
  }

  /** Leaves the edit mode with a clean state. */
  reset(): void {
    this.close();
    this.draft = null;
    this.guides = [];
    this.#past = [];
    this.#future = [];
  }
}
