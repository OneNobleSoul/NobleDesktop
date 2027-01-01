import { call } from './ipc';

/** The backend has the same limit per window. */
const PER_MINUTE = 20;
const MINUTE = 60_000;
const LONGEST = 200;

/** Errors of the last minute and when they were reported. */
const recent = new Map<string, number>();

/** One line for the log, or null for what is no fault. A syntax error can quote what somebody has written. */
function describe(error: unknown): string | null {
  const text = error instanceof SyntaxError ? error.name : error instanceof Error ? `${error.name}: ${error.message}` : String(error);
  // Browsers report this when a layout takes two frames to settle.
  if (text.includes('ResizeObserver loop')) return null;
  return text.replace(/\s+/g, ' ').trim().slice(0, LONGEST) || null;
}

/** Writes an error of this window into the log, the same one only once a minute. */
export function logError(error: unknown, now = Date.now()): void {
  const message = describe(error);
  for (const [old, at] of recent) if (now - at >= MINUTE) recent.delete(old);
  if (!message || recent.has(message) || recent.size >= PER_MINUTE) return;
  recent.set(message, now);
  const view = new URLSearchParams(location.search).get('view') ?? 'hub';
  // Nothing to tell anybody when even this fails, and an error here must not report itself.
  call('ui_error', { view: view.replace(/[^a-z0-9-]/g, '').slice(0, 32), message }).catch(() => {});
}

/** Everything nobody has caught goes into the log. */
export function watchErrors(): void {
  window.addEventListener('error', (e) => logError(e.error ?? e.message));
  window.addEventListener('unhandledrejection', (e) => logError(e.reason));
}
