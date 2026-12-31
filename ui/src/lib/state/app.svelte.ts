import { call, on, type DeepPartial } from '../ipc';
import type { Env, Settings } from '../types';
import { mergePatch } from '../util/merge';
import { setLanguage } from './i18n.svelte';

interface AppState {
  settings: Settings;
  env: Env;
  ready: boolean;
}

/** Settings and environment for every window. Read it anywhere, change it only through `patch`. */
export const app = $state<AppState>({ settings: undefined as never, env: undefined as never, ready: false });

let pending = 0;
let queued: DeepPartial<Settings> | undefined;
let timer: ReturnType<typeof setTimeout> | undefined;

function accept(next: Settings): void {
  app.settings = next;
  setLanguage(next.language);
}

export async function initApp(): Promise<void> {
  const [settings, env] = await Promise.all([call('get_settings'), call('get_env')]);
  accept(settings);
  app.env = env;
  app.ready = true;
  // While own changes are on their way, an older broadcast must not move a slider back.
  on('settings', (next) => {
    if (pending === 0 && queued === undefined) accept(next);
  });
}

async function flush(): Promise<void> {
  clearTimeout(timer);
  timer = undefined;
  if (!queued) return;
  const patch = queued;
  queued = undefined;
  pending++;
  try {
    const next = await call('patch_settings', { patch });
    if (pending === 1 && queued === undefined) accept(next);
  } catch (e) {
    console.error('patch_settings', e);
    accept(await call('get_settings'));
  } finally {
    pending--;
  }
}

/** Applies a change at once in this window and saves it shortly after. */
export function patch(change: DeepPartial<Settings>): void {
  // Arrays built from `app.settings` contain proxies, which cannot be cloned or sent.
  change = $state.snapshot(change) as DeepPartial<Settings>;
  app.settings = mergePatch(app.settings, change);
  if (change.language !== undefined) setLanguage(app.settings.language);
  // Merging two patches keeps explicit nulls, unlike applying them.
  queued = queued ? combine(queued, change) : change;
  timer ??= setTimeout(() => void flush(), 60);
}

export const flushSettings = flush;

function combine<T>(a: T, b: T): T {
  const both = [a, b].every((v) => v !== null && typeof v === 'object' && !Array.isArray(v));
  if (!both) return b;
  const out = { ...a } as Record<string, unknown>;
  for (const [k, v] of Object.entries(b as Record<string, unknown>)) out[k] = k in out ? combine(out[k], v) : v;
  return out as T;
}

export const enabled = (id: keyof Settings['modules']): boolean => app.settings.modules[id] !== false;
