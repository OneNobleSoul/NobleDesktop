// Text encodings. Decoders return null when the input is not valid.

const utf8 = new TextEncoder();

export const toBytes = (text: string): Uint8Array<ArrayBuffer> => utf8.encode(text);

function fromBytes(bytes: Uint8Array): string | null {
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    return null;
  }
}

export function bytesToBase64(bytes: Uint8Array): string {
  let binary = '';
  // In steps, because every argument of fromCharCode lives on the stack.
  for (let i = 0; i < bytes.length; i += 8192) binary += String.fromCharCode(...bytes.subarray(i, i + 8192));
  return btoa(binary);
}

export const base64Encode = (text: string): string => bytesToBase64(toBytes(text));

/** Accepts the URL safe alphabet, missing padding and line breaks. */
export function base64Decode(text: string): string | null {
  const clean = text.replace(/\s/g, '').replaceAll('-', '+').replaceAll('_', '/').replace(/=+$/, '');
  if (!clean || clean.length % 4 === 1 || !/^[A-Za-z0-9+/]+$/.test(clean)) return null;
  return fromBytes(Uint8Array.from(atob(clean), (c) => c.charCodeAt(0)));
}

export const hexEncode = (text: string): string => bytesToHex(toBytes(text));

export const bytesToHex = (bytes: Uint8Array): string => Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');

/** Accepts `68 65`, `68:65`, `0x68 0x65` and `6865`. */
export function hexDecode(text: string): string | null {
  const clean = text.replace(/0x/gi, '').replace(/[\s:,-]/g, '');
  if (!clean || clean.length % 2 || !/^[0-9a-f]+$/i.test(clean)) return null;
  return fromBytes(Uint8Array.from(clean.match(/../g)!, (h) => parseInt(h, 16)));
}

/** Null for text with broken surrogates, which cannot be written as UTF-8. */
export function urlEncode(text: string): string | null {
  try {
    return encodeURIComponent(text);
  } catch {
    return null;
  }
}

export function urlDecode(text: string): string | null {
  try {
    return decodeURIComponent(text.replaceAll('+', ' '));
  } catch {
    return null;
  }
}

const ENTITIES: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
export const htmlEncode = (text: string): string => text.replace(/[&<>"']/g, (c) => ENTITIES[c]!);

/** Uses the parser of the browser, so all named entities work. The document is inert. */
export function htmlDecode(text: string): string {
  const area = document.implementation.createHTMLDocument('').createElement('textarea');
  area.innerHTML = text.replaceAll('<', '&lt;');
  return area.textContent;
}
