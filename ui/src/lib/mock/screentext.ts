import type { OcrLanguage, ScreenTextResult } from '../types';
import type { Emit, Handlers } from './features';
import { later, param } from './tools';

const languages: OcrLanguage[] = [
  { tag: 'de-DE', name: 'Deutsch (Deutschland)' },
  { tag: 'en-US', name: 'Englisch (Vereinigte Staaten)' },
];
const table: Omit<ScreenTextResult, 'at'> = {
  form: 'table', lines: 'Anschluss Abfahrt Gleis\nNordbahnhof 14:05 3\nHafen 14:20 11\nAltstadt 14:32 2',
  table: 'Anschluss\tAbfahrt\tGleis\nNordbahnhof\t14:05\t3\nHafen\t14:20\t11\nAltstadt\t14:32\t2', secret: false,
};
const prose: Omit<ScreenTextResult, 'at'> = {
  form: 'lines', lines: 'Öffnungszeiten der Werkstatt\n\nMontag bis Freitag von 9 bis 18 Uhr, samstags nach Absprache.\nBitte am Hintereingang klingeln.', table: '', secret: false,
};

/**
 * `?ocr=none` has no language, `secret` finds a password, `lines` text without columns and `long` a lot of it.
 * `loading` never answers and `error` fails.
 */
export function screenTextMock(emit: Emit, empty: boolean): Handlers<'screen_text' | 'screen_text_languages' | 'screen_text_last' | 'screen_text_copy'> {
  const mode = param('ocr');
  const found: Record<string, Omit<ScreenTextResult, 'at'>> = {
    lines: prose,
    secret: { ...prose, lines: 'Passwort: kr3ide-77-Fenster', secret: true },
    long: { ...prose, lines: Array.from({ length: 400 }, (_, i) => `${i + 1}. ${prose.lines.replace(/\s+/g, ' ')}`).join('\n') },
  };
  const result = (): ScreenTextResult => ({ ...(found[mode] ?? table), at: Date.now() });
  /** The state that `?ocr=` asks for, before any answer. */
  const answer = <T>(value: T): T | Promise<T> => {
    if (mode === 'error') throw new Error('access denied');
    return mode === 'loading' ? new Promise<T>(() => {}) : value;
  };
  let last: ScreenTextResult | null = empty ? null : result();
  return {
    // The real app lets the user select an area and shows a label, a click on that opens the panel.
    screen_text: () => {
      void later(null, 1200).then(() => {
        last = result();
        emit('flyout:show', 'text');
      });
    },
    screen_text_languages: () => answer(mode === 'none' ? [] : languages),
    screen_text_last: () => answer(structuredClone(last)),
    screen_text_copy: ({ text }) => {
      if (!text || text.length > 200_000) throw new Error('the text is empty or too long');
      void navigator.clipboard?.writeText(text).catch(() => {});
    },
  };
}
