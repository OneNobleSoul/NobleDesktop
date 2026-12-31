import { bytesToHex, toBytes } from './encode';

export type ShaKind = 'SHA-1' | 'SHA-256' | 'SHA-512';

export const sha = async (kind: ShaKind, text: string): Promise<string> => bytesToHex(new Uint8Array(await crypto.subtle.digest(kind, toBytes(text))));
