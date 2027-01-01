import { expect, it, vi } from 'vitest';
import type { GuestPointer } from './host';
import { forward } from './pointer';

function setup() {
  const desk = document.createElement('div');
  const element = desk.appendChild(document.createElement('div'));
  element.getBoundingClientRect = () => ({ left: 100, top: 50, width: 200, height: 100 }) as DOMRect;
  element.setPointerCapture = vi.fn();
  const got: GuestPointer[] = [];
  const stop = forward((event) => got.push(event))(element);
  const fire = (type: string, init: MouseEventInit = {}) => element.dispatchEvent(new MouseEvent(type, { clientX: 150, clientY: 125, ...init }));
  return { desk, element, got, stop, fire, kinds: () => got.splice(0).map((e) => e.kind) };
}

it('tells places as parts of the widget, whatever its size on the screen', () => {
  const { got, fire, element } = setup();
  fire('pointerdown', { buttons: 1 });
  expect(got).toEqual([{ kind: 'down', x: 0.25, y: 0.75, dx: 0, dy: 0, buttons: 1 }]);
  element.dispatchEvent(new WheelEvent('wheel', { clientX: 100, clientY: 50, deltaY: 120 }));
  expect(got.at(-1)).toEqual({ kind: 'wheel', x: 0, y: 0, dx: 0, dy: 120, buttons: 0 });
});

it('leaves the other buttons to the desk', () => {
  const { got, fire } = setup();
  fire('pointerdown', { button: 2, buttons: 2 });
  fire('pointerup', { button: 2 });
  // Pressed somewhere else.
  fire('pointerup');
  expect(got).toEqual([]);
});

it('takes the press back when it opened the edit mode or was interrupted', () => {
  const { desk, fire, kinds } = setup();
  fire('pointerdown');
  fire('pointerup');
  expect(kinds()).toEqual(['down', 'up']);
  fire('pointerdown');
  desk.setAttribute('inert', '');
  fire('pointerup');
  expect(kinds()).toEqual(['down', 'leave']);
  fire('pointerdown');
  fire('pointercancel');
  fire('pointerup');
  expect(kinds()).toEqual(['down', 'leave']);
});

it('stops with the widget, and says nothing without a place', () => {
  const { element, fire, got, stop } = setup();
  element.getBoundingClientRect = () => new DOMRect();
  fire('pointermove');
  stop();
  element.getBoundingClientRect = () => new DOMRect(0, 0, 10, 10);
  fire('pointermove');
  expect(got).toEqual([]);
});
