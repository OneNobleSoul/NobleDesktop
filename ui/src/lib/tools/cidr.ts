// Subnet calculator for IPv4 and IPv6.

export interface Subnet {
  version: 4 | 6;
  address: string;
  prefix: number;
  network: string;
  /** Empty for IPv6. */
  mask: string;
  wildcard: string;
  broadcast: string;
  first: string;
  last: string;
  /** Usable hosts. */
  hosts: bigint;
  scope: 'private' | 'loopback' | 'linkLocal' | 'multicast' | 'shared' | 'documentation' | 'public';
}

function parseV4(text: string): bigint | null {
  const parts = text.split('.');
  if (parts.length !== 4 || parts.some((p) => !/^\d{1,3}$/.test(p) || Number(p) > 255 || (p.length > 1 && p.startsWith('0')))) return null;
  return parts.reduce((n, p) => (n << 8n) | BigInt(p), 0n);
}

function parseV6(text: string): bigint | null {
  let source = text.toLowerCase();
  const embedded = /^(.*:)(\d+\.\d+\.\d+\.\d+)$/.exec(source);
  if (embedded) {
    const v4 = parseV4(embedded[2]!);
    if (v4 === null) return null;
    source = `${embedded[1]}${(v4 >> 16n).toString(16)}:${(v4 & 0xffffn).toString(16)}`;
  }
  const halves = source.split('::');
  if (halves.length > 2) return null;
  const [head, tail] = halves.map((h) => (h ? h.split(':') : [])) as [string[], string[]?];
  const missing = 8 - head.length - (tail?.length ?? 0);
  if (tail ? missing < 1 : missing !== 0) return null;
  const groups = [...head, ...Array<string>(tail ? missing : 0).fill('0'), ...(tail ?? [])];
  if (groups.some((g) => !/^[0-9a-f]{1,4}$/.test(g))) return null;
  return groups.reduce((n, g) => (n << 16n) | BigInt(`0x${g}`), 0n);
}

const formatV4 = (n: bigint): string => [24n, 16n, 8n, 0n].map((s) => (n >> s) & 255n).join('.');

/** Shortest form after RFC 5952: the longest run of zeros becomes `::`. */
function formatV6(n: bigint): string {
  const groups = Array.from({ length: 8 }, (_, i) => ((n >> BigInt(112 - i * 16)) & 0xffffn).toString(16));
  let best = { at: -1, length: 1 };
  for (let i = 0; i < 8; i++) {
    let end = i;
    while (groups[end] === '0') end++;
    if (end - i > best.length) best = { at: i, length: end - i };
    if (end > i) i = end;
  }
  return best.at < 0 ? groups.join(':') : `${groups.slice(0, best.at).join(':')}::${groups.slice(best.at + best.length).join(':')}`;
}

function prefixOf(text: string, bits: number): number | null {
  if (/^\d{1,3}$/.test(text)) return Number(text) <= bits ? Number(text) : null;
  const mask = bits === 32 ? parseV4(text) : null;
  if (mask === null) return null;
  const ones = mask.toString(2).padStart(32, '0');
  return /^1*0*$/.test(ones) ? ones.replaceAll('0', '').length : null;
}

const RANGES: [cidr: string, scope: Subnet['scope']][] = [
  ['10.0.0.0/8', 'private'], ['172.16.0.0/12', 'private'], ['192.168.0.0/16', 'private'], ['127.0.0.0/8', 'loopback'], ['169.254.0.0/16', 'linkLocal'],
  ['100.64.0.0/10', 'shared'], ['224.0.0.0/4', 'multicast'], ['192.0.2.0/24', 'documentation'], ['198.51.100.0/24', 'documentation'], ['203.0.113.0/24', 'documentation'],
  ['fc00::/7', 'private'], ['::1/128', 'loopback'], ['fe80::/10', 'linkLocal'], ['ff00::/8', 'multicast'], ['2001:db8::/32', 'documentation'],
];

const parsedRanges = RANGES.map(([cidr, scope]) => {
  const [address, prefix] = cidr.split('/') as [string, string];
  const v6 = address.includes(':');
  return { v6, scope, shift: BigInt((v6 ? 128 : 32) - Number(prefix)), start: (v6 ? parseV6 : parseV4)(address)! };
});

/** Reads `10.0.0.5/24`, `10.0.0.5 255.255.255.0`, `2001:db8::1/64`. */
export function parseSubnet(input: string): Subnet | null {
  const parts = input.trim().split(/\s*\/\s*|\s+/);
  if (parts.length !== 2) return null;
  const v6 = parts[0]!.includes(':');
  const bits = v6 ? 128 : 32;
  const address = (v6 ? parseV6 : parseV4)(parts[0]!);
  const prefix = prefixOf(parts[1]!, bits);
  if (address === null || prefix === null) return null;

  const format = v6 ? formatV6 : formatV4;
  const size = 1n << BigInt(bits - prefix);
  const network = (address / size) * size;
  const end = network + size - 1n;
  // /31 and /32 have no network and broadcast address (RFC 3021), IPv6 never has them.
  const reserved = !v6 && prefix < 31 ? 1n : 0n;
  return {
    version: v6 ? 6 : 4,
    address: format(address),
    prefix,
    network: format(network),
    mask: v6 ? '' : formatV4((1n << 32n) - size),
    wildcard: v6 ? '' : formatV4(size - 1n),
    broadcast: reserved ? format(end) : '',
    first: format(network + reserved),
    last: format(end - reserved),
    hosts: size - 2n * reserved,
    scope: parsedRanges.find((r) => r.v6 === v6 && r.start >> r.shift === address >> r.shift)?.scope ?? 'public',
  };
}
