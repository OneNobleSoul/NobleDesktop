import { describe, expect, it } from 'vitest';
import { keyNames, step } from './panel';

const key = (name: string, ctrlKey = false) => ({ key: name, ctrlKey }) as KeyboardEvent;

describe('step', () => {
  it('moves and stops at the ends', () => {
    expect(step(key('ArrowDown'), 0, 3)).toBe(1);
    expect(step(key('ArrowDown'), 2, 3)).toBe(2);
    expect(step(key('PageUp'), 2, 3)).toBe(0);
    expect(step(key('End', true), 0, 3)).toBe(2);
    expect(step(key('ArrowDown'), 0, 0)).toBe(0);
  });
  it('leaves typing alone', () => {
    expect(step(key('Home'), 1, 3)).toBeNull();
    expect(step(key('a'), 1, 3)).toBeNull();
  });
});

describe('keyNames', () => {
  it('uses the labels of the keyboard', () => {
    expect(keyNames('Ctrl+Alt+Space', 'de')).toBe('Strg Alt Leertaste');
    expect(keyNames('Ctrl+Alt+Space', 'en')).toBe('Ctrl Alt Space');
  });
});
