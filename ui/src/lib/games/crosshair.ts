// Codes of crosshairs, as VALORANT exports them. The format is not documented, so everything unknown stays as it is.

export const MAX_CODE = 1000;
export const MAX_CROSSHAIRS = 60;

type Pair = readonly [key: string, value: string];
/** The general settings have an empty id, the others are `P` primary, `A` aim down sights and `S` sniper. */
interface CodeSection { readonly id: string; readonly pairs: readonly Pair[] }
/** The general settings always come first. */
export type Profile = readonly CodeSection[];
export type Problem = 'long' | 'characters' | 'start' | 'pairs';

export function check(code: string): Profile | Problem {
  if (code.length > MAX_CODE) return 'long';
  if (!/^[a-z0-9;.-]*$/i.test(code)) return 'characters';
  const [version, ...tokens] = code.split(';');
  if (version !== '0') return 'start';
  const sections: { id: string; pairs: Pair[] }[] = [{ id: '', pairs: [] }];
  for (let i = 0; i < tokens.length; i++) {
    const token = tokens[i]!;
    if (/^[A-Z]$/.test(token)) {
      sections.push({ id: token, pairs: [] });
      continue;
    }
    // A value can look like a key or like a section, so it is never looked at.
    const value = tokens[++i];
    if (!/^\d?[a-z]{1,3}$/i.test(token) || !value) return 'pairs';
    sections.at(-1)!.pairs.push([token, value]);
  }
  return sections;
}

export function parse(code: string): Profile | null {
  const result = check(code);
  return typeof result === 'string' ? null : result;
}

export const format = (profile: Profile): string => ['0', ...profile.flatMap(({ id, pairs }) => [...(id ? [id] : []), ...pairs.flat()])].join(';');

export const hasSection = (profile: Profile, id: string): boolean => profile.some((section) => section.id === id);

// Values of the primary crosshair --------------------------------------------------------

interface Spec { kind: 'flag' | 'share' | 'whole'; fallback: number; min: number; max: number }
const flag = (fallback: 0 | 1): Spec => ({ kind: 'flag', fallback, min: 0, max: 1 });
const share = (fallback: number): Spec => ({ kind: 'share', fallback, min: 0, max: 1 });
const whole = (fallback: number, min: number, max: number): Spec => ({ kind: 'whole', fallback, min, max });

/** Defaults and limits of the game. `0` leads the inner lines, `1` the outer ones. */
export const SPECS = {
  c: whole(0, 0, 8), b: flag(0),
  h: flag(1), t: whole(1, 1, 6), o: share(0.5),
  d: flag(0), z: whole(2, 1, 6), a: share(1),
  '0b': flag(1), '0t': whole(2, 0, 10), '0l': whole(6, 0, 20), '0v': whole(6, 0, 20), '0g': flag(0), '0o': whole(3, 0, 20), '0a': share(0.8), '0m': flag(0), '0f': flag(1),
  '1b': flag(1), '1t': whole(2, 0, 10), '1l': whole(2, 0, 10), '1v': whole(2, 0, 10), '1g': flag(0), '1o': whole(10, 0, 40), '1a': share(0.35), '1m': flag(1), '1f': flag(1),
} satisfies Record<string, Spec>;
export type Key = keyof typeof SPECS;
export type Ring = '0' | '1';

/** The order in which the game writes them. */
const ORDER = 'c u h t o b d z a f s m 0b 0t 0l 0v 0g 0o 0a 0m 0f 0s 0e 1b 1t 1l 1v 1g 1o 1a 1m 1f 1s 1e'.split(' ');

const raw = (profile: Profile, key: string): string | undefined => profile.find((s) => s.id === 'P')?.pairs.findLast(([k]) => k === key)?.[1];

const limit = ({ kind, min, max }: Spec, value: number): number => Math.min(max, Math.max(min, kind === 'share' ? value : Math.round(value)));

export function read(profile: Profile, key: Key): number {
  const value = Number(raw(profile, key) ?? NaN);
  return Number.isFinite(value) ? limit(SPECS[key], value) : SPECS[key].fallback;
}

/** Without a value the pair goes away, which means the default. */
function put(profile: Profile, key: string, value?: string): Profile {
  const primary = profile.find((s) => s.id === 'P');
  const old = primary?.pairs ?? [];
  const pairs = old.filter(([k]) => k !== key);
  if (value !== undefined) {
    const before = old.findIndex(([k]) => k === key);
    const next = pairs.findIndex(([k]) => ORDER.indexOf(k) > ORDER.indexOf(key));
    pairs.splice(before >= 0 ? before : next >= 0 ? next : pairs.length, 0, [key, value]);
  }
  const changed = { id: 'P', pairs };
  return primary ? profile.map((s) => (s === primary ? changed : s)) : [profile[0]!, changed, ...profile.slice(1)];
}

/** A new profile with this one value changed. */
export function write(profile: Profile, key: Key, value: number): Profile {
  const next = Number(limit(SPECS[key], value).toFixed(3));
  return put(profile, key, next === SPECS[key].fallback ? undefined : String(next));
}

/** What the game offers, by the number in the code. */
export const COLORS = ['#ffffff', '#00ff00', '#7fff00', '#dfff00', '#ffff00', '#00ffff', '#ff00ff', '#ff0000'] as const;
const CUSTOM = COLORS.length;

/** `index` is missing for an own colour. */
export function readColor(profile: Profile): { hex: string; index?: number } {
  const index = read(profile, 'c');
  const own = /^([0-9a-f]{6})(?:[0-9a-f]{2})?$/i.exec(raw(profile, 'u') ?? '')?.[1];
  if (own && (index === CUSTOM || read(profile, 'b'))) return { hex: `#${own.toLowerCase()}` };
  return index === CUSTOM ? { hex: COLORS[0] } : { hex: COLORS[index]!, index };
}

/** A number of `COLORS` or an own colour as `#rrggbb`. */
export function writeColor(profile: Profile, color: number | string): Profile {
  const own = typeof color === 'string';
  const next = put(put(profile, 'u', own ? `${color.slice(1).toUpperCase()}FF` : undefined), 'b', own ? '1' : undefined);
  return write(next, 'c', own ? CUSTOM : color);
}

// Picture ----------------------------------------------------------------------------------

/** A rectangle around the centre at 0, in pixels at 1080p. */
export interface Bar { x: number; y: number; w: number; h: number; opacity: number }
export interface Drawing {
  color: string;
  outline: { width: number; opacity: number };
  bars: Bar[];
  /** Distance from the centre to the farthest edge, with the outline. */
  reach: number;
}

/** With an odd thickness there is no middle, so the extra pixel lies to the right and below. */
const start = (thickness: number): number => -Math.floor(thickness / 2);

function lines(profile: Profile, ring: Ring): Bar[] {
  if (!read(profile, `${ring}b`)) return [];
  const [thick, wide, offset, opacity] = [read(profile, `${ring}t`), read(profile, `${ring}l`), read(profile, `${ring}o`), read(profile, `${ring}a`)];
  const tall = read(profile, `${ring}g`) ? read(profile, `${ring}v`) : wide;
  const side = start(thick);
  return [
    { x: offset, y: side, w: wide, h: thick, opacity }, { x: -offset - wide, y: side, w: wide, h: thick, opacity },
    { x: side, y: offset, w: thick, h: tall, opacity }, { x: side, y: -offset - tall, w: thick, h: tall, opacity },
  ].filter((bar) => bar.w > 0 && bar.h > 0);
}

/** The primary crosshair at rest. */
export function draw(profile: Profile): Drawing {
  const size = read(profile, 'z');
  const dot = read(profile, 'd') ? [{ x: start(size), y: start(size), w: size, h: size, opacity: read(profile, 'a') }] : [];
  const bars = [...lines(profile, '1'), ...lines(profile, '0'), ...dot];
  const width = read(profile, 'h') ? read(profile, 't') : 0;
  const far = Math.max(1, ...bars.flatMap(({ x, y, w, h }) => [-x, -y, x + w, y + h]));
  return { color: readColor(profile).hex, outline: { width, opacity: read(profile, 'o') }, bars, reach: far + width };
}
