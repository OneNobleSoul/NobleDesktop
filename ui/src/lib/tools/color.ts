// Colour parsing and conversion between HEX, RGB, HSL and OKLCH.

export interface Rgba { r: number; g: number; b: number; a: number }

const clamp = (n: number, max: number) => Math.min(max, Math.max(0, n));
const round = (n: number, digits = 0) => Number(n.toFixed(digits));

/** A part like `50%`, `0.5` or `128`, relative to `full`. */
function part(text: string, full: number): number {
  return text.endsWith('%') ? (parseFloat(text) / 100) * full : parseFloat(text);
}

export function parseColor(input: string): Rgba | null {
  const text = input.trim().toLowerCase();
  const hex = /^#([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/.exec(text)?.[1];
  if (hex) {
    const full = hex.length < 6 ? [...hex].map((c) => c + c).join('') : hex;
    const [r, g, b, a = 255] = full.match(/../g)!.map((h) => parseInt(h, 16)) as [number, number, number, number?];
    return { r, g, b, a: round(a / 255, 3) };
  }
  const call = /^(rgb|hsl)a?\(([^()]*)\)$/.exec(text);
  if (!call) return null;
  const parts = call[2]!.split(/[\s,/]+/).filter(Boolean);
  if (parts.length < 3 || parts.length > 4 || parts.some((p) => !/^-?\d*\.?\d+(%|deg)?$/.test(p))) return null;
  const a = parts[3] ? clamp(part(parts[3], 1), 1) : 1;
  if (call[1] === 'rgb') {
    const [r, g, b] = parts.map((p) => Math.round(clamp(part(p, 255), 255))) as [number, number, number];
    return { r, g, b, a };
  }
  return { ...hslToRgb(parseFloat(parts[0]!), clamp(parseFloat(parts[1]!), 100) / 100, clamp(parseFloat(parts[2]!), 100) / 100), a };
}

function hslToRgb(h: number, s: number, l: number): { r: number; g: number; b: number } {
  const channel = (n: number) => {
    const k = (n + (((h % 360) + 360) % 360) / 30) % 12;
    return Math.round(255 * (l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1))));
  };
  return { r: channel(0), g: channel(8), b: channel(4) };
}

const byte = (n: number) => Math.round(n).toString(16).padStart(2, '0');

export const toHex = ({ r, g, b, a }: Rgba): string => `#${byte(r)}${byte(g)}${byte(b)}${a < 1 ? byte(a * 255) : ''}`;

export const toRgb = ({ r, g, b, a }: Rgba): string => (a < 1 ? `rgb(${r} ${g} ${b} / ${round(a, 2)})` : `rgb(${r} ${g} ${b})`);

export function toHsl({ r, g, b, a }: Rgba): string {
  const [x, y, z] = [r / 255, g / 255, b / 255];
  const max = Math.max(x, y, z);
  const min = Math.min(x, y, z);
  const d = max - min;
  const l = (max + min) / 2;
  const s = d === 0 ? 0 : d / (1 - Math.abs(2 * l - 1));
  const h = d === 0 ? 0 : max === x ? ((y - z) / d + 6) % 6 : max === y ? (z - x) / d + 2 : (x - y) / d + 4;
  return `hsl(${round(h * 60)} ${round(s * 100)}% ${round(l * 100)}%${a < 1 ? ` / ${round(a, 2)}` : ''})`;
}

/** Matrices from Björn Ottosson, https://bottosson.github.io/posts/oklab/ */
export function toOklch({ r, g, b, a }: Rgba): string {
  const [lr, lg, lb] = [r, g, b].map((v) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  const l = Math.cbrt(0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb);
  const m = Math.cbrt(0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb);
  const s = Math.cbrt(0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb);
  const x = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const y = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  const chroma = Math.hypot(x, y);
  const hue = chroma < 0.0005 ? 0 : ((Math.atan2(y, x) * 180) / Math.PI + 360) % 360;
  const light = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  return `oklch(${round(light * 100, 1)}% ${round(chroma, 3)} ${round(hue, 1)}${a < 1 ? ` / ${round(a, 2)}` : ''})`;
}
