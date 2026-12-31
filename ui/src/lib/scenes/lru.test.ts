import { describe, expect, it } from 'vitest';
import { LruCache } from './lru';

describe('LruCache', () => {
  it('drops the value that was not used for the longest time', () => {
    const cache = new LruCache<number>(2);
    cache.set('a', 1);
    cache.set('b', 2);
    cache.get('a');
    cache.set('c', 3);
    expect([cache.get('a'), cache.get('b'), cache.get('c')]).toEqual([1, undefined, 3]);
  });

  it('counts weights and reports every dropped value', () => {
    const dropped: string[] = [];
    const cache = new LruCache<string>(10, (v) => dropped.push(v));
    cache.set('a', 'A', 4);
    cache.set('b', 'B', 4);
    cache.set('c', 'C', 8);
    expect(dropped).toEqual(['A', 'B']);
    expect(cache.size).toBe(1);
  });

  it('keeps the newest value even when it is heavier than the limit', () => {
    const cache = new LruCache<string>(10);
    cache.set('big', 'B', 50);
    expect(cache.get('big')).toBe('B');
    cache.set('small', 'S', 1);
    expect(cache.get('big')).toBeUndefined();
  });

  it('replaces a value without counting it twice', () => {
    const cache = new LruCache<number>(10);
    for (let i = 0; i < 5; i++) cache.set('a', i, 6);
    cache.set('b', 9, 4);
    expect([cache.get('a'), cache.get('b')]).toEqual([4, 9]);
  });

  it('clears everything', () => {
    const dropped: number[] = [];
    const cache = new LruCache<number>(5, (v) => dropped.push(v));
    cache.set('a', 1);
    cache.set('b', 2);
    cache.clear();
    expect([cache.size, dropped]).toEqual([0, [1, 2]]);
  });
});
