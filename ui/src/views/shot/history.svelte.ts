import type { Doc } from './marks';

const MAX_STEPS = 200;

/** The picture as it is, and the way back and forth. */
export class History {
  #past = $state.raw<readonly Doc[]>([]);
  #future = $state.raw<readonly Doc[]>([]);
  #doc: Doc;

  constructor(readonly start: Doc) {
    this.#doc = $state.raw(start);
  }

  get doc(): Doc { return this.#doc; }
  get canUndo(): boolean { return this.#past.length > 0; }
  get canRedo(): boolean { return this.#future.length > 0; }

  push(doc: Doc): void {
    this.#past = [...this.#past, this.#doc].slice(-MAX_STEPS);
    this.#future = [];
    this.#doc = doc;
  }

  undo(): void {
    const doc = this.#past.at(-1);
    if (!doc) return;
    this.#past = this.#past.slice(0, -1);
    this.#future = [this.#doc, ...this.#future];
    this.#doc = doc;
  }

  redo(): void {
    const [doc, ...rest] = this.#future;
    if (!doc) return;
    this.#future = rest;
    this.#past = [...this.#past, this.#doc];
    this.#doc = doc;
  }
}
