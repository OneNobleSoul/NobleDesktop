import { describe, expect, it } from 'vitest';
import { parseSubnet } from './cidr';

describe('parseSubnet', () => {
  it('calculates IPv4 networks', () => {
    expect(parseSubnet('192.168.10.77/26')).toEqual({
      version: 4, address: '192.168.10.77', prefix: 26, network: '192.168.10.64', mask: '255.255.255.192', wildcard: '0.0.0.63',
      broadcast: '192.168.10.127', first: '192.168.10.65', last: '192.168.10.126', hosts: 62n, scope: 'private',
    });
    expect(parseSubnet('0.0.0.0/0')).toMatchObject({ mask: '0.0.0.0', broadcast: '255.255.255.255', hosts: 4294967294n });
  });
  it('knows the small networks', () => {
    expect(parseSubnet('10.0.0.0/31')).toMatchObject({ first: '10.0.0.0', last: '10.0.0.1', hosts: 2n, broadcast: '' });
    expect(parseSubnet('8.8.8.8/32')).toMatchObject({ first: '8.8.8.8', last: '8.8.8.8', hosts: 1n, scope: 'public', mask: '255.255.255.255' });
  });
  it('accepts a mask instead of a prefix', () => {
    expect(parseSubnet('10.1.2.3 255.255.0.0')).toMatchObject({ prefix: 16, network: '10.1.0.0' });
    expect(parseSubnet('10.1.2.3 255.0.255.0')).toBeNull();
  });
  it('calculates IPv6 networks', () => {
    expect(parseSubnet('2001:DB8:0:0:1:0:0:1/64')).toMatchObject({
      version: 6, address: '2001:db8::1:0:0:1', network: '2001:db8::', first: '2001:db8::', last: '2001:db8::ffff:ffff:ffff:ffff', hosts: 1n << 64n, scope: 'documentation',
    });
    expect(parseSubnet('::1/128')).toMatchObject({ scope: 'loopback', address: '::1' });
    expect(parseSubnet('::/0')).toMatchObject({ network: '::' });
    expect(parseSubnet('::ffff:192.0.2.1/96')).toMatchObject({ address: '::ffff:c000:201' });
  });
  it('knows special ranges', () => {
    const scope = (text: string) => parseSubnet(text)?.scope;
    expect([scope('172.31.0.1/24'), scope('172.32.0.1/24'), scope('100.64.0.1/10'), scope('fe80::1/64'), scope('fd12::1/48')]).toEqual(['private', 'public', 'shared', 'linkLocal', 'private']);
  });
  it('refuses the rest', () => {
    for (const text of ['10.0.0.1', '10.0.0.1/33', '10.0.0/24', '256.0.0.1/8', '01.2.3.4/8', '1::2::3/64', '12345::/16', '1:2:3/64', 'a/b', '']) expect(parseSubnet(text)).toBeNull();
  });
});
