// The forecast for the place in the settings, shared by all weather widgets of this window.
import { on } from '../../ipc';
import { app } from '../../state/app.svelte';
import { isPreview } from '../context';
import { cachedForecast, getForecast, type Weather } from '../weather';
import type { Live } from './live.svelte';
import { sampleWeather } from './sampleWeather';

/** getForecast answers from the cache most of the time, so checking often costs nothing. */
const CHECK_MS = 5 * 60_000;

let weather = $state.raw<Weather | null>(null);
let error = $state.raw('');
let users = 0;
let stop: (() => void) | undefined;
let load: (force?: boolean) => void = () => {};

export const hasPlace = (): boolean => app.settings.weather.label !== '' || app.settings.weather.lat !== 0 || app.settings.weather.lon !== 0;

function follow(): () => void {
  return $effect.root(() => {
    // Primitives, so other changes in the settings do not start a request.
    const active = $derived(app.settings.weather.enabled && hasPlace());
    const lat = $derived(app.settings.weather.lat);
    const lon = $derived(app.settings.weather.lon);
    $effect(() => {
      if (!active) {
        weather = null;
        return;
      }
      const at = [lat, lon] as const;
      let current = true;
      weather = cachedForecast(...at);
      load = (force = false) => {
        if (document.hidden && !force) return;
        getForecast(...at, force).then(
          (next) => {
            if (!current) return;
            weather = next;
            error = '';
          },
          (e: unknown) => current && (error = e instanceof Error ? e.message : String(e)),
        );
      };
      const check = () => load();
      check();
      const timer = setInterval(check, CHECK_MS);
      const off = on('weather', check);
      window.addEventListener('online', check);
      document.addEventListener('visibilitychange', check);
      return () => {
        current = false;
        clearInterval(timer);
        off();
        window.removeEventListener('online', check);
        document.removeEventListener('visibilitychange', check);
      };
    });
  });
}

const live: Live<Weather | null> = {
  get value() { return weather; },
  get status() { return weather ? 'ready' : error ? 'error' : 'loading'; },
  get error() { return error; },
  reload: () => {
    error = '';
    load(true);
  },
};

export function useWeather(): Live<Weather | null> {
  if (isPreview()) return { value: sampleWeather(Date.now()), status: 'ready', error: '', reload: () => {} };
  $effect(() => {
    if (users++ === 0) stop = follow();
    return () => {
      if (--users === 0) stop?.();
    };
  });
  return live;
}
