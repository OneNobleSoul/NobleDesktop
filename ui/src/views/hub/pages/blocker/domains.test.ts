import { describe, expect, it } from 'vitest';
import { hasPreset, parseDomain, presets, sameDomains, togglePreset } from './domains';

describe('parseDomain', () => {
  it('takes the domain out of an address', () => {
    expect(parseDomain(' https://www.YouTube.com/watch?v=1 ')).toBe('youtube.com');
    expect(parseDomain('news.example.org/a')).toBe('news.example.org');
    expect(parseDomain('münchen.de')).toBe('xn--mnchen-3ya.de');
    expect(parseDomain('www.www.example.org.')).toBe('example.org');
    expect(parseDomain('www.de')).toBe('www.de');
  });
  it('refuses everything else', () => {
    for (const bad of ['', 'localhost', 'router.local', 'nas.lan', '127.0.0.1', '0x7f.1', 'ab--c.de', 'a b.de', '-x.de', 'foo..de', 'evil.de\n0.0.0.0 bank.de', 'https://', 'x'.repeat(260) + '.de']) expect(parseDomain(bad)).toBeNull();
  });
  it('accepts all presets', () => {
    for (const domain of Object.values(presets).flat()) expect(parseDomain(domain)).toBe(domain);
  });
});

describe('presets', () => {
  it('adds and removes without touching other entries', () => {
    const on = togglePreset(['example.org', 'youtube.com'], 'video');
    expect(hasPreset(on, 'video')).toBe(true);
    expect(new Set(on).size).toBe(on.length);
    expect(togglePreset(on, 'video')).toEqual(['example.org']);
  });
  it('compares lists regardless of order', () => {
    expect(sameDomains(['a', 'b'], ['b', 'a'])).toBe(true);
    expect(sameDomains(['a'], ['a', 'b'])).toBe(false);
  });
});
