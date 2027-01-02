import { describe, expect, it } from 'vitest';
import { isPage, pages } from '../pages';
import { entries, suggestions } from './entries';
import { find } from './find';

const sources = import.meta.glob<string>('../pages/**/*.svelte', { query: '?raw', import: 'default', eager: true });
const folder = (page: string) => Object.entries(sources).filter(([path]) => path.startsWith(`../pages/${page}/`)).map(([, code]) => code).join('\n');
const names = (query: string, language: 'de' | 'en' = 'de') => find(query, entries, [], language).map((h) => h.name);

describe('entries', () => {
  it('leads to pages, tabs and sections that exist', () => {
    for (const { page, tab, section } of entries) {
      expect(isPage(page)).toBe(true);
      const code = folder(page);
      if (tab) expect(code, `${page} ${tab}`).toContain(`'${tab}'`);
      if (section) expect(code, `${page} ${section}`).toContain(`id="${section}"`);
    }
  });
  it('has twelve suggestions', () => expect(suggestions).toHaveLength(12));
  it('covers every page', () => {
    for (const p of pages) expect(entries.some((e) => e.page === p.id)).toBe(true);
  });
});

describe('find', () => {
  it('finds settings by name and by synonym', () => {
    expect(names('autostart')[0]).toBe('Mit Windows starten');
    expect(names('hosts')[0]).toBe('Webseiten sperren');
    expect(names('tastenk')[0]).toBe('Tastenkürzel');
    expect(names('dark', 'en')[0]).toBe('Colours');
  });
  it.each([
    ['Schnelleinstellungen', ['schnelleinstellungen', 'wlan', 'bluetooth', 'helligkeit', 'herunterfahren']],
    ['Videos und Musik herunterladen', ['herunterladen', 'video herunterladen']],
    ['Bilder sammeln und zeichnen', ['moodboard', 'zeichnen', 'bilder sammeln']],
    ['Widget hinzufügen', ['spruch', 'mondphase']],
    ['Insel am oberen Rand', ['insel']],
    ['Kalender verbinden', ['google', 'ics', 'nextcloud']],
    ['Arbeitsbereiche', ['arbeitsbereiche']],
    ['Text vom Bildschirm kopieren', ['ocr', 'texterkennung']],
    ['Diskret-Modus', ['diskret', 'bildschirm teilen']],
    ['Sicherung erstellen und einspielen', ['sicherung', 'backup', 'umzug']],
    ['Problem melden', ['problem', 'absturz']],
    ['Nach Updates suchen', ['updates', 'neue version']],
    ['Profile für Spiele', ['spielprofil']],
    ['Mit dem Begleiter spielen', ['tennis', 'aufziehmaus', 'wolle']],
    ['Eigene Widgets', ['eigene widgets', 'noblewidget']],
  ])('finds %s first', (name, queries) => {
    for (const query of queries) expect(names(query)[0], query).toBe(name);
  });
  it('understands the other language', () => {
    expect(names('taskbar')).toContain('Taskleiste ausblenden');
  });
  it('returns nothing for nothing', () => {
    expect(names('')).toEqual([]);
    expect(names('qqqqzzzz')).toEqual([]);
  });
});
