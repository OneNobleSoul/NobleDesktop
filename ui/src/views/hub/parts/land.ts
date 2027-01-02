import { reducedMotion } from '../state/visuals.svelte';

/** So long the content above a section may still grow. */
const SETTLE_MS = 2000;

/** Leads to a section and lets it glow. What loads above it meanwhile does not push it away again, until the user does something. */
export function land(section: HTMLElement): void {
  const over = new AbortController();
  let glow: Animation | undefined;
  const sizes = new ResizeObserver(() => {
    if (!glow) {
      section.tabIndex = -1;
      section.focus({ preventScroll: true });
    }
    section.scrollIntoView({ behavior: reducedMotion() ? 'auto' : 'smooth', block: 'start' });
    const lit = { background: 'rgb(var(--accent-rgb) / 0.16)', boxShadow: '0 0 0 14px rgb(var(--accent-rgb) / 0.16)' };
    glow?.cancel();
    glow = section.animate([lit, { ...lit, offset: 0.6 }, {}], 1800);
  });
  // Also calls back once at the start.
  sizes.observe(section.closest('.page') ?? section);
  over.signal.onabort = () => sizes.disconnect();
  for (const event of ['wheel', 'pointerdown', 'keydown']) addEventListener(event, () => over.abort(), { capture: true, passive: true, signal: over.signal });
  setTimeout(() => over.abort(), SETTLE_MS);
}
