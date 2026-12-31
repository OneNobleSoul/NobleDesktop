import { describe, expect, it } from 'vitest';
import { formatJson } from './json';

const at = (text: string) => {
  const r = formatJson(text);
  return r.ok ? 'ok' : `${r.line}:${r.column}`;
};

describe('formatJson', () => {
  it('formats and compacts', () => {
    expect(formatJson('{"b":[1,2],"a":null}')).toEqual({ ok: true, pretty: '{\n  "b": [\n    1,\n    2\n  ],\n  "a": null\n}', compact: '{"b":[1,2],"a":null}', kind: 'object', entries: 2 });
    expect(formatJson('[1, 2, 3]')).toMatchObject({ kind: 'array', entries: 3 });
    expect(formatJson(' "x" ')).toMatchObject({ kind: 'value', entries: 0 });
  });
  it('points at the first mistake', () => {
    expect(at('{"a":1,}')).toBe('1:8');
    expect(at('{\n  "a": 1\n  "b": 2\n}')).toBe('3:3');
    expect(at("{'a':1}")).toBe('1:2');
    expect(at('[1, 2')).toBe('1:6');
    expect(at('{"a" 1}')).toBe('1:6');
    expect(at('[1] x')).toBe('1:5');
    expect(at('')).toBe('1:1');
    expect(at('[01]')).toBe('1:3');
    expect(at('{"a": {"b": [tru]}}')).toBe('1:14');
  });
  it('copes with deep nesting', () => {
    expect(at('['.repeat(20_000))).toBe('1:20001');
  });
});
