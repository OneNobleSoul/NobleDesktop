import { on, type Events } from '../ipc';

/** Loads a value once and follows its event. A late first answer never replaces a newer event. */
export function live<E extends keyof Events>(event: E, load: () => Promise<Events[E]>, set: (value: Events[E]) => void): () => void {
  let done = false;
  const off = on(event, (value) => {
    done = true;
    set(value);
  });
  load().then(
    (value) => {
      if (!done) set(value);
    },
    // Without a first value the view keeps its empty state until an event arrives.
    (e: unknown) => console.info(event, e),
  );
  return () => {
    done = true;
    off();
  };
}
