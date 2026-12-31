import { describe, expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { currentBlock, remaining, sessionPlan } from './plan';

const f = { ...defaultSettings().focus, rounds: 3 };

describe('sessionPlan', () => {
  it('ends with the long break', () => {
    expect(sessionPlan('pomodoro', f).map((b) => b.minutes)).toEqual([25, 5, 25, 5, 25, 15]);
    expect(sessionPlan('sprint', f).map((b) => b.minutes)).toEqual([10, 3, 10, 3, 10, 15]);
    expect(sessionPlan('deep', f).map((b) => b.kind)).toEqual(['work', 'longBreak']);
  });
});

describe('currentBlock', () => {
  const plan = sessionPlan('pomodoro', f);
  it('follows phase and round', () => {
    expect(currentBlock(plan, { phase: 'idle', round: 1 })).toBe(-1);
    expect(currentBlock(plan, { phase: 'work', round: 1 })).toBe(0);
    expect(currentBlock(plan, { phase: 'break', round: 2 })).toBe(3);
    expect(currentBlock(plan, { phase: 'longBreak', round: 3 })).toBe(5);
    expect(currentBlock(plan, { phase: 'work', round: 9 })).toBe(5);
  });
});

describe('remaining', () => {
  it('counts down only while running', () => {
    expect(remaining({ running: true, endsAt: 5000, remainingMs: 1 }, 2000)).toBe(3000);
    expect(remaining({ running: true, endsAt: 5000, remainingMs: 1 }, 9000)).toBe(0);
    expect(remaining({ running: false, endsAt: 5000, remainingMs: 700 }, 2000)).toBe(700);
  });
});
