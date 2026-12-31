// One subscription per data source, however many widgets show it.
import { isPreview } from '../context';

export interface Live<T> {
  readonly value: T;
  readonly status: 'loading' | 'ready' | 'error';
  readonly error: string;
  reload(): void;
}

interface SourceOptions<T> {
  initial: T;
  load: () => Promise<T>;
  /** Starts listening and returns the function that stops it. */
  listen?: (set: (value: T) => void, reload: () => void) => () => void;
  /** Shown in previews instead of real data. */
  sample: () => T;
}

/**
 * Returns a hook for components. The first user starts the source, the last one stops it.
 * With `active` a component only counts as user while the function returns true.
 * A later answer of `load` never overwrites a newer event.
 */
export function source<T>({ initial, load, listen, sample }: SourceOptions<T>): (active?: () => boolean) => Live<T> {
  let value = $state.raw(initial);
  let status = $state.raw<Live<T>['status']>('loading');
  let error = $state.raw('');
  let users = 0;
  let version = 0;
  let stop: (() => void) | undefined;

  const set = (next: T) => {
    version++;
    value = next;
    status = 'ready';
    error = '';
  };
  const reload = () => {
    const started = ++version;
    load().then(
      (next) => started === version && set(next),
      (e: unknown) => {
        if (started !== version) return;
        // Old data is better than an error message.
        if (status !== 'ready') status = 'error';
        error = e instanceof Error ? e.message : String(e);
      },
    );
  };

  const live: Live<T> = {
    get value() { return value; },
    get status() { return status; },
    get error() { return error; },
    reload,
  };

  return (active) => {
    if (isPreview()) return { value: sample(), status: 'ready', error: '', reload: () => {} };
    // Settings come as a new object with every save. Only another answer may stop or start the source.
    const on = $derived(!active || active());
    $effect(() => {
      if (!on) return;
      if (users++ === 0) {
        stop = listen?.(set, reload);
        reload();
      }
      return () => {
        if (--users > 0) return;
        version++;
        stop?.();
        stop = undefined;
      };
    });
    return live;
  };
}
