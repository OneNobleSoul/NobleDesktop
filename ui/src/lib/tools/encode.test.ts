import { describe, expect, it } from 'vitest';
import { base64Decode, base64Encode, hexDecode, hexEncode, htmlDecode, htmlEncode, urlDecode, urlEncode } from './encode';

const SAMPLE = 'Grüße & <b>Küsse</b> "😀"\n';

describe('encode', () => {
  it('round trips', () => {
    expect(base64Decode(base64Encode(SAMPLE))).toBe(SAMPLE);
    expect(hexDecode(hexEncode(SAMPLE))).toBe(SAMPLE);
    expect(urlDecode(urlEncode(SAMPLE)!)).toBe(SAMPLE);
    expect(htmlDecode(htmlEncode(SAMPLE))).toBe(SAMPLE);
    const long = 'ä'.repeat(50_000);
    expect(base64Decode(base64Encode(long))).toBe(long);
  });
  it('matches known values', () => {
    expect(base64Encode('hallo')).toBe('aGFsbG8=');
    expect(hexEncode('hé')).toBe('68c3a9');
    expect(urlEncode('a b&c')).toBe('a%20b%26c');
    expect(htmlEncode(`<a href="x">'&'</a>`)).toBe('&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;');
  });
  it('is forgiving where it is safe', () => {
    expect(base64Decode('aGFs\nbG8')).toBe('hallo');
    expect(base64Decode('8J-YgA')).toBe('😀');
    expect(hexDecode('0x68 0x69')).toBe('hi');
    expect(hexDecode('68:69')).toBe('hi');
    expect(urlDecode('a+b%21')).toBe('a b!');
    expect(htmlDecode('&euro; &#x41; &nbsp;&amp;lt; </textarea>x')).toBe('€ A \u00a0&lt; </textarea>x');
  });
  it('returns null for invalid input', () => {
    expect(base64Decode('a')).toBeNull();
    expect(base64Decode('ä')).toBeNull();
    expect(base64Decode('/w==')).toBeNull();
    expect(hexDecode('abc')).toBeNull();
    expect(hexDecode('zz')).toBeNull();
    expect(urlDecode('%E0%A4%A')).toBeNull();
    expect(urlEncode('\ud800')).toBeNull();
  });
});
