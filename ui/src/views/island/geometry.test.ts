import { describe, expect, it } from 'vitest';
import { below, CAPSULE_H, contains, EDGE, frame, GAP, HANDLE, onButton, PANEL, reaches, regions, STAGE, TOAST, type Shape } from './geometry';

const shape = (part: Partial<Shape> = {}): Shape => ({ open: false, capsule: 0, hover: true, floating: false, flat: false, toasts: 0, ...part });
const at = (part: Partial<Shape>, x: number, y: number) => reaches(STAGE.w, shape(part), { x, y });
const middle = STAGE.w / 2;

describe('regions', () => {
  it('leaves every click to the windows below while nothing is going on', () => {
    expect(regions(STAGE.w, shape())).toEqual([]);
  });
  it('takes clicks at the edge only when a click has to open the island', () => {
    expect(regions(STAGE.w, shape({ hover: false }))).toEqual([{ x: (STAGE.w - EDGE.w) / 2, y: 0, ...EDGE }]);
    expect(regions(STAGE.w, shape({ hover: false, open: true }))).toHaveLength(1);
  });
  it('reaches from the capsule up to the screen edge', () => {
    expect(regions(STAGE.w, shape({ capsule: 200 }))).toEqual([{ x: 200, y: 0, w: 200, h: GAP + CAPSULE_H }]);
  });
  it('ends further up on a low screen', () => {
    const { gap, h } = frame(true);
    expect(gap + h).toBeLessThan(GAP + CAPSULE_H);
    expect(regions(STAGE.w, shape({ capsule: 200, flat: true }))).toEqual([{ x: 200, y: 0, w: 200, h: gap + h }]);
    expect(below(shape({ capsule: 200, flat: true }))).toBe(gap + h + 10);
  });
  it('offers a handle below a dock that hides itself', () => {
    expect(regions(STAGE.w, shape({ floating: true, hover: false }))).toEqual([{ x: (STAGE.w - HANDLE.w) / 2, y: 0, ...HANDLE }]);
  });
  it('keeps everything inside of the window', () => {
    for (const open of [true, false]) {
      for (const area of regions(STAGE.w, shape({ open, capsule: 340, toasts: 5 }))) {
        expect(area.x).toBeGreaterThanOrEqual(0);
        expect(area.x + area.w).toBeLessThanOrEqual(STAGE.w);
        expect(area.y + area.h).toBeLessThanOrEqual(STAGE.h);
      }
    }
  });
  it('puts messages below the island without touching it', () => {
    for (const part of [{ open: true }, { capsule: 200 }]) {
      const [island, toast] = regions(STAGE.w, shape({ ...part, toasts: 1 }));
      expect(toast!.y).toBe(below(shape(part)));
      expect(toast!.y).toBeGreaterThan(island!.y + island!.h);
    }
  });
});

describe('reaches', () => {
  it('answers to the edge although the strip lets clicks through', () => {
    expect(at({}, middle, 0)).toBe(true);
    expect(at({}, middle, EDGE.h)).toBe(false);
    expect(at({}, middle - EDGE.w / 2 - 1, 0)).toBe(false);
  });
  it('covers the whole panel while it is open', () => {
    expect(at({ open: true }, middle, GAP + PANEL.h - 1)).toBe(true);
    expect(at({ open: true }, middle, GAP + PANEL.h)).toBe(false);
  });
  it('does not open because of a message, but stays open on it', () => {
    const y = (part: Partial<Shape>) => below(shape(part)) + TOAST.h / 2;
    expect(at({ capsule: 200, toasts: 1 }, middle, y({ capsule: 200 }))).toBe(false);
    expect(at({ open: true, toasts: 1 }, middle, y({ open: true }))).toBe(true);
  });
});

it('knows the button at the right end of the closed island', () => {
  const on = (x: number, button = 80, y = 10) => onButton(STAGE.w, { capsule: 300, flat: false }, button, { x, y });
  expect([369, 370, 449, 450].map((x) => on(x))).toEqual([false, true, true, false]);
  expect(on(449, 0)).toBe(false);
  expect(on(400, 80, GAP + CAPSULE_H)).toBe(false);
});

it('counts the right and lower side of an area as outside', () => {
  const area = { x: 10, y: 10, w: 5, h: 5 };
  expect(contains(area, { x: 10, y: 10 })).toBe(true);
  expect(contains(area, { x: 15, y: 10 })).toBe(false);
  expect(contains(area, { x: 10, y: 15 })).toBe(false);
});
