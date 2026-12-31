import { base64Decode } from './encode';

export interface Jwt {
  header: Record<string, unknown>;
  payload: Record<string, unknown>;
  issuedAt: Date | null;
  expiresAt: Date | null;
}

function section(text: string): Record<string, unknown> | null {
  const json = base64Decode(text);
  if (json === null) return null;
  try {
    const value: unknown = JSON.parse(json);
    return typeof value === 'object' && value !== null && !Array.isArray(value) ? (value as Record<string, unknown>) : null;
  } catch {
    return null;
  }
}

const date = (seconds: unknown): Date | null => (typeof seconds === 'number' && Math.abs(seconds) <= 8.64e12 ? new Date(seconds * 1000) : null);

/** Reads a JSON Web Token. The signature is not checked, that needs the key of the issuer. */
export function decodeJwt(token: string): Jwt | null {
  const parts = token.trim().replace(/^bearer\s+/i, '').split('.');
  if (parts.length !== 3) return null;
  const header = section(parts[0]!);
  const payload = section(parts[1]!);
  if (!header || !payload) return null;
  return { header, payload, issuedAt: date(payload.iat), expiresAt: date(payload.exp) };
}
