/** Names of the home or company network. Blocking them would break that network, not a website. */
const LOCAL = ['localhost', 'localdomain', 'local', 'internal', 'intranet', 'private', 'lan', 'home', 'corp', 'workgroup', 'arpa', 'test', 'example', 'invalid'];
/** Letters, digits and hyphens. Hyphens at position three and four are reserved for punycode. */
const LABEL = /^(?!-)(?!(?!xn)..--)[a-z0-9-]{1,63}(?<!-)$/;

/** Bare domain from anything a user may paste, or null. Same rules as `validate_domain` in noble-core. */
export function parseDomain(input: string): string | null {
  const text = input.trim().toLowerCase();
  const address = /^[a-z][a-z\d+.-]*:\/\//.test(text) ? text : `http://${text}`;
  if (!text || !URL.canParse(address)) return null;
  const host = new URL(address).hostname.replace(/^(www\.)+(?=.+\.)/, '').replace(/\.$/, '');
  const labels = host.split('.');
  const last = labels.at(-1)!;
  if (labels.length < 2 || host.length > 249 || LOCAL.includes(last) || !/^(xn--.+|[a-z]{2,})$/.test(last)) return null;
  return labels.every((l) => LABEL.test(l)) ? host : null;
}

export const presets = {
  social: ['facebook.com', 'instagram.com', 'tiktok.com', 'x.com', 'twitter.com', 'reddit.com', 'threads.net', 'snapchat.com', 'pinterest.com'],
  video: ['youtube.com', 'netflix.com', 'twitch.tv', 'primevideo.com', 'disneyplus.com', 'dailymotion.com'],
  news: ['spiegel.de', 'bild.de', 'welt.de', 'focus.de', 't-online.de', 'cnn.com', 'bbc.com', 'theguardian.com'],
  shopping: ['amazon.de', 'amazon.com', 'ebay.de', 'ebay.com', 'zalando.de', 'temu.com', 'aliexpress.com', 'kleinanzeigen.de'],
  games: ['store.steampowered.com', 'epicgames.com', 'roblox.com', 'chess.com', 'poki.com', 'crazygames.com'],
} as const;
export type PresetId = keyof typeof presets;

export const hasPreset = (domains: readonly string[], id: PresetId): boolean => presets[id].every((d) => domains.includes(d));

/** Adds a preset, or takes it out again when it is complete. */
export function togglePreset(domains: readonly string[], id: PresetId): string[] {
  const list: readonly string[] = presets[id];
  return hasPreset(domains, id) ? domains.filter((d) => !list.includes(d)) : [...domains, ...list.filter((d) => !domains.includes(d))];
}

export const sameDomains = (a: readonly string[], b: readonly string[]): boolean => a.length === b.length && [...a].sort().join() === [...b].sort().join();
