import { formatNumber, translator } from '$lib/state/i18n.svelte';
import type { DownloadQuality } from '$lib/types';

const t = translator({
  hours: ['noch {n} h', '{n} h left'], minutes: ['noch {n} min', '{n} min left'], seconds: ['noch {n} s', '{n} s left'],
  best: ['Beste Qualität', 'Best quality'], audio: ['Nur Ton', 'Sound only'],
});

/** 3753 as `1:02:33`. */
export function duration(seconds: number): string {
  const parts = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, Math.floor(seconds) % 60];
  return (parts[0] ? parts : parts.slice(1)).map((n, i) => (i ? String(n).padStart(2, '0') : n)).join(':');
}

export function remaining(seconds: number): string {
  if (seconds < 60) return t('seconds', { n: Math.ceil(seconds) });
  if (seconds < 3600) return t('minutes', { n: Math.round(seconds / 60) });
  return t('hours', { n: formatNumber(seconds / 3600, 1) });
}

/** The names people know from their screen. */
export const heightName = (height: number): string => ({ 4320: '8K', 2160: '4K' })[height] ?? `${height}p`;

export const qualityName = (quality: DownloadQuality): string => (quality === 'best' || quality === 'audio' ? t(quality) : heightName(+quality));
