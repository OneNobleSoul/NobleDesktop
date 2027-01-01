import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Opener } from './opener.svelte';

const now = { hover: true, quiet: false, blocked: false, held: false };
let opener: Opener;

beforeEach(() => {
  vi.useFakeTimers();
  Object.assign(now, { hover: true, quiet: false, blocked: false, held: false });
  opener = new Opener({ hover: () => now.hover, quiet: () => now.quiet, blocked: () => now.blocked, held: () => now.held });
});
afterEach(() => {
  opener.stop();
  vi.useRealTimers();
});

const wait = (ms: number) => vi.advanceTimersByTime(ms);

describe('opening', () => {
  it('needs a short rest', () => {
    opener.pointer(true);
    wait(149);
    expect(opener.open).toBe(false);
    wait(1);
    expect(opener.open).toBe(true);
  });
  it('ignores a pointer that only passes by', () => {
    opener.pointer(true);
    wait(100);
    opener.pointer(false);
    wait(1000);
    expect(opener.open).toBe(false);
  });
  it('does not start over with every move on the edge', () => {
    opener.pointer(true);
    wait(100);
    opener.pointer(true);
    wait(50);
    expect(opener.open).toBe(true);
  });
  it('takes more time above a maximized window', () => {
    now.quiet = true;
    opener.pointer(true);
    wait(399);
    expect(opener.open).toBe(false);
    wait(1);
    expect(opener.open).toBe(true);
  });
  it('waits for a click when opening by touch is switched off', () => {
    now.hover = false;
    opener.pointer(true);
    wait(5000);
    expect(opener.open).toBe(false);
    opener.show();
    expect(opener.open).toBe(true);
  });
  it('waits until an announcement is gone', () => {
    now.blocked = true;
    opener.pointer(true);
    wait(1000);
    expect(opener.open).toBe(false);
    now.blocked = false;
    wait(150);
    expect(opener.open).toBe(true);
  });
  it('leaves the place to what a click on an announcement has opened', () => {
    now.blocked = true;
    opener.pointer(true);
    wait(1000);
    now.blocked = false;
    opener.rest();
    wait(5000);
    expect(opener.open).toBe(false);
    opener.pointer(false);
    opener.pointer(true);
    wait(150);
    expect(opener.open).toBe(true);
  });
});

describe('closing', () => {
  beforeEach(() => {
    opener.pointer(true);
    wait(150);
  });
  it('comes a moment after the pointer has left', () => {
    opener.pointer(false);
    wait(299);
    expect(opener.open).toBe(true);
    wait(1);
    expect(opener.open).toBe(false);
  });
  it('is called off when the pointer returns', () => {
    opener.pointer(false);
    wait(200);
    opener.pointer(true);
    wait(1000);
    expect(opener.open).toBe(true);
  });
  it('waits until the user has finished typing', () => {
    now.held = true;
    opener.pointer(false);
    wait(5000);
    expect(opener.open).toBe(true);
    now.held = false;
    wait(300);
    expect(opener.open).toBe(false);
  });
  it('by key lasts until the pointer has left and returned', () => {
    opener.hide();
    wait(5000);
    expect(opener.open).toBe(false);
    opener.pointer(false);
    opener.pointer(true);
    wait(150);
    expect(opener.open).toBe(true);
  });
});

it('closes by itself when it was opened without the pointer', () => {
  opener.show();
  wait(300);
  expect(opener.open).toBe(false);
});
