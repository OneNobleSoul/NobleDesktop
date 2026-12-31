import { call, on } from '$lib/ipc';
import type { Look } from '$lib/types';

/** All looks, built-in and own. Filled by `watchLooks`. Looks are replaced as a whole, never edited in place. */
class Library {
  looks = $state.raw<Look[]>([]);
  state = $state<'loading' | 'ready' | 'failed'>('loading');
}
export const library = new Library();

export async function loadLooks(): Promise<void> {
  try {
    library.looks = await call('list_looks');
    library.state = 'ready';
  } catch {
    library.state = 'failed';
  }
}

export function watchLooks(): () => void {
  void loadLooks();
  return on('looks', () => void loadLooks());
}
