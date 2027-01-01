import { describe, expect, it } from 'vitest';
import { base64Encode } from './encode';
import { decodeJwt } from './jwt';

const part = (value: unknown) => base64Encode(JSON.stringify(value)).replace(/=+$/, '').replaceAll('+', '-').replaceAll('/', '_');
const token = (payload: unknown) => `${part({ alg: 'HS256', typ: 'JWT' })}.${part(payload)}.c2lnbmF0dXJl`;

describe('decodeJwt', () => {
  it('reads header, payload and dates', () => {
    const jwt = decodeJwt(`Bearer ${token({ sub: 'Jürgen', iat: 1700000000, exp: 1700003600 })}`)!;
    expect(jwt.header).toEqual({ alg: 'HS256', typ: 'JWT' });
    expect(jwt.payload.sub).toBe('Jürgen');
    expect(jwt.expiresAt!.getTime() - jwt.issuedAt!.getTime()).toBe(3_600_000);
  });
  it('copes with missing or odd dates', () => {
    expect(decodeJwt(token({ exp: 'soon' }))!.expiresAt).toBeNull();
    expect(decodeJwt(token({ exp: 1e300 }))!.expiresAt).toBeNull();
  });
  it('refuses everything else', () => {
    for (const text of ['', 'a.b', 'a.b.c', 'www.example.com', `${part([1])}.${part({})}.x`]) expect(decodeJwt(text)).toBeNull();
  });
});
