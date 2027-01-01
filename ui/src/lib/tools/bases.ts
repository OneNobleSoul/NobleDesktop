// Number bases with BigInt, so 64 bit values stay exact.

export const BASES = { bin: 2, oct: 8, dec: 10, hex: 16 } as const;
export type Base = keyof typeof BASES;

const NAMES: Record<string, Base> = {
  bin: 'bin', binary: 'bin', binär: 'bin', dual: 'bin', oct: 'oct', octal: 'oct', okt: 'oct', oktal: 'oct',
  dec: 'dec', decimal: 'dec', dez: 'dec', dezimal: 'dec', hex: 'hex', hexadecimal: 'hex', hexadezimal: 'hex',
};
const PREFIX: Record<Base, string> = { bin: '0b', oct: '0o', dec: '', hex: '0x' };
const DIGITS = '0123456789abcdef';

export function parseInBase(text: string, base: Base): bigint | null {
  let digits = text.trim().toLowerCase().replace(/[_\s]/g, '');
  const negative = digits.startsWith('-');
  if (negative) digits = digits.slice(1);
  if (PREFIX[base] && digits.startsWith(PREFIX[base])) digits = digits.slice(2);
  if (!digits || digits.length > 256 || [...digits].some((d) => !DIGITS.slice(0, BASES[base]).includes(d))) return null;
  const value = BigInt(PREFIX[base] + digits);
  return negative ? -value : value;
}

export function formatInBase(value: bigint, base: Base): string {
  const digits = (value < 0n ? -value : value).toString(BASES[base]);
  const text = base === 'hex' ? digits.toUpperCase() : base === 'bin' ? digits.padStart(Math.ceil(digits.length / 4) * 4, '0').replace(/\B(?=(\d{4})+$)/g, ' ') : digits;
  return (value < 0n ? '-' : '') + text;
}

export interface BaseQuery { value: bigint; from: Base; to: Base | null }

/** Reads `0xff`, `ff hex`, `255 in hex`, `1010 bin to dec`. A plain number needs a target. */
export function parseBaseQuery(input: string): BaseQuery | null {
  const parts = /^(.+?)(?:\s+(?:in|to|nach|as|als)\s+(\S+))?$/i.exec(input.trim());
  if (!parts) return null;
  const to = parts[2] ? NAMES[parts[2].toLowerCase()] : undefined;
  if (parts[2] && !to) return null;
  let body = parts[1]!;
  let from: Base | undefined;
  const named = /^(.*\S)\s+(\S+)$/.exec(body);
  if (named && Object.hasOwn(NAMES, named[2]!.toLowerCase())) {
    from = NAMES[named[2]!.toLowerCase()];
    body = named[1]!;
  }
  from ??= (['hex', 'bin', 'oct'] as const).find((b) => body.toLowerCase().replace(/^-/, '').startsWith(PREFIX[b]));
  if (!from && !to) return null;
  from ??= 'dec';
  const value = parseInBase(body, from);
  return value === null ? null : { value, from, to: to ?? null };
}
