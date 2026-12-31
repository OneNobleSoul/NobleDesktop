import { translator } from '../state/i18n.svelte';

export interface Toast { id: number; text: string; tone: 'info' | 'error'; action?: { label: string; run: () => void } }

export const toasts = $state<Toast[]>([]);
let next = 1;

export function toast(text: string, options: { tone?: Toast['tone']; action?: Toast['action']; ms?: number } = {}): void {
  const id = next++;
  toasts.push({ id, text, tone: options.tone ?? 'info', action: options.action });
  setTimeout(() => dismiss(id), options.ms ?? (options.action ? 8000 : 4000));
}

export function dismiss(id: number): void {
  const i = toasts.findIndex((t) => t.id === id);
  if (i >= 0) toasts.splice(i, 1);
}

const t = translator({
  failed: ['Das hat nicht geklappt: {error}', 'That did not work: {error}'],
  windowsOnly: ['Das geht nur unter Windows.', 'This only works on Windows.'],
  denied: ['Windows hat den Zugriff verweigert.', 'Windows denied access.'],
  full: ['Der Datenträger ist voll.', 'The disk is full.'],
  gone: ['Das gibt es nicht mehr.', 'This no longer exists.'],
  nothingToUndo: ['Es gibt nichts zum Zurücknehmen.', 'There is nothing to undo.'],
  silent: ['Gerade läuft nichts.', 'Nothing is playing.'],
  player: ['Das kann dieser Player nicht.', 'This player cannot do that.'],
  uninstaller: ['Das Deinstallationsprogramm fehlt.', 'The uninstaller is missing.'],
});

/** The backend reports in English. These are the messages people can run into in daily use. */
const known: [message: RegExp, text: Parameters<typeof t>[0]][] = [
  [/^only available on Windows$/, 'windowsOnly'],
  [/\(0x80070005\)$|\(os error 5\)$/, 'denied'],
  [/\(0x80070070\)$|\(os error 112\)$/, 'full'],
  [/^not found: | no longer (exists|there|available)$| does not exist$/, 'gone'],
  [/^nothing to undo$/i, 'nothingToUndo'],
  [/^nothing is playing$/, 'silent'],
  [/^the media player does not support this$/, 'player'],
  [/^the uninstaller of this program is missing$/, 'uninstaller'],
];

/** The message in the language of the user, if it is a known one. */
export function translated(message: string): string | undefined {
  const match = known.find(([pattern]) => pattern.test(message));
  return match && t(match[1]);
}

/** What the backend answers when the user says no, for example to the administrator prompt. */
const CANCELLED = 'cancelled';

/** Runs an action and shows its error instead of failing silently. Saying no is not an error. */
export async function attempt<T>(work: () => Promise<T>): Promise<T | undefined> {
  try {
    return await work();
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    if (message !== CANCELLED) toast(translated(message) ?? t('failed', { error: message }), { tone: 'error', ms: 7000 });
    return undefined;
  }
}
