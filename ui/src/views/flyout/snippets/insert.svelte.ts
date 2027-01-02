import { attempt } from '$lib/components/toast.svelte';
import { call } from '$lib/ipc';
import { builtIn, fill, isClipboard, isSecret, used } from '$lib/snippets/fill';
import type { TextSnippet } from '$lib/snippets/store';
import type { ClipText, SnippetHow } from '$lib/types';
import { remember, remembered } from './values';

export interface FillField {
  name: string;
  /** Shown as dots. */
  secret: boolean;
  /** The clipboard should have filled it, but has no text. */
  noClip: boolean;
}

/** A snippet that waits for the user. */
export interface Filling {
  snippet: TextSnippet;
  /** What the user has chosen: insert or copy. */
  how: 'ask' | 'copy';
  /** Names that fill themselves, with their value. */
  known: Record<string, string>;
  /** The others. The first time they hold what was typed last. */
  fields: FillField[];
  /** Names whose value is shown as dots. */
  hidden: string[];
}

/** A terminal might run this text at once. */
export interface Question {
  text: string;
  app: string;
  /** 0 when it is about control characters. */
  lines: number;
}

/** What the backend saw in the text, see `needs_question` there. */
function question(text: string, app: string): Question {
  const lines = text.replace(/[\r\n]+$/, '').split(/\r\n|\r|\n/).length;
  return { text, app, lines: /[^\P{Cc}\t\r\n]/u.test(text) ? 0 : lines };
}

/** The whole way of a snippet from choosing it to the other program. Both panels use it. */
export class Inserter {
  filling = $state.raw<Filling | null>(null);
  values = $state<Record<string, string>>({});
  question = $state.raw<Question | null>(null);
  /** Id of the snippet that is only in the clipboard now. The panel closes in a moment. */
  copied = $state<string | null>(null);
  private busy = false;
  private gone = false;
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor(private readonly hide: () => void) {}

  destroy(): void {
    this.gone = true;
    clearTimeout(this.timer);
  }

  /** Inserts at once when nothing has to be typed. */
  start(snippet: TextSnippet, how: 'ask' | 'copy'): Promise<'stay'> {
    return this.work(async () => {
      const names = used(snippet.text, snippet.fields);
      const clip: ClipText | null = names.some(isClipboard) ? await call('snippet_clipboard') : null;
      const now = new Date();
      const known: Record<string, string> = {};
      const fields: FillField[] = [];
      for (const name of names) {
        const value = builtIn(name, now, clip?.text ?? null);
        if (typeof value === 'string') known[name] = value;
        else fields.push({ name, secret: isSecret(name), noClip: value === null });
      }
      const hidden = [...fields.filter((f) => f.secret).map((f) => f.name), ...(clip?.secret ? names.filter(isClipboard) : [])];
      const filling: Filling = { snippet, how, known, fields, hidden };
      this.question = null;
      this.values = Object.fromEntries(fields.map((f) => [f.name, remembered(f.name)]));
      if (!fields.length) return this.send(filling, fill(snippet.text, snippet.fields, known), how);
      this.filling = filling;
    });
  }

  /** With the typed values. Names the first field that is still empty, and then does nothing. */
  submit(how: 'ask' | 'copy'): string | undefined {
    const { filling, values } = this;
    if (!filling) return undefined;
    const empty = filling.fields.find((f) => !values[f.name])?.name;
    if (empty !== undefined) return empty;
    for (const { name, noClip } of filling.fields) if (!noClip) remember(name, values[name]!);
    const { text, fields } = filling.snippet;
    void this.work(() => this.send(filling, fill(text, fields, { ...values, ...filling.known }), how));
    return undefined;
  }

  /** The answer to the question. */
  answer(how: 'always' | 'copy'): void {
    const { filling, question } = this;
    if (filling && question) void this.work(() => this.send(filling, question.text, how));
  }

  /** One step back: from the question to the fields, or to the list. */
  back(): void {
    if (this.copied !== null) return;
    if (!this.question || !this.filling?.fields.length) this.filling = null;
    this.question = null;
  }

  /** One thing at a time. The panel stays until `hide`, also after an error, which it shows. */
  private async work(work: () => Promise<void>): Promise<'stay'> {
    if (!this.busy && this.copied === null) {
      this.busy = true;
      await attempt(work);
      this.busy = false;
    }
    return 'stay';
  }

  private async send(filling: Filling, text: string, how: SnippetHow): Promise<void> {
    const { outcome, app } = await call('snippet_paste', { text, how });
    if (this.gone) return;
    if (outcome === 'pasted') this.hide();
    else if (outcome === 'copied') {
      this.copied = filling.snippet.id;
      // Long enough to read the confirmation.
      this.timer = setTimeout(this.hide, 550);
    } else {
      this.filling = filling;
      this.question = question(text, app);
    }
  }
}
