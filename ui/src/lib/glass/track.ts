// Tells surfaces when they moved or changed their size. The browser only reports sizes, so positions
// are measured after everything that can move an element: dragging, scrolling, animations, settings.
import type { Area } from './screen';

type Listener = (area: Area) => void;

const tracked = new Map<Element, { listener: Listener; last: Area }>();
let sizes: ResizeObserver | undefined;
let frame = 0;
let late: ReturnType<typeof setTimeout> | undefined;

function measure(): void {
  frame = 0;
  for (const [element, entry] of tracked) {
    const r = element.getBoundingClientRect();
    const { last } = entry;
    if (r.x === last.x && r.y === last.y && r.width === last.w && r.height === last.h) continue;
    entry.last = { x: r.x, y: r.y, w: r.width, h: r.height };
    entry.listener(entry.last);
  }
}

/** Measures all surfaces before the next frame, once for any number of calls. */
export function remeasure(): void {
  if (tracked.size > 0) frame ||= requestAnimationFrame(measure);
}

const onPointer = (e: PointerEvent): void => {
  if (e.buttons !== 0 || e.type === 'pointerup') remeasure();
};

/** The window itself may still be on its way when its new size arrives. */
const onWindow = (): void => {
  remeasure();
  clearTimeout(late);
  late = setTimeout(remeasure, 250);
};

const passive = { capture: true, passive: true };

function listen(): void {
  sizes = new ResizeObserver(remeasure);
  window.addEventListener('resize', onWindow);
  window.addEventListener('focus', onWindow);
  window.addEventListener('scroll', remeasure, passive);
  window.addEventListener('pointermove', onPointer, passive);
  window.addEventListener('pointerup', onPointer, passive);
  window.addEventListener('transitionend', remeasure, passive);
  window.addEventListener('animationend', remeasure, passive);
}

function unlisten(): void {
  sizes?.disconnect();
  sizes = undefined;
  cancelAnimationFrame(frame);
  clearTimeout(late);
  frame = 0;
  window.removeEventListener('resize', onWindow);
  window.removeEventListener('focus', onWindow);
  window.removeEventListener('scroll', remeasure, passive);
  window.removeEventListener('pointermove', onPointer, passive);
  window.removeEventListener('pointerup', onPointer, passive);
  window.removeEventListener('transitionend', remeasure, passive);
  window.removeEventListener('animationend', remeasure, passive);
}

/** Calls the listener with the area inside of the page, now and after every change. */
export function track(element: Element, listener: Listener): () => void {
  if (tracked.size === 0) listen();
  tracked.set(element, { listener, last: { x: NaN, y: NaN, w: 0, h: 0 } });
  sizes?.observe(element);
  remeasure();
  return () => {
    tracked.delete(element);
    sizes?.unobserve(element);
    if (tracked.size === 0) unlisten();
  };
}
