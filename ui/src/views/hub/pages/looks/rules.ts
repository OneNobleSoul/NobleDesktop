import type { AutoLookRule, Look } from '$lib/types';

const DAY = 24 * 60;

export function minutes(time: string): number {
  const m = /^(\d{1,2}):(\d{2})$/.exec(time);
  return m ? (Number(m[1]) * 60 + Number(m[2])) % DAY : 0;
}

/** Parts of the day a rule covers, as fractions 0..1. A rule over midnight has two. */
export function daySpans(rule: Pick<AutoLookRule, 'from' | 'to'>): { start: number; end: number }[] {
  const [from, to] = [minutes(rule.from) / DAY, minutes(rule.to) / DAY];
  if (from === to) return [{ start: 0, end: 1 }];
  if (from < to) return [{ start: from, end: to }];
  return [{ start: from, end: 1 }, { start: 0, end: to }].filter((s) => s.end > s.start);
}

/** Weekday in the numbering of the rules: 1 is Monday, 7 is Sunday. */
export const weekday = (date: Date): number => ((date.getDay() + 6) % 7) + 1;

const runsOn = (rule: AutoLookRule, day: number): boolean => rule.days.length === 0 || rule.days.includes(day);

/** Rule in charge right now, the same way noble-core decides. The upper one wins. A night belongs to the day it begins on. */
export function ruleAt(rules: readonly AutoLookRule[], now: Date): AutoLookRule | undefined {
  const at = now.getHours() * 60 + now.getMinutes();
  const today = weekday(now);
  const yesterday = today === 1 ? 7 : today - 1;
  return rules.find((rule) => {
    const [from, to] = [minutes(rule.from), minutes(rule.to)];
    if (!rule.lookId) return false;
    if (from < to) return runsOn(rule, today) && at >= from && at < to;
    return (at >= from && runsOn(rule, today)) || (at < to && runsOn(rule, yesterday));
  });
}

/** Start and end for the next rule, following the last one. */
export function nextTimes(rules: readonly AutoLookRule[]): { from: string; to: string } {
  const last = rules.at(-1);
  if (!last) return { from: '07:00', to: '19:00' };
  return { from: last.to, to: rules[0]!.from === last.to ? '23:00' : rules[0]!.from };
}

/** Look for the next rule. After a light one a dark one is most likely wanted, and the other way round. */
export function nextLook(rules: readonly AutoLookRule[], looks: readonly Look[], selected: string): string {
  const last = looks.find((l) => l.id === rules.at(-1)?.lookId);
  if (selected && selected !== last?.id) return selected;
  const other = last && looks.find((l) => l.appearance.palette.scheme !== last.appearance.palette.scheme);
  return (other ?? looks[0])?.id ?? '';
}
