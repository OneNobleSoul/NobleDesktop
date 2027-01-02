import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { land } from './land';

let grow = (): void => {};
const disconnect = vi.fn();
const scroll = vi.fn();
const glow = { cancel: vi.fn() };
let section: HTMLElement;

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  vi.stubGlobal('matchMedia', () => ({ matches: false }));
  vi.stubGlobal('ResizeObserver', class {
    constructor(changed: () => void) { grow = changed; }
    observe(): void { grow(); }
    disconnect = disconnect;
  });
  document.body.innerHTML = '<div class="page"><section></section></div>';
  section = document.querySelector('section')!;
  section.scrollIntoView = scroll;
  section.animate = vi.fn(() => glow as unknown as Animation);
});
afterEach(() => {
  vi.runAllTimers();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

it('keeps the section in place while the content above it still loads', () => {
  land(section);
  expect(document.activeElement).toBe(section);
  expect(scroll).toHaveBeenCalledOnce();
  grow();
  expect(scroll).toHaveBeenCalledTimes(2);
  expect(glow.cancel).toHaveBeenCalledOnce();
  expect(disconnect).not.toHaveBeenCalled();
  vi.advanceTimersByTime(2000);
  expect(disconnect).toHaveBeenCalledOnce();
});

it.each(['wheel', 'pointerdown', 'keydown'])('leaves the page to the user after %s', (event) => {
  land(section);
  section.dispatchEvent(new Event(event));
  expect(disconnect).toHaveBeenCalledOnce();
});
