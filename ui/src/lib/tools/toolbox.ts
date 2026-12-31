// The developer toolbox of the palette. Every tool takes a text and returns rows to copy.
import type { Locale } from '../state/i18n.svelte';
import type { LocalText } from '../types';
import { parseSubnet, type Subnet } from './cidr';
import { base64Decode, base64Encode, hexDecode, hexEncode, htmlDecode, htmlEncode, urlDecode, urlEncode } from './encode';
import { formatResult } from './format';
import { sha } from './hash';
import { formatJson } from './json';
import { decodeJwt } from './jwt';
import { md5 } from './md5';
import { password, passwordBits, passwordDefaults, uuid7 } from './random';
import * as text from './text';
import { parseTime, relativeTime } from './time';

export interface ToolRow {
  label: LocalText;
  value: string;
  /** Text for the clipboard when it differs from the shown value. */
  copy?: string;
  swatch?: string;
  /** Copied past the clipboard history. */
  secret?: boolean;
}
export interface ToolResult { rows: ToolRow[]; note?: LocalText; error?: LocalText }
export interface ToolContext { now: number; locale: Locale }

export interface Tool {
  id: string;
  name: LocalText;
  /** Placeholder of the input. */
  hint: LocalText;
  /** Extra words the search finds, separated by spaces. */
  keywords: string;
  /** `sha256 text` runs the tool directly from the search field. */
  prefixes: string[];
  /** `none` runs without input. */
  input: 'none' | 'optional' | 'text';
  run: (input: string, context: ToolContext) => ToolResult | Promise<ToolResult>;
}

const PLAIN: LocalText = { de: 'Text eingeben oder einfügen', en: 'Type or paste text' };
const ENCODED: LocalText = { de: 'Kodiert', en: 'Encoded' };
const DECODED: LocalText = { de: 'Dekodiert', en: 'Decoded' };

type Codec = (input: string) => string | null;

function codec(id: string, name: string, encode: Codec, decode: Codec): Tool {
  return {
    id, name: { de: `${name} kodieren und dekodieren`, en: `${name} encode and decode` }, hint: PLAIN,
    keywords: `${id} encode decode kodieren dekodieren umwandeln`, prefixes: [id], input: 'text',
    run: (input) => {
      const encoded = encode(input);
      const decoded = decode(input);
      const rows: ToolRow[] = [];
      if (encoded !== null) rows.push({ label: ENCODED, value: encoded });
      if (decoded !== null && decoded !== input) rows.push({ label: DECODED, value: decoded });
      return { rows };
    },
  };
}

function hash(id: string, name: string, keywords: string, run: (input: string) => string | Promise<string>, note?: LocalText): Tool {
  return {
    id, name: { de: `${name} berechnen`, en: `Calculate ${name}` }, hint: PLAIN, keywords: `hash prüfsumme checksum ${keywords}`, prefixes: [id], input: 'text',
    run: async (input) => ({ rows: [{ label: name, value: await run(input) }], ...(note ? { note } : {}) }),
  };
}

const SCOPES: Record<Subnet['scope'], Record<Locale, string>> = {
  private: { de: 'Privat', en: 'Private' }, public: { de: 'Öffentlich', en: 'Public' }, loopback: { de: 'Loopback', en: 'Loopback' },
  linkLocal: { de: 'Link-local', en: 'Link-local' }, multicast: { de: 'Multicast', en: 'Multicast' },
  shared: { de: 'Provider (CGNAT)', en: 'Carrier (CGNAT)' }, documentation: { de: 'Dokumentation', en: 'Documentation' },
};

function subnet(input: string, { locale }: ToolContext): ToolResult {
  const s = parseSubnet(input);
  if (!s) return { rows: [], error: { de: 'Schreibe die Adresse mit Präfix, zum Beispiel 192.168.1.10/24.', en: 'Write the address with its prefix, for example 192.168.1.10/24.' } };
  const rows: ToolRow[] = [
    { label: { de: 'Netz', en: 'Network' }, value: `${s.network}/${s.prefix}` },
    { label: { de: 'Hosts', en: 'Hosts' }, value: `${s.first} – ${s.last}` },
    { label: { de: 'Anzahl', en: 'Count' }, value: s.hosts.toLocaleString(locale === 'de' ? 'de-DE' : 'en-GB'), copy: String(s.hosts) },
  ];
  if (s.version === 4) rows.push({ label: { de: 'Maske', en: 'Mask' }, value: s.mask }, { label: 'Wildcard', value: s.wildcard });
  if (s.broadcast) rows.push({ label: 'Broadcast', value: s.broadcast });
  return { rows: [...rows, { label: { de: 'Bereich', en: 'Scope' }, value: SCOPES[s.scope][locale] }] };
}

const dateTime = (date: Date, locale: Locale, timeZone?: string): string =>
  new Intl.DateTimeFormat(locale === 'de' ? 'de-DE' : 'en-GB', { dateStyle: 'medium', timeStyle: 'medium', ...(timeZone ? { timeZone } : {}) }).format(date);

export function timeRows(date: Date, { now, locale }: ToolContext): ToolRow[] {
  return [
    { label: { de: 'Ortszeit', en: 'Local time' }, value: dateTime(date, locale) },
    { label: 'UTC', value: dateTime(date, locale, 'UTC') },
    { label: { de: 'Abstand', en: 'Distance' }, value: relativeTime(date.getTime(), now, locale) },
    { label: 'Unix', value: String(Math.floor(date.getTime() / 1000)) },
    { label: { de: 'Millisekunden', en: 'Milliseconds' }, value: String(date.getTime()) },
    { label: 'ISO 8601', value: date.toISOString() },
  ];
}

function jwt(input: string, { locale, now }: ToolContext): ToolResult {
  const token = decodeJwt(input);
  if (!token) return { rows: [], error: { de: 'Das ist kein vollständiges JWT.', en: 'This is not a complete JWT.' } };
  const rows: ToolRow[] = [
    { label: 'Payload', value: JSON.stringify(token.payload, null, 2) },
    { label: 'Header', value: JSON.stringify(token.header, null, 2) },
  ];
  if (token.expiresAt) {
    const label: LocalText = token.expiresAt.getTime() < now ? { de: 'Abgelaufen', en: 'Expired' } : { de: 'Gültig bis', en: 'Valid until' };
    rows.push({ label, value: `${dateTime(token.expiresAt, locale)}, ${relativeTime(token.expiresAt.getTime(), now, locale)}` });
  }
  if (token.issuedAt) rows.push({ label: { de: 'Ausgestellt', en: 'Issued' }, value: dateTime(token.issuedAt, locale) });
  return { rows, note: { de: 'Die Signatur wird nicht geprüft.', en: 'The signature is not checked.' } };
}

function json(input: string): ToolResult {
  const r = formatJson(input);
  if (!r.ok) return { rows: [], error: { de: `Fehler in Zeile ${r.line}, Spalte ${r.column}.`, en: `Error in line ${r.line}, column ${r.column}.` } };
  return { rows: [{ label: { de: 'Formatiert', en: 'Formatted' }, value: r.pretty }, { label: { de: 'Kompakt', en: 'Compact' }, value: r.compact }] };
}

function passwords(input: string): ToolResult {
  const length = Number(input.trim()) || passwordDefaults.length;
  const make = (label: LocalText, options: Parameters<typeof password>[0]): ToolRow => ({ label, value: password({ length, ...options }), secret: true });
  return {
    rows: [
      make({ de: 'Mit Sonderzeichen', en: 'With symbols' }, {}),
      make({ de: 'Buchstaben und Ziffern', en: 'Letters and digits' }, { symbols: false }),
      { label: 'PIN', value: password({ length: Math.min(length, 6), lower: false, upper: false, symbols: false, readable: false }), secret: true },
    ],
    note: { de: `Zufall des Systems, etwa ${passwordBits({ length })} Bit. Nichts davon wird gespeichert.`, en: `Randomness of the system, about ${passwordBits({ length })} bits. Nothing is stored.` },
  };
}

const NOTATION: [LocalText, (input: string) => string][] = [
  [{ de: 'Großbuchstaben', en: 'Upper case' }, (s) => s.toUpperCase()], [{ de: 'Kleinbuchstaben', en: 'Lower case' }, (s) => s.toLowerCase()],
  [{ de: 'Titel', en: 'Title' }, text.titleCase], ['camelCase', text.camelCase], ['PascalCase', text.pascalCase], ['snake_case', text.snakeCase],
  ['kebab-case', text.kebabCase], ['Slug', text.slug], [{ de: 'Rückwärts', en: 'Reversed' }, text.reverse],
];

function lineRows(input: string, { locale }: ToolContext): ToolResult {
  return {
    rows: [
      { label: { de: 'Sortiert', en: 'Sorted' }, value: text.sortLines(input, locale) }, { label: { de: 'Ohne Doppelte', en: 'Without duplicates' }, value: text.uniqueLines(input) },
      { label: { de: 'Ohne leere Zeilen', en: 'Without empty lines' }, value: text.trimLines(input) }, { label: { de: 'Nummeriert', en: 'Numbered' }, value: text.numberLines(input) },
      { label: { de: 'In einer Zeile', en: 'In one line' }, value: text.joinLines(input) },
    ],
  };
}

function countRows(input: string, { locale }: ToolContext): ToolResult {
  const c = text.count(input);
  const row = (label: LocalText, n: number): ToolRow => ({ label, value: formatResult(n, locale), copy: String(n) });
  return { rows: [row({ de: 'Zeichen', en: 'Characters' }, c.characters), row({ de: 'Ohne Leerzeichen', en: 'Without spaces' }, c.withoutSpaces), row({ de: 'Wörter', en: 'Words' }, c.words), row({ de: 'Zeilen', en: 'Lines' }, c.lines), row('Bytes (UTF-8)', c.bytes)] };
}

export const toolbox: Tool[] = [
  codec('base64', 'Base64', base64Encode, base64Decode),
  codec('url', 'URL', urlEncode, urlDecode),
  codec('hex', 'Hex', hexEncode, hexDecode),
  codec('html', 'HTML', htmlEncode, htmlDecode),
  hash('sha256', 'SHA-256', 'sha2 sha', (s) => sha('SHA-256', s)),
  hash('sha512', 'SHA-512', 'sha2 sha', (s) => sha('SHA-512', s)),
  hash('sha1', 'SHA-1', 'sha git', (s) => sha('SHA-1', s), { de: 'Nur zum Vergleichen. SHA-1 schützt nicht mehr.', en: 'Only for comparing. SHA-1 no longer protects.' }),
  hash('md5', 'MD5', '', md5, { de: 'Nur zum Vergleichen. MD5 schützt nicht mehr.', en: 'Only for comparing. MD5 no longer protects.' }),
  {
    id: 'uuid', name: { de: 'UUID erzeugen', en: 'Create UUID' }, hint: '', keywords: 'guid zufall random id', prefixes: ['uuid', 'guid'], input: 'none',
    run: (_, { now }) => ({ rows: [{ label: { de: 'Zufällig (v4)', en: 'Random (v4)' }, value: crypto.randomUUID() }, { label: { de: 'Zeitlich sortierbar (v7)', en: 'Sortable by time (v7)' }, value: uuid7(now) }] }),
  },
  {
    id: 'password', name: { de: 'Passwort erzeugen', en: 'Create password' }, hint: { de: 'Länge, zum Beispiel 24', en: 'Length, for example 24' }, keywords: 'kennwort generator zufall random pin',
    prefixes: ['password', 'passwort', 'pw'], input: 'optional', run: passwords,
  },
  {
    id: 'json', name: { de: 'JSON formatieren', en: 'Format JSON' }, hint: { de: 'JSON einfügen', en: 'Paste JSON' }, keywords: 'pretty beautify minify prüfen validate', prefixes: ['json'], input: 'text', run: json,
  },
  {
    id: 'jwt', name: { de: 'JWT lesen', en: 'Read JWT' }, hint: { de: 'Token einfügen', en: 'Paste a token' }, keywords: 'token bearer decode dekodieren json web token', prefixes: ['jwt'], input: 'text', run: jwt,
  },
  {
    id: 'cidr', name: { de: 'Subnetz berechnen', en: 'Calculate subnet' }, hint: '192.168.1.10/24', keywords: 'cidr ip netz netzwerk network mask maske ipv4 ipv6', prefixes: ['cidr', 'ip', 'subnet'], input: 'text', run: subnet,
  },
  {
    id: 'time', name: { de: 'Zeitstempel umrechnen', en: 'Convert timestamp' }, hint: { de: '1767225600, 24.12.2026 18:00 oder leer für jetzt', en: '1767225600, 2026-12-24 18:00 or empty for now' },
    keywords: 'unix epoch datum date zeit time timestamp', prefixes: ['time', 'zeit', 'unix'], input: 'optional',
    run: (input, context) => {
      const date = parseTime(input.trim() || 'now', context.now);
      return date ? { rows: timeRows(date, context) } : { rows: [], error: { de: 'Dieses Datum lässt sich nicht lesen.', en: 'This date cannot be read.' } };
    },
  },
  {
    id: 'case', name: { de: 'Schreibweise ändern', en: 'Change notation' }, hint: PLAIN, keywords: 'text upper lower camel snake kebab slug titel title groß klein reverse', prefixes: ['case', 'text', 'slug'], input: 'text',
    run: (input) => ({ rows: NOTATION.map(([label, change]) => ({ label, value: change(input) })) }),
  },
  { id: 'lines', name: { de: 'Zeilen sortieren und aufräumen', en: 'Sort and tidy lines' }, hint: PLAIN, keywords: 'text sort unique duplikate trim nummerieren join', prefixes: ['lines', 'zeilen'], input: 'text', run: lineRows },
  { id: 'count', name: { de: 'Zeichen und Wörter zählen', en: 'Count characters and words' }, hint: PLAIN, keywords: 'text länge length wörter words bytes', prefixes: ['count', 'zähle'], input: 'text', run: countRows },
];

/** Finds the tool for `sha256 hello`. */
export function parsePrefix(query: string): { tool: Tool; input: string } | null {
  const [, prefix, input] = /^(\S+)(?:\s([\s\S]*))?$/.exec(query.trimStart()) ?? [];
  const tool = prefix && toolbox.find((t) => t.prefixes.includes(prefix.toLowerCase()));
  if (!tool) return null;
  const ready = tool.input !== 'text' || (input ?? '').trim() !== '';
  return ready && (input !== undefined || tool.input === 'none') ? { tool, input: input ?? '' } : null;
}
