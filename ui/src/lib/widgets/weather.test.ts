import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cachedForecast, condition, forecastUrl, getForecast, inUnit, parseForecast, parsePlaces, searchPlaces, upcoming } from './weather';

const HOUR = 3600;
const start = 1_798_700_400;
const answer = {
  utc_offset_seconds: 3600,
  current: { temperature_2m: 3.4, apparent_temperature: 0.2, relative_humidity_2m: 81, is_day: 1, weather_code: 61, wind_speed_10m: 14.2 },
  hourly: {
    time: [0, 1, 2, 3].map((i) => start + i * HOUR), temperature_2m: [3, 4, null, 5], weather_code: [61, 3, 3, 0],
    precipitation_probability: [80, null, 10, 0], is_day: [1, 1, 1, 0],
  },
  daily: {
    time: [start, start + 24 * HOUR], temperature_2m_min: [1, -2], temperature_2m_max: [5, 3], weather_code: [61, 71],
    precipitation_probability_max: [90, 40], sunrise: [start + 8 * HOUR, start + 32 * HOUR], sunset: [start + 16 * HOUR, start + 40 * HOUR],
  },
};

const respond = (body: unknown, ok = true) => vi.fn(async (_url: string, _init?: RequestInit) => ({ ok, status: ok ? 200 : 500, json: async () => body }) as Response);

beforeEach(() => localStorage.clear());
afterEach(() => vi.unstubAllGlobals());

describe('parseForecast', () => {
  it('turns columns into rows and skips gaps', () => {
    const w = parseForecast(answer, 7);
    expect(w.now).toEqual({ temp: 3.4, feels: 0.2, humidity: 81, wind: 14.2, code: 61, day: true });
    expect(w.hours.map((h) => h.temp)).toEqual([3, 4, 5]);
    expect(w.hours[1]!.rain).toBe(0);
    expect(w.hours[2]!.day).toBe(false);
    expect(w.days[1]).toMatchObject({ min: -2, max: 3, code: 71 });
    expect(w.utcOffsetMs).toBe(3_600_000);
  });
  it('rejects answers without a temperature', () => {
    for (const bad of [null, 'x', {}, { error: true, reason: 'limit' }, { current: { temperature_2m: 'warm' } }]) {
      expect(() => parseForecast(bad, 0)).toThrow();
    }
  });
  it('starts with the current hour', () => {
    const w = parseForecast(answer, 0);
    expect(upcoming(w, (start + 1.5 * HOUR) * 1000, 2).map((h) => h.temp)).toEqual([4, 5]);
    expect(upcoming(w, (start + 99 * HOUR) * 1000, 2)).toEqual([]);
  });
});

it('maps every WMO code to a condition', () => {
  expect([0, 2, 3, 45, 53, 57, 63, 75, 81, 86, 96].map(condition)).toEqual([
    'clear', 'partly', 'cloudy', 'fog', 'drizzle', 'sleet', 'rain', 'snow', 'showers', 'snowShowers', 'thunder',
  ]);
  expect(condition(42)).toBe('cloudy');
});

it('converts units without a negative zero', () => {
  expect(inUnit(20, 'fahrenheit')).toBe(68);
  expect(Object.is(inUnit(-0.3, 'celsius'), 0)).toBe(true);
});

describe('places', () => {
  it('reads results and drops broken ones', () => {
    const places = parsePlaces({ results: [{ id: 1, name: 'Bremen', admin1: 'Bremen', country: 'Deutschland', latitude: 53.07, longitude: 8.8 }, { name: 'Nowhere' }] });
    expect(places).toEqual([{ id: 1, name: 'Bremen', region: 'Bremen', country: 'Deutschland', lat: 53.07, lon: 8.8 }]);
    expect(parsePlaces({ generationtime_ms: 1 })).toEqual([]);
  });
  it('does not ask for a single letter and escapes the query', async () => {
    const fetch = respond({ results: [] });
    vi.stubGlobal('fetch', fetch);
    await searchPlaces(' B ', 'de');
    expect(fetch).not.toHaveBeenCalled();
    await searchPlaces('Köln & Umland', 'de');
    expect(fetch.mock.calls[0]![0]).toContain('name=K%C3%B6ln+%26+Umland');
  });
});

describe('getForecast', () => {
  it('rounds the coordinates', () => {
    expect(forecastUrl(52.520008, 13.404954)).toContain('latitude=52.52&longitude=13.40&');
  });
  it('asks once for parallel calls and then uses the cache', async () => {
    const fetch = respond(answer);
    vi.stubGlobal('fetch', fetch);
    await Promise.all([getForecast(1, 2), getForecast(1, 2)]);
    await getForecast(1, 2);
    expect(fetch).toHaveBeenCalledTimes(1);
    await getForecast(3, 4);
    expect(fetch).toHaveBeenCalledTimes(2);
    expect(cachedForecast(1, 2)).toBeNull();
    expect(cachedForecast(3, 4)?.now.temp).toBe(3.4);
  });
  it('drops data that is too old', async () => {
    vi.stubGlobal('fetch', respond(answer));
    await getForecast(1, 2);
    expect(cachedForecast(1, 2, Date.now() + 11 * 3600_000)).not.toBeNull();
    expect(cachedForecast(1, 2, Date.now() + 13 * 3600_000)).toBeNull();
  });
  it('passes errors on and can try again', async () => {
    vi.stubGlobal('fetch', respond({}, false));
    await expect(getForecast(1, 2)).rejects.toThrow('500');
    vi.stubGlobal('fetch', respond(answer));
    await expect(getForecast(1, 2)).resolves.toMatchObject({ now: { temp: 3.4 } });
  });
});
