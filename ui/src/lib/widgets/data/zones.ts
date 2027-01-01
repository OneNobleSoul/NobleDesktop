// World clock. Everything comes from the time zone data of the webview.

export interface ZoneTime {
  hours: number;
  minutes: number;
  /** Difference to the local time in minutes. */
  offset: number;
  /** -1 yesterday, 0 today, 1 tomorrow, seen from here. */
  dayShift: number;
}

const formats = new Map<string, Intl.DateTimeFormat | null>();

function format(zone: string): Intl.DateTimeFormat | null {
  let f = formats.get(zone);
  if (f === undefined) {
    try {
      f = new Intl.DateTimeFormat('en-GB', { timeZone: zone, hourCycle: 'h23', year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric' });
    } catch {
      f = null;
    }
    formats.set(zone, f);
  }
  return f;
}

export const isZone = (zone: string): boolean => zone !== '' && format(zone) !== null;

/** Null when the zone is unknown. */
export function zoneTime(zone: string, now: Date): ZoneTime | null {
  const f = zone ? format(zone) : null;
  if (!f) return null;
  const part: Record<string, number> = {};
  for (const p of f.formatToParts(now)) part[p.type] = Number(p.value);
  const there = Date.UTC(part.year!, part.month! - 1, part.day!, part.hour!, part.minute!);
  const here = Date.UTC(now.getFullYear(), now.getMonth(), now.getDate(), now.getHours(), now.getMinutes());
  const startOfDay = (ms: number) => Math.floor(ms / 864e5);
  return { hours: part.hour!, minutes: part.minute!, offset: Math.round((there - here) / 60_000), dayShift: startOfDay(there) - startOfDay(here) };
}

/** `America/Argentina/Buenos_Aires` becomes `Buenos Aires`. */
export const zoneCity = (zone: string): string => (zone.split('/').pop() ?? zone).replaceAll('_', ' ');

/** `+5`, `−3:30`, `` for no difference. */
export function offsetText(minutes: number): string {
  if (!minutes) return '';
  const abs = Math.abs(minutes);
  const rest = abs % 60;
  return `${minutes > 0 ? '+' : '−'}${Math.floor(abs / 60)}${rest ? `:${String(rest).padStart(2, '0')}` : ''}`;
}

export const allZones = (): string[] => Intl.supportedValuesOf('timeZone');

/** Finds a zone for what somebody typed: an id, a city, or the beginning of a city. */
export function matchZone(input: string, zones: string[] = allZones()): string | null {
  const wanted = input.trim().toLowerCase().replaceAll('_', ' ');
  if (!wanted) return null;
  const plain = (zone: string) => zone.toLowerCase().replaceAll('_', ' ');
  const city = (zone: string) => zoneCity(zone).toLowerCase();
  return zones.find((z) => plain(z) === wanted) ?? zones.find((z) => city(z) === wanted) ?? zones.find((z) => city(z).startsWith(wanted)) ?? (isZone(input.trim()) ? input.trim() : null);
}
