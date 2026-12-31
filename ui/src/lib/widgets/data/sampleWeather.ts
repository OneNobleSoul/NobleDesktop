import type { Weather } from '../weather';

const HOUR = 3600_000;
const DAY = 24 * HOUR;

/** A mild spring day for previews. */
export function sampleWeather(now: number): Weather {
  const hour = Math.floor(now / HOUR) * HOUR;
  const midnight = new Date(now).setHours(0, 0, 0, 0);
  const temps = [17, 18, 19, 19, 18, 16, 14, 13, 12, 11, 11, 10];
  const codes = [2, 2, 1, 1, 3, 61, 61, 3, 2, 1, 1, 1];
  return {
    fetchedAt: now, utcOffsetMs: 0,
    now: { temp: 17, feels: 16, humidity: 58, wind: 12, code: 2, day: true },
    hours: temps.map((temp, i) => ({ at: hour + i * HOUR, temp, code: codes[i]!, rain: codes[i] === 61 ? 70 : 5, day: i < 6 })),
    days: [[19, 10, 2], [21, 11, 1], [18, 12, 61], [16, 9, 80], [17, 8, 3], [20, 9, 1], [22, 12, 1]].map(([max, min, code], i) => ({
      at: midnight + i * DAY, max: max!, min: min!, code: code!, rain: code! >= 60 ? 75 : 5, sunrise: midnight + i * DAY + 6 * HOUR, sunset: midnight + i * DAY + 20 * HOUR,
    })),
  };
}
