import { attempt } from '$lib/components/toast.svelte';
import { items } from '$lib/ipc';
import type { Note } from '$lib/types';

/**
 * Changes made in the week. They show at once, so a card stays where it was dropped, and go back
 * when they cannot be saved.
 */
export class Plans {
  #own = $state.raw<Record<string, Note>>({});

  /** The notes with these changes, until the list of the backend has them too. */
  merge(notes: readonly Note[]): Note[] {
    return notes.map((n) => {
      const own = this.#own[n.id];
      return own && own.updatedAt > n.updatedAt ? own : n;
    });
  }

  async change(note: Note, part: Partial<Note>): Promise<boolean> {
    const { id } = note;
    const mine = { ...note, ...part, updatedAt: Infinity };
    this.#own = { ...this.#own, [id]: mine };
    const saved = await attempt(() => items('notes').save({ id, ...part }));
    // A later change of the same note is still on its way and has the last word.
    if (this.#own[id] === mine) {
      const { [id]: _, ...rest } = this.#own;
      this.#own = saved ? { ...rest, [id]: saved } : rest;
    }
    return saved !== undefined;
  }
}
