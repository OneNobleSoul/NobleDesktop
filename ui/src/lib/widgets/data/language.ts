import { locale } from '../../state/i18n.svelte';

/** Language tag for Intl formats that i18n.svelte.ts does not wrap. */
export const languageTag = (): string => (locale.current === 'de' ? 'de-DE' : 'en-GB');
