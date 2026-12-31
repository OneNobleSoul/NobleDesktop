import type { Look } from '$lib/types';

/**
 * A few looks that differ as much as possible: every pick brings a new material or a new scene,
 * and dark and light ones take turns.
 */
export function firstLooks(looks: readonly Look[], count = 6): Look[] {
  const rest = looks.filter((l) => l.builtin);
  const out: Look[] = [];
  while (out.length < count && rest.length) {
    const last = out.at(-1)?.appearance.palette.scheme;
    const rating = (l: Look) =>
      (l.appearance.palette.scheme !== last ? 2 : 0) +
      (out.some((o) => o.appearance.surface.material === l.appearance.surface.material) ? 0 : 2) +
      (out.some((o) => o.appearance.surface.font === l.appearance.surface.font) ? 0 : 1);
    const best = rest.reduce((a, b) => (rating(b) > rating(a) ? b : a));
    out.push(best);
    rest.splice(rest.indexOf(best), 1);
  }
  return out;
}
