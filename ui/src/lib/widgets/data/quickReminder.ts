// Understands short sentences like "15:30 Zahnarzt", "in 20 min tea" or "every monday 9am standup".
// German and English work side by side, whatever language the app uses.
import type { Repeat } from '../../types';
import { addDays, isoDay } from './calendar';

export interface QuickReminder { text: string; at: Date; repeat: Repeat }
/** `time`: no point in time found. `text`: nothing left to remind of. */
export type QuickResult = { ok: true; value: QuickReminder } | { ok: false; missing: 'time' | 'text' };

export const localIso = (d: Date): string => `${isoDay(d)}T${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;

const DEFAULT_HOUR = 9;

const WEEKDAYS: [name: string, short: string][] = [
  ['sonntags?|sundays?', 'so|sun'], ['montags?|mondays?', 'mo|mon'], ['dienstags?|tuesdays?', 'di|tues?'], ['mittwochs?|wednesdays?', 'mi|wed'],
  ['donnerstags?|thursdays?', 'do|thu(?:rs?)?'], ['freitags?|fridays?', 'fr|fri'], ['samstags?|sonnabends?|saturdays?', 'sa|sat'],
];
const MONTHS = [
  'januar|january|jan', 'februar|february|feb', 'märz|maerz|march|mar', 'april|apr', 'mai|may', 'juni|june|jun', 'juli|july|jul',
  'august|aug', 'september|sept?', 'oktober|october|okt|oct', 'november|nov', 'dezember|december|dez|dec',
];
const NUMBERS: Record<string, number> = {
  ein: 1, eine: 1, einer: 1, einem: 1, a: 1, an: 1, one: 1, zwei: 2, two: 2, drei: 3, three: 3, vier: 4, four: 4, fünf: 5, five: 5, zehn: 10, ten: 10,
};
const DAYPARTS: [words: string, hour: number][] = [
  ['morgens|früh|in the morning|this morning', 8], ['vormittags?', 10], ['mittags?|noon', 12], ['nachmittags?|(?:in the |this )?afternoon', 15],
  ['abends?|(?:in the |this )?evening', 19], ['tonight', 20], ['mitternacht|midnight', 0],
];

/** Matches whole words only. `\b` does not know umlauts. */
const word = (pattern: string): RegExp => new RegExp(`(?<![\\p{L}\\p{N}])(?:${pattern})(?![\\p{L}\\p{N}])`, 'iu');

/** The sentence while parts of it are being understood and cut out. */
class Rest {
  constructor(public text: string) {}
  take(pattern: string): string[] | null {
    const m = word(pattern).exec(this.text);
    if (!m) return null;
    this.text = `${this.text.slice(0, m.index)} ${this.text.slice(m.index + m[0].length)}`;
    return m.map((g) => g ?? '');
  }
}

const quantity = (s: string): number => NUMBERS[s.toLowerCase()] ?? Number(s.replace(',', '.'));
const QUANTITY = `\\d+(?:[.,]\\d+)?|${Object.keys(NUMBERS).join('|')}`;

function takeDuration(rest: Rest, now: Date): Date | null {
  if (rest.take('in (?:einer halben stunde|half an hour)')) return new Date(now.getTime() + 30 * 60_000);
  if (rest.take('in (?:einer|a) viertelstunde|in a quarter of an hour')) return new Date(now.getTime() + 15 * 60_000);
  const both = rest.take('in (\\d+) ?(?:h|std|stunden?|hours?|hrs?)\\.?,? ?(?:und |and )?(\\d+) ?(?:m|min|minuten?|minutes?|mins?)\\.?');
  if (both) return new Date(now.getTime() + (+both[1]! * 60 + +both[2]!) * 60_000);
  const one = rest.take(`in (${QUANTITY}) ?(?:(m|min|minuten?|minutes?|mins?)|(?:h|std|stunden?|hours?|hrs?))\\.?`);
  if (!one) return null;
  return new Date(now.getTime() + quantity(one[1]!) * (one[2] ? 1 : 60) * 60_000);
}

function takeRepeat(rest: Rest): { repeat: Repeat; weekday: number | null } {
  if (rest.take('werktags|an werktagen|(?:every |on )?weekdays?|every working day')) return { repeat: 'weekdays', weekday: null };
  if (rest.take('jeden tag|täglich|every ?day|daily')) return { repeat: 'daily', weekday: null };
  if (rest.take('jede woche|wöchentlich|every week|weekly')) return { repeat: 'weekly', weekday: null };
  if (rest.take('jeden monat|monatlich|every month|monthly')) return { repeat: 'monthly', weekday: null };
  for (const [i, [name]] of WEEKDAYS.entries()) {
    if (rest.take(`(?:jeden|every) (?:${name})`)) return { repeat: 'weekly', weekday: i };
  }
  return { repeat: 'none', weekday: null };
}

const nextWeekday = (now: Date, weekday: number): Date => addDays(now, (weekday - now.getDay() + 7) % 7);

/** A date without a year means the next time it comes around. */
function dayOf(now: Date, day: number, month: number, year: string): Date | null {
  const make = (y: number) => {
    const d = new Date(y, month, day);
    return d.getMonth() === month && d.getDate() === day ? d : null;
  };
  if (year) return make(year.length === 2 ? 2000 + +year : +year);
  const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  for (let y = now.getFullYear(); y < now.getFullYear() + 8; y++) {
    const d = make(y);
    if (d && d >= midnight) return d;
  }
  return null;
}

interface DayHit { date: Date; /** The day itself was named, so it does not move when the time is over. */ fixed: boolean }

function takeDay(rest: Rest, now: Date): DayHit | null {
  // A date that does not exist stays invalid, so it is reported instead of being ignored.
  const fixed = (date: Date | null): DayHit => ({ date: date ?? new Date(Number.NaN), fixed: true });
  const iso = rest.take('(\\d{4})-(\\d{2})-(\\d{2})');
  if (iso) return fixed(dayOf(now, +iso[3]!, +iso[2]! - 1, iso[1]!));
  const dotted = rest.take('(?:am )?(\\d{1,2})\\.(\\d{1,2})\\.(\\d{4}|\\d{2}(?![:.\\d]| ?uhr))?');
  if (dotted) return fixed(dayOf(now, +dotted[1]!, +dotted[2]! - 1, dotted[3]!));
  for (const [i, names] of MONTHS.entries()) {
    const m = rest.take(`(?:am |on )?(?:the )?(\\d{1,2})(?:\\.|st|nd|rd|th)? (?:of )?(?:${names})\\.?(?: (\\d{4}))?`);
    if (m) return fixed(dayOf(now, +m[1]!, i, m[2]!));
    const us = rest.take(`(?:on )?(?:${names})\\.? (\\d{1,2})(?:st|nd|rd|th)?(?![:.\\d])(?:,? (\\d{4}))?`);
    if (us) return fixed(dayOf(now, +us[1]!, i, us[2]!));
  }
  const span = rest.take(`in (${QUANTITY}) (?:(tag(?:en)?|days?)|(?:wochen?|weeks?))`);
  if (span) return fixed(addDays(now, Math.round(quantity(span[1]!)) * (span[2] ? 1 : 7)));
  if (rest.take('übermorgen|(?:the )?day after tomorrow')) return fixed(addDays(now, 2));
  for (const [i, [name, short]] of WEEKDAYS.entries()) {
    const next = rest.take(`(?:(?:nächsten|kommenden|next) )(?:${name})`);
    if (next) return fixed(addDays(now, (i - now.getDay() + 7) % 7 || 7));
    // Short names are also ordinary words ("do", "so", "sun"), so a time has to follow.
    if (rest.take(`(?:(?:am|on|diesen|this) )?(?:${name})`) ?? rest.take(`(?:(?:am|on) )?(?:${short})\\.?,?(?= (?:um |at |halb )?\\d)`)) {
      if (rest.take('morgen')) rest.text += ' morgens';
      return { date: nextWeekday(now, i), fixed: false };
    }
  }
  if (rest.take('morgen|tomorrow|tmrw')) return fixed(addDays(now, 1));
  return rest.take('heute|today') ? fixed(now) : null;
}

interface Clock { minutes: number; /** Said without am, pm or minutes, so it could also be twelve hours later. */ vague: boolean }

function takeClock(rest: Rest): Clock | null {
  const valid = (h: number, m: number, vague = false): Clock | null => (h < 24 && m < 60 ? { minutes: h * 60 + m, vague } : null);
  const ampm = rest.take('(?:at |um )?(\\d{1,2})(?:[:.](\\d{2}))? ?([ap])\\.?m\\.?');
  if (ampm && +ampm[1]! >= 1 && +ampm[1]! <= 12) return valid((+ampm[1]! % 12) + (ampm[3]!.toLowerCase() === 'p' ? 12 : 0), +ampm[2]! || 0);
  const exact = rest.take('(?:um |at |ab )?(\\d{1,2}):(\\d{2})(?: ?uhr)?') ?? rest.take('(?:um |ab )?(\\d{1,2})\\.(\\d{2}) ?uhr') ?? rest.take('(?:um |ab )?(\\d{1,2}) uhr(?: (\\d{2}))?');
  if (exact) return valid(+exact[1]!, +exact[2]! || 0);
  const half = rest.take('(?:um )?halb (\\d{1,2})');
  if (half && +half[1]! >= 1 && +half[1]! <= 12) return valid((+half[1]! + 11) % 12, 30, true);
  const bare = rest.take('(?:um|at) (\\d{1,2})(?! ?[%€$])');
  if (bare) return valid(+bare[1]!, 0, +bare[1]! >= 1 && +bare[1]! <= 12);
  for (const [words, hour] of DAYPARTS) if (rest.take(`(?:am |zum |um |at )?(?:${words})`)) return valid(hour, 0);
  return null;
}

/** Moves a vague time into the usual day: "at 3" means the afternoon unless the morning is next. */
function settle(clock: Clock, today: boolean, now: Date): number {
  if (!clock.vague) return clock.minutes;
  const am = clock.minutes % 720;
  if (!today) return am < 7 * 60 ? am + 720 : am;
  const current = now.getHours() * 60 + now.getMinutes();
  return am > current ? am : am + 720;
}

const tidy = (text: string): string =>
  text.replace(/\s+/g, ' ').replace(/^[\s,;:.-]+|[\s,;:-]+$/g, '').replace(/^(?:um|am|an|at|on|to|dass?|erinnere mich(?: an)?|remind me(?: to)?)(?: |$)/i, '').trim();

export function parseQuickReminder(input: string, now: Date): QuickResult {
  const rest = new Rest(input.slice(0, 500));
  const { repeat, weekday } = takeRepeat(rest);
  let at = takeDuration(rest, now);
  if (at) {
    // Reminders are precise to the minute.
    at = new Date(Math.round(at.getTime() / 60_000) * 60_000);
  } else {
    const day = weekday === null ? takeDay(rest, now) : { date: nextWeekday(now, weekday), fixed: false };
    const clock = takeClock(rest);
    if (!clock && (!day || (day.fixed && isoDay(day.date) === isoDay(now)))) return { ok: false, missing: 'time' };
    const date = day?.date ?? now;
    const minutes = clock ? settle(clock, isoDay(date) === isoDay(now), now) : DEFAULT_HOUR * 60;
    at = new Date(date.getFullYear(), date.getMonth(), date.getDate(), Math.floor(minutes / 60), minutes % 60);
    if (at <= now && !day?.fixed) at = addDays(at, day ? 7 : 1);
    if (repeat === 'weekdays') while (at.getDay() % 6 === 0) at = addDays(at, 1);
  }
  if (Number.isNaN(at.getTime()) || at <= now) return { ok: false, missing: 'time' };
  const text = tidy(rest.text);
  return text ? { ok: true, value: { text, at, repeat } } : { ok: false, missing: 'text' };
}
