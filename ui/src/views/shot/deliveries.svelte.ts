// Copying and saving take a moment. What the user asks for meanwhile waits for its turn.
import type { Doc } from './marks';

export type Way = 'copy' | 'save';

interface Wish { way: Way; doc: Doc; isSent: boolean; result: Promise<boolean> }

export class Deliveries {
  #wishes = $state.raw<readonly Wish[]>([]);

  /** `send` tells whether it worked and never throws. */
  constructor(readonly send: (way: Way, doc: Doc) => Promise<boolean>) {}

  get isBusy(): boolean { return this.#wishes.length > 0; }

  /** Ends with the last one that is known now. */
  get done(): Promise<unknown> { return this.#wishes.at(-1)?.result ?? Promise.resolve(); }

  /** One that still waits takes the newer picture. */
  add(way: Way, doc: Doc): Promise<boolean> {
    const last = this.#wishes.findLast((wish) => wish.way === way);
    if (last && (!last.isSent || last.doc === doc)) {
      last.doc = doc;
      return last.result;
    }
    const wish: Wish = { way, doc, isSent: false, result: this.done.then(() => this.#deliver(wish)) };
    this.#wishes = [...this.#wishes, wish];
    return wish.result;
  }

  async #deliver(wish: Wish): Promise<boolean> {
    wish.isSent = true;
    const worked = await this.send(wish.way, wish.doc);
    this.#wishes = this.#wishes.filter((other) => other !== wish);
    return worked;
  }
}
