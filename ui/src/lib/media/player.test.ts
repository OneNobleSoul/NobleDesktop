import { describe, expect, it } from 'vitest';
import { positionAt, untilChange } from './player.svelte';

const song = { positionMs: 10_000, durationMs: 60_000, playing: true, at: 1000 };

describe('positionAt', () => {
  it('moves on while the song plays', () => {
    expect(positionAt(song, 3500)).toBe(12_500);
    expect(positionAt({ ...song, playing: false }, 3500)).toBe(10_000);
  });
  it('stops at the end', () => {
    expect(positionAt(song, 1_000_000)).toBe(60_000);
  });
  it('has no end when the length is unknown, as in a live stream', () => {
    expect(positionAt({ ...song, durationMs: 0 }, 101_000)).toBe(110_000);
  });
  it('does not go back when the clock was set back', () => {
    expect(positionAt(song, 0)).toBe(10_000);
  });
});

describe('untilChange', () => {
  it('waits for the next second', () => {
    expect(untilChange(12_300)).toBe(705);
  });
  it('wakes up earlier for the next line', () => {
    expect(untilChange(12_300, 12_500)).toBe(205);
  });
  it('never spins when a line is due right now', () => {
    expect(untilChange(12_300, 12_300)).toBe(25);
    expect(untilChange(12_999.9)).toBe(25);
  });
});
