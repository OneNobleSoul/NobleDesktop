// Reading list entries from pasted text.
export interface LinkInput { title: string; url: string }

/** Accepts `https://…`, `example.org/page` and a title before or after the address. */
export function parseLink(input: string): LinkInput | null {
  const words = input.trim().split(/\s+/);
  const isAddress = (w: string) => /^https?:\/\/\S+$/i.test(w) || /^(?:[a-z0-9-]+\.)+[a-z]{2,}(?:[/?#]\S*)?$/i.test(w);
  const i = words.findIndex((w) => /^https?:\/\//i.test(w)) >= 0 ? words.findIndex((w) => /^https?:\/\//i.test(w)) : words.findIndex(isAddress);
  const address = words[i];
  if (address === undefined) return null;
  const text = /^https?:/i.test(address) ? address : `https://${address}`;
  if (!URL.canParse(text)) return null;
  const url = new URL(text);
  if (!url.hostname.includes('.')) return null;
  const title = words.filter((_, n) => n !== i).join(' ');
  return { url: url.href, title: title || titleOf(url) };
}

export const hostOf = (url: string): string => (URL.canParse(url) ? new URL(url).hostname.replace(/^www\./, '') : url);

/** The last readable part of the path, otherwise the host. */
function titleOf(url: URL): string {
  const segment = url.pathname.split('/').filter(Boolean).pop() ?? '';
  let words = segment.replace(/\.[a-z]{2,5}$/i, '');
  try {
    words = decodeURIComponent(words);
  } catch {
    return hostOf(url.href);
  }
  words = words.replace(/[-_+]+/g, ' ').trim();
  // Ids and numbers say less than the host.
  if (words.length < 3 || !/[\p{L}]{3}/u.test(words) || /^[0-9a-f]{8,}$/i.test(words)) return hostOf(url.href);
  return words[0]!.toUpperCase() + words.slice(1);
}
