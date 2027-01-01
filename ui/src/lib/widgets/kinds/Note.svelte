<script module lang="ts">
  import { attempt } from '../../components/toast.svelte';
  import { items } from '../../ipc';
  import { Draft, draftKey, RETRY_MS, unsaved } from '../../state/unsaved.svelte';
  import type { Note } from '../../types';
  import { firstLine } from '../data/markdown';

  const SAVE_MS = 500;

  /**
   * A note while it is written, in this widget or on the notes page of the hub. The other place can
   * change the same note meanwhile, so only changed fields are sent and newer versions are taken over.
   */
  export class NoteDraft extends Draft {
    readonly kind = 'note';
    note: Note;
    /** The version the backend has. */
    #stored: Note;
    /** Fields the backend does not have yet. */
    #changed: Partial<Note> = {};
    #running: Promise<void> | undefined;
    /** Time of the version last loaded or saved here. */
    #seen: number;
    #timer: ReturnType<typeof setTimeout> | undefined;
    #paused = false;

    constructor(note: Note) {
      super();
      this.note = $state.raw(note);
      this.#stored = note;
      this.#seen = note.updatedAt;
    }

    /** Goes on with a note that was left before it could be saved. */
    static open(note: Note): NoteDraft {
      const kept = unsaved.get(draftKey('note', note.id));
      if (!(kept instanceof NoteDraft)) return new NoteDraft(note);
      kept.place = 'open';
      return kept;
    }

    get id(): string {
      return this.note.id;
    }
    get title(): string {
      return this.note.title || firstLine(this.note.body);
    }

    change(part: Partial<Note>): void {
      this.note = { ...this.note, ...part };
      this.#changed = { ...this.#changed, ...part };
      this.touched();
      // After a failure the next attempt is already planned. Trying with every letter would pile up messages.
      if (!this.problem) this.#later(SAVE_MS);
    }

    /** Shows a version saved elsewhere, unless own changes are on their way or the list is older. */
    take(next: Note): void {
      if (this.dirty || next.updatedAt <= this.#seen) return;
      this.#seen = next.updatedAt;
      this.#stored = next;
      this.note = next;
    }

    /** Saves at once. One save at a time, so that an older text never arrives last. */
    flush(): Promise<void> {
      clearTimeout(this.#timer);
      return (this.#running ??= this.#save().finally(() => (this.#running = undefined)));
    }

    /** Its editor is gone. What cannot be saved is tried again later. */
    close(): Promise<void> {
      this.place = 'left';
      return this.flush();
    }

    discard(): void {
      clearTimeout(this.#timer);
      this.#changed = {};
      this.note = this.#stored;
      this.settled();
    }

    /** Stops saving before the note is deleted. A save under way ends first, or it would bring the note back. */
    async pause(): Promise<void> {
      this.#paused = true;
      await this.#running;
    }

    /** Goes on after the attempt to delete the note. When it is still there, unsaved changes still count. */
    resume(deleted: boolean): void {
      this.#paused = false;
      if (deleted) this.discard();
      else if (this.dirty) this.#later(RETRY_MS);
    }

    #later(ms: number): void {
      clearTimeout(this.#timer);
      this.#timer = setTimeout(() => void this.flush(), ms);
    }

    async #save(): Promise<void> {
      while (this.dirty && !this.#paused) {
        const sent = this.#changed;
        this.#changed = {};
        const saved = await this.try(() => items('notes').save({ id: this.note.id, ...sent }));
        // Thrown away meanwhile.
        if (!this.dirty) return;
        if (!saved) {
          this.#changed = { ...sent, ...this.#changed };
          return this.#later(RETRY_MS);
        }
        this.#seen = saved.updatedAt;
        this.#stored = saved;
        this.note = { ...saved, ...this.#changed };
        if (!Object.keys(this.#changed).length) this.settled();
      }
    }
  }
</script>

<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Plus from '@lucide/svelte/icons/plus';
  import StickyNote from '@lucide/svelte/icons/sticky-note';
  import IconButton from '../../components/IconButton.svelte';
  import { translator } from '../../state/i18n.svelte';
  import { text } from '../config';
  import { toggleBox } from '../data/markdown';
  import { useNotes } from '../data/sources';
  import Hint from '../parts/Hint.svelte';
  import Markdown from '../parts/Markdown.svelte';
  import type { WidgetProps } from '../registry';

  let { widget, onconfig }: WidgetProps = $props();
  const t = translator({
    empty: ['Noch keine Notiz.', 'No note yet.'],
    failed: ['Die Notizen konnten nicht geladen werden.', 'The notes could not be loaded.'],
    retry: ['Noch einmal', 'Try again'],
    write: ['Notiz schreiben', 'Write a note'],
    untitled: ['Ohne Titel', 'Untitled'],
    title: ['Titel', 'Title'],
    body: ['Text der Notiz', 'Text of the note'],
    hint: ['Schreib los. **Fett**, *kursiv*, - Liste, [ ] Kästchen', 'Start writing. **Bold**, *italic*, - list, [ ] box'],
    choose: ['Andere Notiz wählen', 'Choose another note'],
    edit: ['Notiz bearbeiten', 'Edit note'],
    done: ['Fertig', 'Done'],
    tick: ['Abhaken', 'Check off'],
    blank: ['Leer. Klick zum Schreiben.', 'Empty. Click to write.'],
  });

  const live = useNotes();
  const store = items('notes');
  const sorted = $derived([...live.value].sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.updatedAt - a.updatedAt));
  // `noteId` is chosen in the widget itself, so it is not one of the option fields.
  const note = $derived(sorted.find((n) => n.id === widget.config.noteId) ?? sorted[0]);
  const nameOf = (n: Note): string => n.title || firstLine(n.body) || t('untitled');
  /** A heading that repeats the title is not shown twice. */
  const body = $derived.by(() => {
    if (!note) return '';
    const [first = '', ...rest] = note.body.split('\n');
    return first.startsWith('#') && firstLine(first) === note.title ? `\n${rest.join('\n')}` : note.body;
  });

  let draft = $state.raw<NoteDraft | null>(null);
  let choosing = $state(false);
  let closing = false;

  function edit(): void {
    if (note) draft = NoteDraft.open(note);
  }
  /** The text stays open when it cannot be saved, or when the user comes back to it before that. */
  async function finish(): Promise<void> {
    const open = draft;
    closing = true;
    await open?.flush();
    if (closing && draft === open && !open?.dirty) draft = null;
  }
  async function create(): Promise<void> {
    choosing = false;
    const saved = await attempt(() => store.save({ title: '', body: '', color: '', pinned: false }));
    if (!saved) return;
    onconfig({ noteId: saved.id });
    draft = new NoteDraft(saved);
  }
  function choose(id: string): void {
    choosing = false;
    onconfig({ noteId: id });
  }
  const tick = (line: number) => {
    if (note) void attempt(() => store.save({ id: note.id, body: toggleBox(note.body, line) }));
  };
  const focus = (el: HTMLTextAreaElement) => {
    el.focus();
    el.setSelectionRange(el.value.length, el.value.length);
  };
  const leaving = (e: FocusEvent) => {
    if (!(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node | null)) void finish();
  };
  $effect(() => {
    const open = draft;
    const next = open && live.value.find((n) => n.id === open.note.id);
    if (next) open.take(next);
  });
  $effect(() => () => void draft?.close());
</script>

<div class={['note', text(widget, 'tone')]}>
  {#if live.status === 'error'}
    <Hint icon={StickyNote} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />
  {:else if draft}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <form onfocusin={() => (closing = false)} onfocusout={leaving} onsubmit={(e) => { e.preventDefault(); void finish(); }} onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); void finish(); } }}>
      <header>
        <input value={draft.note.title} oninput={(e) => draft?.change({ title: e.currentTarget.value })} aria-label={t('title')} placeholder={t('title')} maxlength="200" autocomplete="off" />
        <IconButton label={t('done')} size={28} type="submit"><Check /></IconButton>
      </header>
      <textarea value={draft.note.body} oninput={(e) => draft?.change({ body: e.currentTarget.value })} aria-label={t('body')} placeholder={t('hint')} spellcheck="false" {@attach focus}></textarea>
    </form>
  {:else if note}
    <header>
      <button type="button" class="name" aria-expanded={choosing} title={t('choose')} onclick={() => (choosing = !choosing)}><b>{nameOf(note)}</b><ChevronDown aria-hidden="true" /></button>
      <IconButton label={t('write')} size={28} onclick={create}><Plus /></IconButton>
    </header>
    {#if choosing}
      <ul class="list">
        {#each sorted as n (n.id)}
          <li><button type="button" aria-current={n.id === note.id} onclick={() => choose(n.id)}><b>{nameOf(n)}</b><span>{firstLine(n.body.split('\n').slice(1).join('\n')) || firstLine(n.body)}</span></button></li>
        {/each}
      </ul>
    {:else}
      <!-- Clicking the text is a shortcut. The same action is on the button for the keyboard. -->
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="body" onclick={edit}>
        {#if body.trim()}<Markdown source={body} ontick={tick} tickLabel={t('tick')} />{:else}<p class="blank">{t('blank')}</p>{/if}
      </div>
      <button type="button" class="edit" onclick={edit}>{t('edit')}</button>
    {/if}
  {:else if live.status === 'ready'}
    <Hint icon={StickyNote} text={t('empty')} action={{ label: t('write'), run: create }} />
  {/if}
</div>

<style>
  .note { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 8px; padding: var(--pad); }
  .accent, .accent2 {
    --paper: var(--accent);
    background: var(--paper);
    /* Black or white, whichever is easier to read on the paper. */
    --text: oklch(from var(--paper) clamp(0.16, (0.67 - l) * 1000, 0.99) 0 0);
    --muted: color-mix(in srgb, var(--text) 68%, var(--paper));
    --hover: color-mix(in srgb, var(--text) 9%, transparent);
    --press: color-mix(in srgb, var(--text) 15%, transparent);
    color: var(--text);
  }
  /* On the children, because the paper itself is made of the accent. */
  .accent > :global(*), .accent2 > :global(*) { --accent: var(--text); --on-accent: var(--paper); }
  .accent2 { --paper: var(--accent2); }
  form { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 8px; }
  header { flex: none; display: flex; align-items: center; justify-content: space-between; gap: 6px; margin: -4px -6px -2px 0; }
  .name, input { min-width: 0; padding: 0; border: 0; background: none; font: 650 17px/1.3 var(--font-display); letter-spacing: -0.01em; }
  .name { display: flex; align-items: center; gap: 4px; }
  .name b { font-weight: inherit; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .name :global(svg) { flex: none; width: 15px; height: 15px; color: var(--muted); opacity: 0; transition: opacity 0.15s; }
  .note:hover .name :global(svg), .name:focus-visible :global(svg), .name[aria-expanded='true'] :global(svg) { opacity: 1; }
  input { flex: 1; outline: none; }
  input::placeholder, textarea::placeholder { color: var(--muted); }
  .body { flex: 1; min-height: 0; overflow-y: auto; margin: 0 calc(var(--pad) * -0.6) calc(var(--pad) * -0.6) 0; padding: 0 calc(var(--pad) * 0.6) 14px 0; cursor: text; user-select: text; mask: linear-gradient(#000 calc(100% - 14px), transparent); }
  .blank { color: var(--muted); }
  textarea { flex: 1; min-height: 0; width: 100%; padding: 0; border: 0; outline: none; resize: none; background: none; line-height: 1.5; }
  .edit { position: absolute; right: var(--pad); bottom: var(--pad); border: 0; border-radius: 8px; padding: 5px 12px; background: var(--accent); color: var(--on-accent); font-weight: 600; }
  .edit:not(:focus-visible) { opacity: 0; pointer-events: none; }
  .list { flex: 1; min-height: 0; margin: 0 -8px; padding: 0; list-style: none; overflow-y: auto; }
  .list button { display: grid; width: 100%; padding: 6px 8px; border: 0; border-radius: 9px; background: none; text-align: left; line-height: 1.35; }
  .list button:hover, .list button[aria-current='true'] { background: var(--hover); }
  .list b { font-weight: 600; }
  .list span { font-size: 13px; color: var(--muted); }
  .list :is(b, span) { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
