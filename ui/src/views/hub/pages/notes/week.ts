// Weeks of local calendar days. A week starts on Monday and is named by that day.
import { addDays, isoDay, parseDay } from '$lib/widgets/data/calendar';

export function moveDay(day: string, by: number): string {
  const date = parseDay(day);
  return date ? isoDay(addDays(date, by)) : day;
}

export function mondayOf(day: string): string {
  const date = parseDay(day);
  return date ? moveDay(day, -((date.getDay() + 6) % 7)) : day;
}

export const weekDays = (monday: string): string[] => Array.from({ length: 7 }, (_, i) => moveDay(monday, i));
