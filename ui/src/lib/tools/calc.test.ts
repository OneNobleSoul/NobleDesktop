import { describe, expect, it } from 'vitest';
import { calculate } from './calc';

const de = (s: string) => {
  const r = calculate(s, { decimalComma: true });
  return r.ok ? r.value : r.problem;
};
const en = (s: string) => {
  const r = calculate(s, { decimalComma: false });
  return r.ok ? r.value : r.problem;
};

describe('calculate', () => {
  it.each([
    ['1+2*3', 7], ['(1+2)*3', 9], ['2^3^2', 512], ['-2^2', -4], ['2^-1', 0.5], ['10/4', 2.5], ['--3', 3], ['2**8', 256],
    ['0.1+0.2', 0.3], ['5!', 120], ['7 mod 4', 3], ['7 % 4', 3], ['1e3+1', 1001], ['2e-2', 0.02], ['8 ÷ 2 × 3', 12], ['=4+4', 8],
  ])('%s = %s', (input, value) => expect(en(input)).toBe(value));

  it('handles percentages like a pocket calculator', () => {
    expect(en('150 + 19%')).toBe(178.5);
    expect(en('200 - 10%')).toBe(180);
    expect(en('19% of 150')).toBe(28.5);
    expect(de('19 % von 150')).toBe(28.5);
    expect(en('50%')).toBe(0.5);
    expect(en('100 * 5%')).toBe(5);
    expect(en('100 + 2 * 5%')).toBe(100.1);
  });

  it('multiplies without a sign', () => {
    expect(en('2(3+4)')).toBe(14);
    expect(en('2pi')).toBeCloseTo(6.283185, 5);
    expect(en('(1+1)(2+2)')).toBe(8);
  });

  it('reads both notations', () => {
    expect(de('3,5 + 1,5')).toBe(5);
    expect(de('1.234,5 * 2')).toBe(2469);
    expect(de('1.234.567 + 1')).toBe(1234568);
    expect(de('1.5 + 1')).toBe(2.5);
    expect(en('1,234.5 * 2')).toBe(2469);
    expect(en('1,234,567 + 1')).toBe(1234568);
    expect(en('1,5 + 1')).toBe(2.5);
  });

  it('separates arguments', () => {
    expect(de('max(1,2)')).toBe(2);
    expect(de('max(1,5; 2,5)')).toBe(2.5);
    expect(en('max(1.5, 2.5, -1)')).toBe(2.5);
    expect(en('round(3.14159, 2)')).toBe(3.14);
    expect(en('avg(1, 2, 3)')).toBe(2);
    expect(de('wurzel(16)')).toBe(4);
  });

  it('knows functions, constants and other bases', () => {
    expect(en('sqrt(16) + abs(-2)')).toBe(6);
    expect(en('log(1000)')).toBe(3);
    expect(en('ln(e)')).toBe(1);
    expect(en('sin(pi/2)')).toBe(1);
    expect(en('0xff + 0b11')).toBe(258);
  });

  it('closes brackets at the end by itself', () => {
    expect(en('2*(3+4')).toBe(14);
    expect(en('sqrt(9')).toBe(3);
  });

  it('names the problem', () => {
    expect(en('1/0')).toBe('divideByZero');
    expect(en('5 mod 0')).toBe('divideByZero');
    expect(en('sqrt(-1)')).toBe('undefined');
    expect(en('(-1)!')).toBe('undefined');
    expect(en('foo(2)')).toBe('unknownName');
    expect(en('1 +')).toBe('syntax');
    expect(en('')).toBe('syntax');
    expect(en('1 $ 2')).toBe('syntax');
    expect(en('12 34')).toBe('syntax');
    expect(de('24.12.2026')).toBe('syntax');
    expect(en(')')).toBe('syntax');
  });

  it('never reaches object prototypes', () => {
    expect(en('constructor(1)')).toBe('unknownName');
    expect(en('toString')).toBe('unknownName');
  });

  it('survives deep nesting and long input', () => {
    expect(en('('.repeat(400) + '1')).toBe('syntax');
    expect(en('1+'.repeat(400) + '1')).toBe('syntax');
  });

  it('tells a lone number from a calculation', () => {
    expect(calculate('42', { decimalComma: false })).toMatchObject({ operation: false });
    expect(calculate('42+1', { decimalComma: false })).toMatchObject({ operation: true });
  });
});
