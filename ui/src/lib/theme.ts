import type { Appearance, FontFamily } from './types';

const FONTS: Record<FontFamily, string> = {
  sans: "'Hanken Grotesk Variable', 'Segoe UI Variable', system-ui, sans-serif",
  rounded: "'Nunito Variable', 'Segoe UI Variable', system-ui, sans-serif",
  serif: "'Fraunces Variable', Georgia, serif",
  mono: "'JetBrains Mono Variable', 'Cascadia Code', monospace",
  pixel: "'Pixelify Sans Variable', 'JetBrains Mono Variable', monospace",
};

export function parseHex(hex: string): [number, number, number] {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex);
  return m ? [parseInt(m[1]!, 16), parseInt(m[2]!, 16), parseInt(m[3]!, 16)] : [128, 128, 128];
}

/** WCAG relative luminance, 0..1. */
export function luminance(hex: string): number {
  const [r, g, b] = parseHex(hex).map((v) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(a: string, b: string): number {
  const [x, y] = [luminance(a), luminance(b)].sort((m, n) => n - m) as [number, number];
  return (x + 0.05) / (y + 0.05);
}

/** Black or white, whichever is easier to read on `hex`. */
export const readableOn = (hex: string): string => (contrast(hex, '#0b0d12') >= contrast(hex, '#ffffff') ? '#0b0d12' : '#ffffff');

/** CSS variables of an appearance. Components use only these, never fixed colours. */
export function themeVars(a: Appearance): Record<string, string> {
  const p = a.palette;
  const rgb = (hex: string) => parseHex(hex).join(' ');
  return {
    '--bg': p.bg,
    '--bg-rgb': rgb(p.bg),
    '--surface': p.surface,
    '--surface-rgb': rgb(p.surface),
    '--text': p.text,
    '--text-rgb': rgb(p.text),
    '--muted': p.muted,
    '--accent': p.accent,
    '--accent-rgb': rgb(p.accent),
    '--on-accent': readableOn(p.accent),
    '--accent2': p.accent2,
    '--accent2-rgb': rgb(p.accent2),
    '--radius': `${a.surface.radius}px`,
    '--surface-opacity': String(a.surface.opacity),
    '--font': FONTS[a.surface.font],
    '--font-display': a.surface.font === 'sans' ? "'Bricolage Grotesque Variable', 'Hanken Grotesk Variable', sans-serif" : FONTS[a.surface.font],
    'color-scheme': p.scheme,
  };
}

export const styleString = (vars: Record<string, string>): string => Object.entries(vars).map(([k, v]) => `${k}:${v}`).join(';');

export function applyTheme(a: Appearance, el: HTMLElement = document.documentElement): void {
  for (const [k, v] of Object.entries(themeVars(a))) el.style.setProperty(k, v);
}
