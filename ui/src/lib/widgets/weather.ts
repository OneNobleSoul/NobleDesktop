// Weather from Open-Meteo (https://open-meteo.com, CC BY 4.0). No key, no account.
// Coordinates are rounded to about one kilometre. Callers check `settings.weather.enabled` first.
import { locale, type Locale } from '../state/i18n.svelte';
import type { LocalText, TempUnit } from '../types';

export type Condition = 'clear' | 'partly' | 'cloudy' | 'fog' | 'drizzle' | 'rain' | 'sleet' | 'snow' | 'showers' | 'snowShowers' | 'thunder';

/** Temperatures in °C, wind in km/h, probabilities 0..100, times in Unix milliseconds. */
export interface Weather {
  fetchedAt: number;
  /** Difference between the place and UTC, to show its local time. */
  utcOffsetMs: number;
  now: { temp: number; feels: number; humidity: number; wind: number; code: number; day: boolean };
  hours: { at: number; temp: number; code: number; rain: number; day: boolean }[];
  days: { at: number; min: number; max: number; code: number; rain: number; sunrise: number; sunset: number }[];
}

export interface Place { id: number; name: string; region: string; country: string; lat: number; lon: number }

const FRESH_MS = 30 * 60_000;
/** Older data is worse than none. */
const USABLE_MS = 12 * 3600_000;
const TIMEOUT_MS = 12_000;
const CACHE_KEY = 'noble.weather';

// Codes -----------------------------------------------------------------------

/** WMO weather interpretation codes as used by Open-Meteo. */
export function condition(code: number): Condition {
  if (code <= 1) return 'clear';
  if (code === 2) return 'partly';
  if (code === 3) return 'cloudy';
  if (code === 45 || code === 48) return 'fog';
  if (code >= 51 && code <= 55) return 'drizzle';
  if ([56, 57, 66, 67].includes(code)) return 'sleet';
  if (code >= 61 && code <= 65) return 'rain';
  if (code >= 71 && code <= 77) return 'snow';
  if (code >= 80 && code <= 82) return 'showers';
  if (code === 85 || code === 86) return 'snowShowers';
  return code >= 95 ? 'thunder' : 'cloudy';
}

const NAMES: Record<Condition, LocalText> = {
  clear: { de: 'Klar', en: 'Clear' }, partly: { de: 'Leicht bewölkt', en: 'Partly cloudy' }, cloudy: { de: 'Bedeckt', en: 'Overcast' },
  fog: { de: 'Nebel', en: 'Fog' }, drizzle: { de: 'Nieselregen', en: 'Drizzle' }, rain: { de: 'Regen', en: 'Rain' },
  sleet: { de: 'Gefrierender Regen', en: 'Freezing rain' }, snow: { de: 'Schnee', en: 'Snow' }, showers: { de: 'Regenschauer', en: 'Showers' },
  snowShowers: { de: 'Schneeschauer', en: 'Snow showers' }, thunder: { de: 'Gewitter', en: 'Thunderstorm' },
};
export const conditionName = (code: number): LocalText => NAMES[condition(code)];

/** Rounded. Adding zero turns -0 into 0, which would be printed with a minus. */
export const inUnit = (celsius: number, unit: TempUnit): number => Math.round(unit === 'fahrenheit' ? celsius * 1.8 + 32 : celsius) + 0;

// Parsing ---------------------------------------------------------------------

type Json = Record<string, unknown>;
const record = (v: unknown): Json => (v !== null && typeof v === 'object' ? (v as Json) : {});
const list = (v: unknown): unknown[] => (Array.isArray(v) ? v : []);
const number = (v: unknown): number => (typeof v === 'number' && Number.isFinite(v) ? v : Number.NaN);
const orZero = (v: unknown): number => number(v) || 0;

/** Throws when the answer has no usable temperature. Rows with gaps are left out. */
export function parseForecast(raw: unknown, fetchedAt: number): Weather {
  const root = record(raw);
  const current = record(root.current);
  const hourly = record(root.hourly);
  const daily = record(root.daily);
  const temp = number(current.temperature_2m);
  if (Number.isNaN(temp)) throw new Error('Open-Meteo: unexpected answer');

  const column = (table: Json, name: string) => list(table[name]);
  const h = { temp: column(hourly, 'temperature_2m'), code: column(hourly, 'weather_code'), rain: column(hourly, 'precipitation_probability'), day: column(hourly, 'is_day') };
  const d = {
    min: column(daily, 'temperature_2m_min'), max: column(daily, 'temperature_2m_max'), code: column(daily, 'weather_code'),
    rain: column(daily, 'precipitation_probability_max'), rise: column(daily, 'sunrise'), set: column(daily, 'sunset'),
  };
  return {
    fetchedAt,
    utcOffsetMs: orZero(root.utc_offset_seconds) * 1000,
    now: {
      temp, feels: number(current.apparent_temperature) || temp, humidity: orZero(current.relative_humidity_2m),
      wind: orZero(current.wind_speed_10m), code: orZero(current.weather_code), day: current.is_day !== 0,
    },
    hours: column(hourly, 'time')
      .map((at, i) => ({ at: number(at) * 1000, temp: number(h.temp[i]), code: orZero(h.code[i]), rain: orZero(h.rain[i]), day: h.day[i] !== 0 }))
      .filter((x) => !Number.isNaN(x.at + x.temp)),
    days: column(daily, 'time')
      .map((at, i) => ({
        at: number(at) * 1000, min: number(d.min[i]), max: number(d.max[i]), code: orZero(d.code[i]), rain: orZero(d.rain[i]),
        sunrise: orZero(d.rise[i]) * 1000, sunset: orZero(d.set[i]) * 1000,
      }))
      .filter((x) => !Number.isNaN(x.at + x.min + x.max)),
  };
}

export function parsePlaces(raw: unknown): Place[] {
  return list(record(raw).results).flatMap((entry) => {
    const r = record(entry);
    const lat = number(r.latitude);
    const lon = number(r.longitude);
    if (typeof r.name !== 'string' || Number.isNaN(lat + lon)) return [];
    const word = (v: unknown) => (typeof v === 'string' ? v : '');
    return [{ id: orZero(r.id), name: r.name, region: word(r.admin1), country: word(r.country), lat, lon }];
  });
}

/** The next `count` hours, starting with the current one. */
export const upcoming = (weather: Weather, now: number, count: number): Weather['hours'] => {
  const start = weather.hours.findIndex((h) => h.at + 3600_000 > now);
  return start < 0 ? [] : weather.hours.slice(start, start + count);
};

// Requests and cache ----------------------------------------------------------

export const forecastUrl = (lat: number, lon: number): string =>
  `https://api.open-meteo.com/v1/forecast?${new URLSearchParams({
    latitude: lat.toFixed(2), longitude: lon.toFixed(2), timezone: 'auto', timeformat: 'unixtime', forecast_days: '7',
    current: 'temperature_2m,apparent_temperature,relative_humidity_2m,is_day,weather_code,wind_speed_10m',
    hourly: 'temperature_2m,weather_code,precipitation_probability,is_day',
    daily: 'weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,sunrise,sunset',
  })}`;

const placeKey = (lat: number, lon: number): string => `${lat.toFixed(2)},${lon.toFixed(2)}`;

/** All windows share the cache through localStorage, so only one of them asks the server. */
export function cachedForecast(lat: number, lon: number, now = Date.now(), maxAge = USABLE_MS): Weather | null {
  try {
    const entry = JSON.parse(localStorage.getItem(CACHE_KEY) ?? 'null') as { key: string; weather: Weather } | null;
    if (entry?.key !== placeKey(lat, lon)) return null;
    const age = now - entry.weather.fetchedAt;
    return age >= 0 && age < maxAge ? entry.weather : null;
  } catch {
    return null;
  }
}

async function getJson(url: string): Promise<unknown> {
  const answer = await fetch(url, { signal: AbortSignal.timeout(TIMEOUT_MS), credentials: 'omit', referrerPolicy: 'no-referrer' });
  if (!answer.ok) throw new Error(`Open-Meteo: ${answer.status}`);
  return answer.json();
}

const running = new Map<string, Promise<Weather>>();

/** Forecast from the cache when it is younger than half an hour, otherwise from the server. */
export function getForecast(lat: number, lon: number, force = false): Promise<Weather> {
  const fresh = force ? null : cachedForecast(lat, lon, Date.now(), FRESH_MS);
  if (fresh) return Promise.resolve(fresh);
  const key = placeKey(lat, lon);
  let request = running.get(key);
  if (!request) {
    request = getJson(forecastUrl(lat, lon))
      .then((raw) => {
        const weather = parseForecast(raw, Date.now());
        localStorage.setItem(CACHE_KEY, JSON.stringify({ key, weather }));
        return weather;
      })
      .finally(() => running.delete(key));
    running.set(key, request);
  }
  return request;
}

/** Places for a name or a postcode. Asks the server only from two letters on. */
export async function searchPlaces(query: string, language: Locale = locale.current): Promise<Place[]> {
  const name = query.trim();
  if (name.length < 2) return [];
  const params = new URLSearchParams({ name, count: '6', language, format: 'json' });
  return parsePlaces(await getJson(`https://geocoding-api.open-meteo.com/v1/search?${params}`));
}
