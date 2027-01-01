import { describe, expect, it } from 'vitest';
import { blink, envelope, gust, particleCount, smoothstep } from './math';
import { noise } from './noise';
import { Pool } from './pool';
import { lightAt } from './systems/dust';

describe('particleCount', () => {
  it('is zero without intensity or area', () => {
    expect(particleCount(100, 0, 1920, 1080, 500)).toBe(0);
    expect(particleCount(100, 1, 0, 1080, 500)).toBe(0);
  });
  it('grows with intensity and area and respects the limit', () => {
    const half = particleCount(100, 0.5, 1920, 1080, 500);
    expect(half).toBeLessThan(particleCount(100, 1, 1920, 1080, 500) / 2);
    expect(particleCount(100, 0.5, 3840, 2160, 5000)).toBeGreaterThan(half * 3.9);
    expect(particleCount(100, 1, 3840, 2160, 300)).toBe(300);
  });
  it('shows at least one particle at the lowest setting', () => {
    expect(particleCount(10, 0.01, 800, 600, 500)).toBe(1);
  });
});

describe('curves', () => {
  it('blinks up fast, fades and stays dark at the end', () => {
    expect(blink(0)).toBe(0);
    expect(blink(0.14)).toBe(1);
    expect(blink(0.4)).toBeGreaterThan(0.2);
    expect(blink(0.7)).toBe(0);
  });
  it('envelope is 0 at both ends', () => {
    expect(envelope(0, 0.2, 0.3)).toBe(0);
    expect(envelope(0.5, 0.2, 0.3)).toBe(1);
    expect(envelope(1, 0.2, 0.3)).toBe(0);
  });
  it('smoothstep clamps', () => {
    expect(smoothstep(2, 4, 1)).toBe(0);
    expect(smoothstep(2, 4, 3)).toBe(0.5);
    expect(smoothstep(2, 4, 9)).toBe(1);
  });
  it('gusts keep the direction and never appear without wind', () => {
    for (let t = 0; t < 60; t += 0.5) {
      expect(gust(0, t)).toBe(0);
      expect(gust(-0.5, t)).toBeLessThan(0);
    }
  });
  it('dust is lit inside a shaft only', () => {
    expect(lightAt(0.685 * 1000, 0, 1000)).toBeCloseTo(1);
    expect(lightAt(0, 0, 1000)).toBe(0);
  });
  it('noise repeats after its period', () => {
    for (let x = 0; x < 4; x += 0.37) expect(noise(x + 4, 1.3, 4, 7)).toBeCloseTo(noise(x, 1.3, 4, 7), 10);
  });
});

describe('Pool', () => {
  it('stops at its capacity', () => {
    const pool = new Pool(2);
    expect([pool.add(), pool.add(), pool.add()]).toEqual([0, 1, -1]);
  });
  it('fills a gap with the last particle', () => {
    const pool = new Pool(4);
    for (let i = 0; i < 3; i++) {
      pool.x[pool.add()] = i;
      pool.look[i] = i;
    }
    pool.remove(0);
    expect(pool.count).toBe(2);
    expect([pool.x[0], pool.x[1], pool.look[0]]).toEqual([2, 1, 2]);
    pool.remove(1);
    pool.remove(0);
    expect(pool.count).toBe(0);
  });
});
