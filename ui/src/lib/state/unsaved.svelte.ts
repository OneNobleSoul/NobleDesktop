import { SvelteMap } from 'svelte/reactivity';
import { attempt, translated } from '../components/toast.svelte';

/** Longer than an error message stays, so a full disk does not pile them up. */
export const RETRY_MS = 10_000;

type Kind = 'board' | 'note';
export const draftKey = (kind: Kind, id: string): string => `${kind} ${id}`;

/**
 * Everything in this window that still has to be saved. A board or a note stays here when its editor
 * closes. It tries again until it works, and whoever opens it meanwhile goes on with it.
 */
export const unsaved = new SvelteMap<string, Draft>();

export abstract class Draft {
  /** Who leaves while saving fails is asked once what to do. `kept` is the answer to go on trying. */
  place = $state<'open' | 'left' | 'kept'>('open');
  /** True until everything is on the disk. */
  dirty = $state(false);
  /** Why the last save failed. Empty when it worked. */
  problem = $state('');

  abstract readonly kind: Kind;
  abstract readonly id: string;
  /** What the user calls it, can be empty. */
  abstract readonly title: string;
  /** Saves at once. Never fails, `dirty` tells whether it worked. */
  abstract flush(): Promise<void>;
  /** Throws away what is not saved. */
  abstract discard(): void;

  protected touched(): void {
    this.dirty = true;
    unsaved.set(draftKey(this.kind, this.id), this);
  }

  protected settled(): void {
    this.dirty = false;
    this.problem = '';
    const key = draftKey(this.kind, this.id);
    if (unsaved.get(key) === this) unsaved.delete(key);
  }

  /** Runs a save and remembers why it failed. A message appears only while somebody works on it. */
  protected async try<T>(save: () => Promise<T>): Promise<T | undefined> {
    const work = async () => {
      try {
        const saved = await save();
        this.problem = '';
        return saved;
      } catch (e) {
        const message = e instanceof Error ? e.message : String(e);
        this.problem = translated(message) ?? message;
        throw e;
      }
    };
    return this.place === 'open' ? attempt(work) : work().catch(() => undefined);
  }
}
