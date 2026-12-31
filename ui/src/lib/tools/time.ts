// Unix timestamps and dates.

const MAX_MS = 8.64e15;

/** Reads seconds, milliseconds, microseconds, ISO 8601, `24.12.2026 18:00`, `now` and `jetzt`. */
export function parseTime(input: string, now: number): Date | null {
  const text = input.trim().toLowerCase();
  if (text === 'now' || text === 'jetzt') return new Date(now);
  if (/^-?\d{9,17}$/.test(text)) {
    const digits = text.replace('-', '').length;
    const ms = digits <= 10 ? Number(text) * 1000 : digits <= 13 ? Number(text) : Number(text) / 1000;
    return Math.abs(ms) <= MAX_MS ? new Date(ms) : null;
  }
  const german = /^(\d{1,2})\.(\d{1,2})\.(\d{4})(?:[\s,]+(\d{1,2}):(\d{2})(?::(\d{2}))?)?$/.exec(text);
  if (german) {
    const [, d, m, y, h = '0', min = '0', s = '0'] = german;
    return exact(Number(y), Number(m), Number(d), Number(h), Number(min), Number(s));
  }
  const iso = /^(\d{4})-(\d{2})-(\d{2})(?:[t ](\d{2}):(\d{2})(?::(\d{2})(?:\.\d+)?)?\s*(z|[+-]\d{2}:?\d{2})?)?$/.exec(text);
  if (!iso) return null;
  const [, y, m, d, h = '0', min = '0', s = '0', zone] = iso;
  if (!zone) return exact(Number(y), Number(m), Number(d), Number(h), Number(min), Number(s));
  const offset = zone === 'z' ? 0 : (zone.startsWith('-') ? -1 : 1) * (Number(zone.slice(1, 3)) * 60 + Number(zone.slice(-2)));
  const utc = new Date(Date.UTC(Number(y), Number(m) - 1, Number(d), Number(h), Number(min), Number(s)));
  return utc.getUTCDate() === Number(d) ? new Date(utc.getTime() - offset * 60_000) : null;
}

/** Local time. Null for days that do not exist, like 31.02. */
function exact(y: number, m: number, d: number, h: number, min: number, s: number): Date | null {
  const date = new Date(y, m - 1, d, h, min, s);
  return date.getMonth() === m - 1 && date.getDate() === d && h < 24 && min < 60 && s < 60 ? date : null;
}

const STEPS: [Intl.RelativeTimeFormatUnit, number][] = [
  ['year', 31_557_600], ['month', 2_629_800], ['week', 604_800], ['day', 86_400], ['hour', 3600], ['minute', 60], ['second', 1],
];

export function relativeTime(date: number, now: number, language: string): string {
  const seconds = (date - now) / 1000;
  const [unit, size] = STEPS.find(([, s]) => Math.abs(seconds) >= s) ?? STEPS.at(-1)!;
  return new Intl.RelativeTimeFormat(language, { numeric: 'auto' }).format(Math.trunc(seconds / size), unit);
}
