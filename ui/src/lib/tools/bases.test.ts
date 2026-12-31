import { describe, expect, it } from 'vitest';
import { formatInBase, parseBaseQuery, parseInBase } from './bases';

describe('bases', () => {
  it('reads prefixes, names and targets', () => {
    expect(parseBaseQuery('0xff')).toEqual({ value: 255n, from: 'hex', to: null });
    expect(parseBaseQuery('ff hex to bin')).toEqual({ value: 255n, from: 'hex', to: 'bin' });
    expect(parseBaseQuery('255 in hex')).toEqual({ value: 255n, from: 'dec', to: 'hex' });
    expect(parseBaseQuery('1010 bin')).toEqual({ value: 10n, from: 'bin', to: null });
    expect(parseBaseQuery('0b1111 0000')).toEqual({ value: 240n, from: 'bin', to: null });
    expect(parseBaseQuery('-0x10')).toEqual({ value: -16n, from: 'hex', to: null });
  });
  it('leaves other input alone', () => {
    for (const text of ['255', 'hello', '12 bin', 'ff', '5 in cm', 'constructor toString', '']) expect(parseBaseQuery(text)).toBeNull();
  });
  it('stays exact beyond 53 bits', () => {
    expect(formatInBase(parseInBase('ffffffffffffffff', 'hex')!, 'dec')).toBe('18446744073709551615');
  });
  it('groups binary digits', () => {
    expect(formatInBase(255n, 'bin')).toBe('1111 1111');
    expect(formatInBase(5n, 'bin')).toBe('0101');
    expect(formatInBase(-255n, 'hex')).toBe('-FF');
    expect(formatInBase(0n, 'bin')).toBe('0000');
  });
});
