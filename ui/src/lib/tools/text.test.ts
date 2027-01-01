import { describe, expect, it } from 'vitest';
import * as t from './text';

describe('text helpers', () => {
  it('changes the notation', () => {
    expect(t.camelCase('Dock größe ändern')).toBe('dockGrößeÄndern');
    expect(t.pascalCase('my-file_name')).toBe('MyFileName');
    expect(t.snakeCase('parseHTTPResponse2')).toBe('parse_http_response2');
    expect(t.kebabCase('  Hello, World  ')).toBe('hello-world');
    expect(t.titleCase('NobleDesktop öffnen, LOUD')).toBe('NobleDesktop Öffnen, Loud');
    expect(t.titleCase("the cat's cradle")).toBe("The Cat's Cradle");
  });
  it('makes slugs', () => {
    expect(t.slug('Über Größe & Maß')).toBe('ueber-groesse-mass');
    expect(t.slug('Crème brûlée!')).toBe('creme-brulee');
    expect(t.slug('Über')).toBe('ueber');
  });
  it('works on lines', () => {
    expect(t.sortLines('b10\nb2\nä\na', 'de')).toBe('a\nä\nb2\nb10');
    expect(t.uniqueLines('a\r\nb\na')).toBe('a\nb');
    expect(t.trimLines(' a \n\n b')).toBe('a\nb');
    expect(t.joinLines('a \n\n b')).toBe('a b');
    expect(t.numberLines('a\nb')).toBe('1. a\n2. b');
  });
  it('counts what people see', () => {
    expect(t.count('Hallo 👨‍👩‍👧\nWelt')).toEqual({ characters: 12, withoutSpaces: 10, words: 3, lines: 2, bytes: 29 });
    expect(t.count('')).toEqual({ characters: 0, withoutSpaces: 0, words: 0, lines: 0, bytes: 0 });
  });
  it('reverses without breaking emoji', () => {
    expect(t.reverse('ab👍🏽')).toBe('👍🏽ba');
  });
});
