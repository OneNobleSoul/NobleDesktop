import { expect, it } from 'vitest';
import { hostOf, parseLink } from './links';

it.each([
  ['https://svelte.dev/docs/svelte/what-are-runes', 'https://svelte.dev/docs/svelte/what-are-runes', 'What are runes'],
  ['example.org', 'https://example.org/', 'example.org'],
  ['Guter Text https://www.example.org/a.html', 'https://www.example.org/a.html', 'Guter Text'],
  ['https://example.org/p/8f3a9c2b1d', 'https://example.org/p/8f3a9c2b1d', 'example.org'],
  ['https://de.wikipedia.org/wiki/Stra%C3%9Fe', 'https://de.wikipedia.org/wiki/Stra%C3%9Fe', 'Straße'],
])('%s', (input, url, title) => expect(parseLink(input)).toEqual({ url, title }));

it('rejects what is no web address', () => {
  for (const bad of ['', 'nur Text', 'javascript:alert(1)', 'file:///c:/x', 'http://localhost', '3.5']) expect(parseLink(bad), bad).toBeNull();
});

it('shows hosts without www', () => {
  expect(hostOf('https://www.example.org/x')).toBe('example.org');
  expect(hostOf('nonsense')).toBe('nonsense');
});
