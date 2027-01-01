const HOLD_MS = 550;
const TOLERANCE_PX = 6;
/** Parts that have a meaning of their own while the button is held down. */
const BUSY = 'button, a, input, textarea, select, [data-sort]';

/** Attachment: calls `run` when the primary button rests on the element for a moment. */
export const longPress = (run: () => void) => (element: HTMLElement): (() => void) => {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let start = { x: 0, y: 0 };
  const cancel = () => clearTimeout(timer);
  const down = (e: PointerEvent) => {
    cancel();
    if (e.button !== 0 || (e.target as Element).closest(BUSY)) return;
    start = { x: e.clientX, y: e.clientY };
    timer = setTimeout(run, HOLD_MS);
  };
  const move = (e: PointerEvent) => {
    if (Math.hypot(e.clientX - start.x, e.clientY - start.y) > TOLERANCE_PX) cancel();
  };
  element.addEventListener('pointerdown', down);
  element.addEventListener('pointermove', move);
  element.addEventListener('pointerup', cancel);
  element.addEventListener('pointercancel', cancel);
  element.addEventListener('pointerleave', cancel);
  return () => {
    cancel();
    element.removeEventListener('pointerdown', down);
    element.removeEventListener('pointermove', move);
    element.removeEventListener('pointerup', cancel);
    element.removeEventListener('pointercancel', cancel);
    element.removeEventListener('pointerleave', cancel);
  };
};
