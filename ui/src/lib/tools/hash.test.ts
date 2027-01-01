import { createHash } from 'node:crypto';
import { describe, expect, it } from 'vitest';
import { sha } from './hash';
import { md5 } from './md5';

describe('hashes', () => {
  it.each([
    ['', 'd41d8cd98f00b204e9800998ecf8427e'], ['a', '0cc175b9c0f1b6a831c399e269772661'], ['abc', '900150983cd24fb0d6963f7d28e17f72'],
    ['message digest', 'f96b697d7cb7938d525a2f31aaf161d0'],
    ['12345678901234567890123456789012345678901234567890123456789012345678901234567890', '57edf4a22be3c955ac49da2e2107b67a'],
  ])('md5 of the RFC sample %j', (text, hash) => expect(md5(text)).toBe(hash));

  it('md5 agrees with OpenSSL around the block borders', () => {
    for (const n of [54, 55, 56, 57, 63, 64, 65, 119, 120, 1000]) {
      const text = 'ü'.repeat(n);
      const bytes = 'x'.repeat(n);
      expect(md5(text)).toBe(createHash('md5').update(text).digest('hex'));
      expect(md5(bytes)).toBe(createHash('md5').update(bytes).digest('hex'));
    }
  });

  it('sha matches known values', async () => {
    expect(await sha('SHA-1', 'abc')).toBe('a9993e364706816aba3e25717850c26c9cd0d89d');
    expect(await sha('SHA-256', '')).toBe('e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855');
    expect(await sha('SHA-512', 'Grüße')).toBe(createHash('sha512').update('Grüße').digest('hex'));
  });
});
