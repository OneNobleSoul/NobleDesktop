import type { Emit, Handlers } from './features';
import { param } from './tools';

/** With `?paste=terminal` several lines need a question first, as in the old console. With `game` the text is only copied. */
export function snippetsMock(_emit: Emit, empty: boolean): Handlers<'snippet_clipboard' | 'snippet_paste' | 'snippets_export' | 'snippets_import'> {
  const mode = param('paste');
  return {
    snippet_clipboard: () => (empty ? null : { text: 'scanme.example.org', secret: false }),
    snippet_paste: ({ text, how }) => {
      if (mode === 'terminal' && how === 'ask' && /[\r\n]/.test(text.trimEnd())) return { outcome: 'ask', app: 'cmd.exe' };
      if (how !== 'copy' && mode !== 'game') return { outcome: 'pasted', app: '' };
      void navigator.clipboard?.writeText(text).catch(() => {});
      return { outcome: 'copied', app: '' };
    },
    snippets_export: () => 'C:\\Users\\Demo\\Documents\\textbausteine.json',
    snippets_import: () => ({ added: 2, known: 1, skipped: 1 }),
  };
}
