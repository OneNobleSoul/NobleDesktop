import type { LocalText } from '../../types';
import type { ConfigField } from '../registry';

export const toggle = (key: string, de: string, en: string, value: boolean): ConfigField => ({ key, type: 'toggle', label: { de, en }, default: value });

/** The first option is the default. */
export const choice = (key: string, label: LocalText, options: [value: string, de: string, en: string][]): ConfigField => ({
  key, type: 'choice', label, default: options[0]?.[0] ?? '', options: options.map(([value, de, en]) => ({ value, label: { de, en } })),
});

/** Read by WidgetFrame: off lets the widget float on the wallpaper. */
export const surface = toggle('surface', 'Hintergrund', 'Background', true);

export const hour12 = toggle('hour12', '12-Stunden-Format', '12-hour format', false);

export const weekStart = choice('weekStart', { de: 'Woche beginnt am', en: 'Week starts on' }, [['monday', 'Montag', 'Monday'], ['sunday', 'Sonntag', 'Sunday']]);
