import { describe, expect, it } from 'vitest';
import { formatResult } from './format';
import { instantAnswer } from './instant';
import { parsePrefix, toolbox, type ToolContext } from './toolbox';

const de: ToolContext = { now: Date.UTC(2026, 0, 1), locale: 'de' };
const en: ToolContext = { ...de, locale: 'en' };
const values = async (query: string, context = de) => (await instantAnswer(query, context))?.rows.map((r) => r.value) ?? null;

describe('formatResult', () => {
  it('follows the language', () => {
    expect(formatResult(1234567.891, 'de')).toBe('1.234.567,891');
    expect(formatResult(1234567.891, 'en')).toBe('1,234,567.891');
    expect(formatResult(1234.5, 'de', false)).toBe('1234,5');
    expect(formatResult(2 ** 64, 'de')).toBe('1,84467440737e19');
    expect(formatResult(0, 'en')).toBe('0');
    expect(formatResult(1e-9, 'en')).toBe('1e-9');
  });
});

describe('instantAnswer', () => {
  it('says so when a calculation has no result', async () => {
    expect(await instantAnswer('12 / 0', de)).toMatchObject({ rows: [], error: { de: 'Durch null lässt sich nicht teilen.' } });
    expect((await instantAnswer('sqrt(-1)', en))?.error).toBeDefined();
    expect(await instantAnswer('12 /', de)).toBeNull();
  });
  it('calculates and converts', async () => {
    expect(await values('2,5 * 4')).toEqual(['10']);
    expect(await values('1500 * 2')).toEqual(['3.000']);
    expect(await values('5 km in mi', en)).toEqual(['3.10685596119 mi']);
    expect(await values('2*3 m in cm')).toEqual(['600 cm']);
    expect(await values('255 in hex')).toEqual(['FF']);
    expect(await values('0b1010')).toEqual(['10', 'A', '12']);
  });
  it('copies numbers without grouping', async () => {
    expect((await instantAnswer('1500 * 2', de))?.rows[0]?.copy).toBe('3000');
    expect((await instantAnswer('255 in bin', de))?.rows[0]?.copy).toBe('11111111');
  });
  it('recognises colours, dates, networks, tokens and JSON', async () => {
    expect((await instantAnswer('#6ee7c7', de))?.rows).toHaveLength(4);
    expect(await values('1700000000')).toContain('2023-11-14T22:13:20.000Z');
    expect((await values('10.0.0.5/24'))?.[0]).toBe('10.0.0.0/24');
    expect((await values('fe80::1/64'))?.[0]).toBe('fe80::/64');
    expect(await values('{"a":1}')).toEqual(['{\n  "a": 1\n}', '{"a":1}']);
    expect((await instantAnswer('{"a" 1}', de))?.error).toBeTruthy();
  });
  it('runs tools by prefix', async () => {
    expect(await values('md5 abc')).toEqual(['900150983cd24fb0d6963f7d28e17f72']);
    expect(await values('base64 aGFsbG8=')).toEqual(['YUdGc2JHOD0=', 'hallo']);
    expect((await values('pw 12'))?.[0]).toHaveLength(12);
    expect(await values('uuid')).toHaveLength(2);
  });
  it('stays quiet for ordinary searches', async () => {
    for (const query of ['', 'chrome', '42', 'base64', 'e', 'pi', 'visual studio', 'sha256 ', '#', 'time', 'a/b', '10/']) expect(await values(query)).toBeNull();
  });
});

describe('toolbox', () => {
  it('has unique ids and prefixes', () => {
    const prefixes = toolbox.flatMap((t) => t.prefixes);
    expect(new Set(prefixes).size).toBe(prefixes.length);
    expect(new Set(toolbox.map((t) => t.id)).size).toBe(toolbox.length);
  });
  it('never throws, whatever the input', async () => {
    for (const tool of toolbox) for (const input of ['', ' ', 'ä', '\ud800', '{"a":', '1e999', '/'.repeat(300)]) {
      const result = await tool.run(input, en);
      expect(Array.isArray(result.rows)).toBe(true);
    }
  });
  it('reads multi line input after a prefix', () => {
    expect(parsePrefix('lines b\na')).toMatchObject({ input: 'b\na', tool: { id: 'lines' } });
    expect(parsePrefix('unknown text')).toBeNull();
  });
});
