import { locale } from '$lib/state/i18n.svelte';

const tag = () => (locale.current === 'de' ? 'de-DE' : 'en-GB');

/** 0.5 as `50 %` or `50%`. */
export const percent = (value: number): string => new Intl.NumberFormat(tag(), { style: 'percent', maximumFractionDigits: 0 }).format(value);

export const times = (value: number): string => `${new Intl.NumberFormat(tag(), { minimumFractionDigits: 1, maximumFractionDigits: 2 }).format(value)}×`;

export const pixels = (value: number): string => `${Math.round(value)} px`;
