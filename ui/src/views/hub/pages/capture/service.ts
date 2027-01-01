import type { MessageService } from '$lib/types';

/** Service from a typed address. Only https, because these pages ask for a login. */
export function serviceFrom(input: string, taken: readonly string[]): MessageService | null {
  const text = input.trim();
  const address = /^[a-z][a-z\d+.-]*:/i.test(text) ? text : `https://${text}`;
  const url = URL.canParse(address) ? new URL(address) : null;
  if (!url || url.protocol !== 'https:' || !url.hostname.includes('.') || url.username || url.password) return null;
  const label = url.hostname.replace(/^(www|web|app)\./, '').split('.')[0]!;
  const base = label.toLowerCase().replace(/[^a-z0-9-]/g, '') || 'service';
  let id = base;
  for (let n = 2; taken.includes(id); n++) id = `${base}-${n}`;
  return { id, name: label.charAt(0).toUpperCase() + label.slice(1), url: url.href, enabled: true };
}
