import { toast, translated } from '../components/toast.svelte';
import { call, on, type DeepPartial } from '../ipc';
import type { Env, Settings } from '../types';
import { mergePatch } from '../util/merge';
import { watchGuests } from '../widgets/guests.svelte';
import { setLanguage, translator } from './i18n.svelte';

const t = translator({ failed: ['Die Einstellung ließ sich nicht speichern. {reason}', 'The setting could not be saved. {reason}'] });
/** Failures that follow each other this quickly share one message, for example while a slider is dragged. */
const SERIES_MS = 2000;

interface AppState {
  settings: Settings;
  env: Env;
  ready: boolean;
}

/** Settings and environment for every window. Read it anywhere, change it only through `patch`. */
export const app = $state<AppState>({ settings: undefined as never, env: undefined as never, ready: false });

/** Changes that are not on their way yet. */
let queued: DeepPartial<Settings> | undefined;
let timer: ReturnType<typeof setTimeout> | undefined;
/** Saves run one after another, because two at once could be stored in the wrong order. */
let tail: Promise<void> = Promise.resolve();
/** The save that has not started yet. It will take everything that is queued by then. */
let waiting: Promise<void> | undefined;
let saving = false;
/** What this window shows may differ from what is stored. */
let stale = false;
let failedAt = -Infinity;

function accept(settings: Settings): void {
  app.settings = settings;
  setLanguage(settings.language);
}

export async function initApp(): Promise<void> {
  const [settings, env] = await Promise.all([call('get_settings'), call('get_env')]);
  accept(settings);
  app.env = env;
  app.ready = true;
  watchGuests();
  // While own changes are on their way, an older broadcast must not move a slider back.
  on('settings', (stored) => {
    if (saving || queued) stale = true;
    else accept(stored);
  });
}

/** Sends everything that is queued. Never rejects, so the saves after it still run. */
async function save(): Promise<void> {
  saving = true;
  if (queued) {
    const patch = queued;
    const again = Date.now() - failedAt < SERIES_MS;
    queued = undefined;
    try {
      const stored = await call('patch_settings', { patch });
      if (!queued && !stale) accept(stored);
    } catch (e) {
      console.error('patch_settings', e);
      const reason = e instanceof Error ? e.message : String(e);
      if (!again) toast(t('failed', { reason: translated(reason) ?? reason }), { tone: 'error', ms: 7000 });
      failedAt = Date.now();
      stale = true;
    }
  }
  while (stale && !queued) {
    stale = false;
    try {
      const stored = await call('get_settings');
      if (!queued && !stale) accept(stored);
    } catch (e) {
      console.error('get_settings', e);
    }
  }
  saving = false;
}

/** Saves at once. Resolves when every change made before the call is stored, or has failed with a message. */
export function flushSettings(): Promise<void> {
  clearTimeout(timer);
  timer = undefined;
  waiting ??= tail.then(() => {
    waiting = undefined;
    return save();
  });
  return (tail = waiting);
}

/** Applies a change at once in this window and saves it shortly after. */
export function patch(change: DeepPartial<Settings>): void {
  // Arrays built from `app.settings` contain proxies, which cannot be cloned or sent.
  change = $state.snapshot(change) as DeepPartial<Settings>;
  app.settings = mergePatch(app.settings, change);
  if (change.language !== undefined) setLanguage(app.settings.language);
  // Merging two patches keeps explicit nulls, unlike applying them.
  queued = queued ? combine(queued, change) : change;
  timer ??= setTimeout(() => void flushSettings(), 60);
}

function combine<T>(a: T, b: T): T {
  const both = [a, b].every((v) => v !== null && typeof v === 'object' && !Array.isArray(v));
  if (!both) return b;
  const out = { ...a } as Record<string, unknown>;
  for (const [k, v] of Object.entries(b as Record<string, unknown>)) out[k] = k in out ? combine(out[k], v) : v;
  return out as T;
}

export const enabled = (id: keyof Settings['modules']): boolean => app.settings.modules[id] !== false;
