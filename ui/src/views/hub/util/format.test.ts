import { beforeEach, describe, expect, it } from 'vitest';
import { setLanguage } from '$lib/state/i18n.svelte';
import { percent, pixels, times } from './format';

describe('format', () => {
  beforeEach(() => setLanguage('en'));
  it('formats settings', () => {
    expect(percent(0.456)).toBe('46%');
    expect(times(1)).toBe('1.0×');
    expect(pixels(12.4)).toBe('12 px');
    setLanguage('de');
    expect(percent(0.5)).toBe('50\u00a0%');
    expect(times(0.75)).toBe('0,75×');
  });
});
