// Random values, always from the system generator.

/** Whole number in 0..max-1 without the bias of a plain modulo. */
export function randomBelow(max: number): number {
  const limit = Math.floor(2 ** 32 / max) * max;
  const buffer = new Uint32Array(1);
  do crypto.getRandomValues(buffer);
  while (buffer[0]! >= limit);
  return buffer[0]! % max;
}

export interface PasswordOptions {
  length: number;
  lower: boolean;
  upper: boolean;
  digits: boolean;
  symbols: boolean;
  /** Leaves out characters that look alike: l, I, 1, O, 0. */
  readable: boolean;
}

export const passwordDefaults: PasswordOptions = { length: 20, lower: true, upper: true, digits: true, symbols: true, readable: true };

const SETS = { lower: 'abcdefghijklmnopqrstuvwxyz', upper: 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', digits: '0123456789', symbols: '!#$%&*+-=?@_.:;/' };

function pools(o: PasswordOptions): string[] {
  const chosen = (Object.keys(SETS) as (keyof typeof SETS)[]).filter((k) => o[k]).map((k) => SETS[k]);
  const sets = chosen.length ? chosen : [SETS.lower];
  return o.readable ? sets.map((s) => s.replace(/[lI1O0]/g, '')) : sets;
}

/** Contains at least one character of every chosen kind. */
export function password(options: Partial<PasswordOptions> = {}): string {
  const o = { ...passwordDefaults, ...options };
  const sets = pools(o);
  const length = Math.min(256, Math.max(sets.length, Math.round(o.length) || passwordDefaults.length));
  const all = sets.join('');
  const chars = sets.map((s) => s[randomBelow(s.length)]!);
  while (chars.length < length) chars.push(all[randomBelow(all.length)]!);
  for (let i = chars.length - 1; i > 0; i--) {
    const j = randomBelow(i + 1);
    [chars[i], chars[j]] = [chars[j]!, chars[i]!];
  }
  return chars.join('');
}

export const passwordBits = (options: Partial<PasswordOptions> = {}): number => {
  const o = { ...passwordDefaults, ...options };
  return Math.floor(o.length * Math.log2(pools(o).join('').length));
};

/** Version 7 of RFC 9562: sortable by time. */
export function uuid7(now: number): string {
  const bytes = crypto.getRandomValues(new Uint8Array(16));
  for (let i = 0; i < 6; i++) bytes[i] = Math.floor(now / 2 ** (8 * (5 - i))) % 256;
  bytes[6] = 0x70 | (bytes[6]! & 0x0f);
  bytes[8] = 0x80 | (bytes[8]! & 0x3f);
  const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
  return [hex.slice(0, 8), hex.slice(8, 12), hex.slice(12, 16), hex.slice(16, 20), hex.slice(20)].join('-');
}
