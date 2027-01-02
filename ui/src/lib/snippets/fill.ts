// Placeholders such as {ziel} in text snippets. Only names the user has switched on are replaced, everything
// else stays as it is, byte for byte. Nothing is ever escaped or quoted.

/** Not after a sign that gives the braces a meaning of their own, as in `${HOME}`, `#{7*7}` or `{{config}}`. */
const CANDIDATE = /(?<![{$#%@*\\])\{(\p{L}[\p{L}\p{N}_-]{0,31})\}/gu;
const NAME = /^\p{L}[\p{L}\p{N}_-]{0,31}$/u;
/** The same limit as in the backend. */
export const MAX_FIELDS = 12;

export interface Candidate {
  /** In lower case: `{Ziel}` and `{ziel}` are the same. */
  name: string;
  /** False when a letter or digit stands before it each time, as in `HTB{flag}` or `a{3}`. */
  likely: boolean;
}

interface Found { at: number; end: number; name: string }

function* find(text: string): Generator<Found> {
  for (const match of text.matchAll(CANDIDATE)) {
    const name = match[1]!.toLowerCase();
    // A few letters become two in lower case, which the backend refuses.
    if (NAME.test(name)) yield { at: match.index, end: match.index + match[0].length, name };
  }
}

/** What could be a placeholder, each name once and in the order of the text. */
export function candidates(text: string): Candidate[] {
  const found = new Map<string, boolean>();
  for (const { at, name } of find(text)) found.set(name, found.get(name) || !/[\p{L}\p{N}]$/u.test(text.slice(Math.max(0, at - 2), at)));
  return [...found].map(([name, likely]) => ({ name, likely }));
}

/** Names that are switched on and stand in the text. */
export const used = (text: string, fields: readonly string[]): string[] => candidates(text).map((c) => c.name).filter((name) => fields.includes(name));

export type Part = { text: string } | { name: string; /** As it stands in the text. */ raw: string; value: string | undefined };

/** The text cut at its placeholders. One pass: a value with braces in it is not looked at again. */
export function parts(text: string, fields: readonly string[], values: Readonly<Record<string, string>>): Part[] {
  const list: Part[] = [];
  let from = 0;
  for (const { at, end, name } of find(text)) {
    if (!fields.includes(name)) continue;
    if (at > from) list.push({ text: text.slice(from, at) });
    list.push({ name, raw: text.slice(at, end), value: Object.hasOwn(values, name) ? values[name] : undefined });
    from = end;
  }
  if (from < text.length) list.push({ text: text.slice(from) });
  return list;
}

/** A name without a value stays in the text. */
export const fill = (text: string, fields: readonly string[], values: Readonly<Record<string, string>>): string =>
  parts(text, fields, values).map((part) => ('text' in part ? part.text : (part.value ?? part.raw))).join('');

const two = (n: number): string => String(n).padStart(2, '0');

export const isClipboard = (name: string): boolean => name === 'zwischenablage' || name === 'clipboard';

/** The value of a name that fills itself, in both languages. `null` when the clipboard has no text. */
export function builtIn(name: string, now: Date, clip: string | null): string | null | undefined {
  const [year, month, day] = [String(now.getFullYear()), two(now.getMonth() + 1), two(now.getDate())];
  if (name === 'datum') return `${day}.${month}.${year}`;
  if (name === 'date') return `${year}-${month}-${day}`;
  if (name === 'uhrzeit' || name === 'time') return `${two(now.getHours())}:${two(now.getMinutes())}`;
  if (isClipboard(name)) return clip?.replace(/[\r\n]+$/, '') || null;
  return undefined;
}

const SECRET = new Set([
  'pass', 'passwd', 'pwd', 'pw', 'passphrase', 'passcode', 'pin', 'otp', 'totp', 'psk', 'hash', 'token', 'key', 'apikey', 'schlüssel',
  'secret', 'geheim', 'geheimnis', 'creds', 'credentials', 'zugangsdaten',
]);

/** Whether what is typed for this name should be shown as dots. */
export const isSecret = (name: string): boolean => name.split(/[_-]/).some((part) => SECRET.has(part) || /passwor|kennwor/.test(part));
