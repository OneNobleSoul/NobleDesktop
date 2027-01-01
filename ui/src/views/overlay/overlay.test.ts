import { describe, expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import type { GuardWarning, UnreadState } from '$lib/types';
import { bodyRect, bubbleSpot, moved } from './place';
import { freshMessages, lasting, Speeches, type Speech } from './speech.svelte';
import { weatherEffect } from './weather-effect';

describe('bubble position', () => {
  const body = { x: 900, y: 940, w: 60, h: 90 };
  it('sits above the head and points at it', () => {
    const s = bubbleSpot(body, 280, 100, 1920, 1040);
    expect(s.side).toBe('above');
    expect(s.y + 100).toBeLessThan(body.y);
    expect(s.x + s.tip).toBeCloseTo(930);
  });
  it('stays on the screen at the edges', () => {
    const right = bubbleSpot({ ...body, x: 1870 }, 280, 100, 1920, 1040);
    expect(right.x + 280).toBeLessThanOrEqual(1910);
    expect(right.tip).toBeLessThanOrEqual(258);
  });
  it('moves beside the animal below the upper edge', () => {
    expect(bubbleSpot({ ...body, y: 30 }, 280, 100, 1920, 1040).side).toBe('right');
    expect(bubbleSpot({ ...body, x: 1700, y: 30 }, 280, 100, 1920, 1040).side).toBe('left');
  });
});

describe('touch area', () => {
  it('mirrors with the direction', () => {
    const r = bodyRect('walk', true, 500, 800, 100);
    const l = bodyRect('walk', false, 500, 800, 100);
    expect(r.w).toBe(l.w);
    expect(500 - r.x).toBeCloseTo(l.x + l.w - 500);
  });
  it('covers most of the animal and stays inside the drawing', () => {
    for (const pose of ['sit', 'eat', 'bat', 'roll', 'yawn', 'scratch'] as const) {
      const r = bodyRect(pose, true, 500, 800, 100);
      expect(r.x, pose).toBeGreaterThanOrEqual(450);
      expect(r.x + r.w, pose).toBeLessThanOrEqual(550);
      expect(r.y + r.h, pose).toBeCloseTo(802, 0);
      expect(r.w * r.h, pose).toBeGreaterThan(4000);
    }
  });
  it('reports only changes of more than a few pixels', () => {
    const a = [{ x: 10, y: 10, w: 50, h: 50 }];
    expect(moved(a, [{ x: 14, y: 10, w: 50, h: 50 }])).toBe(false);
    expect(moved(a, [{ x: 20, y: 10, w: 50, h: 50 }])).toBe(true);
    expect(moved(a, [])).toBe(true);
  });
});

describe('speech', () => {
  const warning = (match: string, graceSec = 15): GuardWarning => ({ title: match, process: 'chrome.exe', match, graceSec, action: 'closeTab' });
  const say = (text: string): Speech => ({ kind: 'say', text, ms: 3000 });

  it('shows one bubble after the other', () => {
    const s = new Speeches();
    s.say(say('a'));
    s.say(say('b'));
    expect(s.current).toMatchObject({ text: 'a' });
    s.next();
    expect(s.current).toMatchObject({ text: 'b' });
    s.next();
    expect(s.current).toBeUndefined();
  });

  it('lets the guard interrupt and continues afterwards', () => {
    const s = new Speeches();
    s.say(say('a'));
    s.warn(warning('YouTube'), 1000);
    expect(s.current).toMatchObject({ kind: 'guard', endsAt: 16_000 });
    const open = s.current;
    s.warn(warning('YouTube', 14), 2000);
    expect(s.current).toBe(open);
    s.clearGuard();
    expect(s.current).toMatchObject({ text: 'a' });
  });

  it('takes a warning about something else at once', () => {
    const s = new Speeches();
    s.warn(warning('YouTube'), 0);
    s.warn(warning('Reddit'), 5000);
    expect(s.current).toMatchObject({ kind: 'guard', warning: { match: 'Reddit' }, endsAt: 20_000 });
    s.clearGuard();
    expect(s.current).toBeUndefined();
  });

  it('replaces the count of the same service', () => {
    const s = new Speeches();
    const unread = (count: number): Speech => ({ kind: 'unread', service: { id: 'w', name: 'WhatsApp', count } });
    s.say(unread(1));
    s.say(unread(2));
    expect(s.current).toMatchObject({ service: { count: 2 } });
    s.next();
    expect(s.current).toBeUndefined();
  });

  it('knows which messages are new', () => {
    const w = (count: number): UnreadState => ({ id: 'w', name: 'WhatsApp', count });
    expect(freshMessages([w(2)], [w(3)])).toHaveLength(1);
    expect(freshMessages([w(2)], [w(1)])).toHaveLength(0);
    expect(freshMessages([], [w(1)])).toHaveLength(1);
  });

  it('keeps the guard until it is done', () => {
    expect(lasting({ kind: 'guard', warning: warning('x'), endsAt: 0 })).toBe(Infinity);
    expect(lasting(say('x'))).toBe(3000);
  });
});

describe('weather', () => {
  const base = { ...defaultSettings().appearance.effects, kind: 'fireflies' as const, wind: -0.2 };
  it('brings the rain from outside', () => {
    expect(weatherEffect(base, 'showers', 25)).toEqual({ kind: 'rain', intensity: 0.8, wind: -0.5 });
  });
  it('keeps the effect of the look in dry weather', () => {
    expect(weatherEffect(base, 'clear', 5)).toBe(base);
  });
});
