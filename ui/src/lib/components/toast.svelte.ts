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

/** Runs an action and shows its error instead of failing silently. */
export async function attempt<T>(work: () => Promise<T>): Promise<T | undefined> {
  try {
    return await work();
  } catch (e) {
    toast(e instanceof Error ? e.message : String(e), { tone: 'error', ms: 7000 });
    return undefined;
  }
}
