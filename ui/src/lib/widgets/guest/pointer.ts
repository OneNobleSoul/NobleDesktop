import type { GuestPointer } from './host';

/**
 * Attachment: reports the mouse over an element for a widget, whose frame gets no real events. With a real click
 * its page could write to the clipboard and take the keyboard.
 */
export const forward = (send: (event: GuestPointer) => void) => (element: HTMLElement): (() => void) => {
  let held = false;
  const tell = (kind: GuestPointer['kind'], e: PointerEvent | WheelEvent, dx = 0, dy = 0) => {
    const r = element.getBoundingClientRect();
    if (!r.width || !r.height) return;
    send({ kind, x: (e.clientX - r.left) / r.width, y: (e.clientY - r.top) / r.height, dx, dy, buttons: e.buttons & 1 });
  };
  const down = (e: PointerEvent) => {
    // The other buttons belong to the desk.
    if (e.button !== 0) return;
    held = true;
    element.setPointerCapture(e.pointerId);
    tell('down', e);
  };
  const move = (e: PointerEvent) => tell('move', e);
  const up = (e: PointerEvent) => {
    if (e.button !== 0 || !held) return;
    held = false;
    // A long press has opened the edit mode in the meantime. That was not meant for the widget.
    tell(element.closest('[inert]') ? 'leave' : 'up', e);
  };
  const leave = (e: PointerEvent) => {
    held = false;
    tell('leave', e);
  };
  const wheel = (e: WheelEvent) => tell('wheel', e, e.deltaX, e.deltaY);

  element.addEventListener('pointerdown', down);
  element.addEventListener('pointermove', move);
  element.addEventListener('pointerup', up);
  element.addEventListener('pointercancel', leave);
  element.addEventListener('pointerleave', leave);
  element.addEventListener('wheel', wheel, { passive: true });
  return () => {
    element.removeEventListener('pointerdown', down);
    element.removeEventListener('pointermove', move);
    element.removeEventListener('pointerup', up);
    element.removeEventListener('pointercancel', leave);
    element.removeEventListener('pointerleave', leave);
    element.removeEventListener('wheel', wheel);
  };
};
