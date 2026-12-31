// Addresses for the web window. Nothing is contacted before the user presses a button.
import type { LocalText } from '$lib/types';

const search = (base: string, home: string) => (words: string) => (words ? base + encodeURIComponent(words) : home);

const pictures = search('https://www.google.com/search?udm=2&q=', 'https://images.google.com/');

/** Without words the start page of the site opens. */
export const SITES: { name: LocalText; url: (words: string) => string }[] = [
  { name: 'Pinterest', url: search('https://www.pinterest.com/search/pins/?q=', 'https://www.pinterest.com/') },
  { name: 'Unsplash', url: search('https://unsplash.com/s/photos/', 'https://unsplash.com/') },
  { name: { de: 'Google Bilder', en: 'Google Images' }, url: pictures },
];

/** What was typed as an address, or a picture search for it. */
export function target(typed: string): string {
  const text = typed.trim();
  const address = /^https?:\/\//i.test(text) ? text : /^[^\s/@:]+\.[a-z]{2,}(:\d+)?([/?#]\S*)?$/i.test(text) ? `https://${text}` : '';
  if (address && URL.canParse(address)) return new URL(address).href;
  return pictures(text);
}
