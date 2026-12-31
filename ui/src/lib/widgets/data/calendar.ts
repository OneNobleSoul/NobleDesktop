// Dates without time. Days are local `YYYY-MM-DD` strings, as in the collections.

export const isoDay = (d: Date): string => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;

/** Local midnight of `YYYY-MM-DD`, or null when it is no real date. */
export function parseDay(value: string): Date | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(value);
  if (!m) return null;
  const d = new Date(+m[1]!, +m[2]! - 1, +m[3]!);
  return d.getMonth() === +m[2]! - 1 && d.getDate() === +m[3]! ? d : null;
}

export const addDays = (d: Date, days: number): Date => new Date(d.getFullYear(), d.getMonth(), d.getDate() + days, d.getHours(), d.getMinutes());

/** Whole calendar days from `a` to `b`. Counts dates, so daylight saving time does not matter. */
export const daysBetween = (a: Date, b: Date): number =>
  Math.round((Date.UTC(b.getFullYear(), b.getMonth(), b.getDate()) - Date.UTC(a.getFullYear(), a.getMonth(), a.getDate())) / 864e5);

/** ISO 8601 week: the week with the year's first Thursday is number one. */
export function isoWeek(d: Date): number {
  const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()));
  t.setUTCDate(t.getUTCDate() + 4 - (t.getUTCDay() || 7));
  return Math.ceil(((t.getTime() - Date.UTC(t.getUTCFullYear(), 0, 1)) / 864e5 + 1) / 7);
}

export interface MonthDay { date: Date; iso: string; day: number; inMonth: boolean; weekend: boolean }
export interface MonthWeek { number: number; days: MonthDay[] }

/** Only as many weeks as the month needs. `month` may be out of 0..11. */
export function monthWeeks(year: number, month: number, sundayFirst: boolean): MonthWeek[] {
  const first = new Date(year, month, 1);
  const lead = (first.getDay() + (sundayFirst ? 0 : 6)) % 7;
  const count = new Date(first.getFullYear(), first.getMonth() + 1, 0).getDate();
  const weeks: MonthWeek[] = [];
  for (let start = 1 - lead; start <= count; start += 7) {
    const days = Array.from({ length: 7 }, (_, i): MonthDay => {
      const date = new Date(first.getFullYear(), first.getMonth(), start + i);
      return { date, iso: isoDay(date), day: date.getDate(), inMonth: date.getMonth() === first.getMonth(), weekend: date.getDay() % 6 === 0 };
    });
    // The Thursday decides about the number, whichever day the week starts with.
    weeks.push({ number: isoWeek(days[sundayFirst ? 4 : 3]!.date), days });
  }
  return weeks;
}

export interface TimeLeft { past: boolean; days: number; hours: number; minutes: number }

/** Time until local midnight of `target`, or since then. */
export function timeLeft(target: Date, now: Date): TimeLeft {
  const past = now >= target;
  const from = past ? target : now;
  const to = past ? now : target;
  let days = daysBetween(from, to);
  let rest = to.getHours() * 60 + to.getMinutes() - from.getHours() * 60 - from.getMinutes();
  if (rest < 0) {
    days--;
    rest += 1440;
  }
  return { past, days, hours: Math.floor(rest / 60), minutes: rest % 60 };
}

/** `heute`, `morgen`, `Fr`, `12. Jan.`: short name of a day seen from today. */
export function dayName(day: Date, today: Date, languageTag: string): string {
  const distance = daysBetween(today, day);
  if (Math.abs(distance) <= 1) return new Intl.RelativeTimeFormat(languageTag, { numeric: 'auto' }).format(distance, 'day');
  if (distance > 1 && distance < 7) return new Intl.DateTimeFormat(languageTag, { weekday: 'long' }).format(day);
  return new Intl.DateTimeFormat(languageTag, { day: 'numeric', month: 'short', ...(day.getFullYear() === today.getFullYear() || distance < 180 && distance > 0 ? {} : { year: 'numeric' }) }).format(day);
}

/** `in 20 Minuten`, `vor 3 Stunden`: rounded to the largest useful unit. */
export function relativeTime(ms: number, languageTag: string): string {
  const format = new Intl.RelativeTimeFormat(languageTag, { numeric: 'auto', style: 'short' });
  const min = Math.round(ms / 60_000);
  if (Math.abs(min) < 60) return format.format(min, 'minute');
  const h = Math.round(min / 60);
  return Math.abs(h) < 24 ? format.format(h, 'hour') : format.format(Math.round(h / 24), 'day');
}
