import type { AudioSession } from '$lib/types';

/** What is playing comes first, both parts sorted by name so rows keep their place. */
export function sortSessions(sessions: AudioSession[], language: string): { playing: AudioSession[]; quiet: AudioSession[] } {
  const byName = new Intl.Collator(language).compare;
  const sorted = [...sessions].sort((a, b) => byName(a.name, b.name) || byName(a.id, b.id));
  return { playing: sorted.filter((s) => s.active), quiet: sorted.filter((s) => !s.active) };
}

export const wheelVolume = (volume: number, deltaY: number): number => Math.round(Math.min(1, Math.max(0, volume - Math.sign(deltaY) * 0.02)) * 100) / 100;

/** Sends at most one value per interval and always the last one. */
export function throttle<T>(send: (value: T) => void, ms: number): (value: T) => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let waiting: { value: T } | undefined;
  const next = () => {
    timer = undefined;
    if (!waiting) return;
    send(waiting.value);
    waiting = undefined;
    timer = setTimeout(next, ms);
  };
  return (value) => {
    waiting = { value };
    if (!timer) next();
  };
}
