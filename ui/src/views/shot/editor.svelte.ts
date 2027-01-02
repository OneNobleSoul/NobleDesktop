// What the user does with the picture: tools, marks, and what is still open, a text or a new frame.
import { COLORS, into, isSame, TEXT_SIZES, whole, WIDTHS, type Area, type ColorName, type Doc, type Mark, type Point, type Size, type Thickness, type Tool } from './marks';
import type { Way } from './deliveries.svelte';
import { History } from './history.svelte';

export const MAX_MARKS = 500;
export const MAX_TEXT = 2000;

/**
 * What would be lost with the window: a picture that is nowhere else yet, changes to it, or changes that are
 * missing in its file.
 */
export type Loss = 'picture' | 'changes' | 'file';

export class Editor {
  readonly #history: History;
  #tool = $state<Tool>('arrow');
  /** Where cropping returns to. */
  #before: Tool = 'arrow';
  /** A highlighter is yellow and an arrow red, until the user says something else. */
  #colors = $state<{ highlight: ColorName; other: ColorName }>({ highlight: 'yellow', other: 'red' });
  thickness = $state<Thickness>('m');
  /** The text being typed, where the user clicked for it, and the room it needs as soon as that is known. */
  text = $state.raw<{ at: Point; text: string; room?: Size } | null>(null);
  /** The crop being chosen, only with that tool. */
  frame = $state.raw<Area | null>(null);
  #copied = $state.raw<Doc | null>(null);
  /** As it is in the file. */
  #saved = $state.raw<Doc | null>(null);

  /** `onfull` tells that a mark was not taken. */
  constructor(readonly size: Size, readonly scale: number, readonly onfull: () => void = () => {}) {
    this.#history = new History({ crop: whole(size), marks: [] });
  }

  get doc(): Doc { return this.#history.doc; }
  get tool(): Tool { return this.#tool; }
  get canUndo(): boolean { return this.#history.canUndo || this.isOpen; }
  get canRedo(): boolean { return this.#history.canRedo; }

  /** What the user sees, and what would be in the file. */
  get crop(): Area { return this.frame ?? this.doc.crop; }

  /** A text or a frame that is not part of the picture yet. */
  get isOpen(): boolean { return !!this.text?.text.trim() || (!!this.frame && !isSame(this.frame, this.doc.crop)); }

  /** Where the text being typed stands. It moves back from the edge, so all of it can be read. */
  get textAt(): Point { return this.text ? into(this.doc.crop, this.text.at, this.text.room) : { x: 0, y: 0 }; }

  get hasFile(): boolean { return !!this.#saved; }

  get loss(): Loss | null {
    // A copy is not enough any more. What the user has blacked out since would still be in the file.
    if (this.#saved) return this.isOpen || this.doc !== this.#saved ? 'file' : null;
    if (this.isOpen || (this.doc !== this.#history.start && this.doc !== this.#copied)) return 'changes';
    return this.#copied ? null : 'picture';
  }

  get colorName(): ColorName { return this.#tool === 'highlight' ? this.#colors.highlight : this.#colors.other; }
  set colorName(name: ColorName) { this.#colors[this.#tool === 'highlight' ? 'highlight' : 'other'] = name; }
  get color(): string { return COLORS[this.colorName]; }
  get width(): number { return Math.max(1, Math.round(WIDTHS[this.thickness] * this.scale)); }
  get textSize(): number { return Math.round(TEXT_SIZES[this.thickness] * this.scale); }

  use(tool: Tool): void {
    this.settle();
    if (tool === this.#tool) return;
    if (tool === 'crop') this.#before = this.#tool;
    this.#tool = tool;
    this.frame = tool === 'crop' ? this.doc.crop : null;
  }

  add(mark: Mark): void {
    const { crop, marks } = this.doc;
    if (marks.length < MAX_MARKS) this.#history.push({ crop, marks: [...marks, mark] });
    else this.onfull();
  }

  /**
   * Makes the text and the frame that are still open part of the picture. Happens before everything that leaves
   * the picture or the tool, so the file always is what the user sees.
   */
  settle(): void {
    const { text, textAt: at, frame } = this;
    this.text = null;
    if (text?.text.trim()) this.add({ kind: 'text', at, text: text.text.trimEnd(), color: this.color, size: this.textSize });
    if (frame && !isSame(frame, this.doc.crop)) this.#history.push({ ...this.doc, crop: frame });
  }

  /** Takes the new frame and goes back to the tool before. */
  applyCrop(): void { this.use(this.#before); }

  /** Forgets the text or the frame that is still open. */
  drop(): void {
    this.text = null;
    if (!this.frame) return;
    this.frame = this.doc.crop;
    this.use(this.#before);
  }

  undo(): void { this.#step(() => this.#history.undo()); }
  redo(): void { this.#step(() => this.#history.redo()); }

  #step(step: () => void): void {
    this.settle();
    step();
    if (this.frame) this.frame = this.doc.crop;
  }

  /** `doc` was copied or saved. The user may have gone on since. */
  finish(way: Way, doc: Doc): void {
    if (way === 'copy') this.#copied = doc;
    else this.#saved = doc;
  }
}
