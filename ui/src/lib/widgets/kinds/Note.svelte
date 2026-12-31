<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Plus from '@lucide/svelte/icons/plus';
  import StickyNote from '@lucide/svelte/icons/sticky-note';
  import IconButton from '../../components/IconButton.svelte';
  import { attempt } from '../../components/toast.svelte';
  import { items } from '../../ipc';
  import { translator } from '../../state/i18n.svelte';
  import type { Note } from '../../types';
  import { text } from '../config';
  import { firstLine, toggleBox } from '../data/markdown';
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

  let draft = $state<{ id: string; title: string; body: string } | null>(null);
  let choosing = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const SAVE_MS = 600;
  function flush(): void {
    if (!timer) return;
    clearTimeout(timer);
    timer = undefined;
    if (draft) {
      const saved = { ...draft };
      void attempt(() => store.save(saved));
    }
  }
  function typed(): void {
    clearTimeout(timer);
    timer = setTimeout(flush, SAVE_MS);
  }
  function edit(): void {
    if (note) draft = { id: note.id, title: note.title, body: note.body };
  }
  function finish(): void {
    flush();
    draft = null;
  }
  async function create(): Promise<void> {
    choosing = false;
    const saved = await attempt(() => store.save({ title: '', body: '', color: '', pinned: false }));
    if (!saved) return;
    onconfig({ noteId: saved.id });
    draft = { id: saved.id, title: '', body: '' };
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
    if (!(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node | null)) finish();
  };
  $effect(() => flush);
</script>

<div class={['note', text(widget, 'tone')]}>
  {#if live.status === 'error'}
    <Hint icon={StickyNote} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />
  {:else if draft}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <form onfocusout={leaving} onsubmit={(e) => { e.preventDefault(); finish(); }} onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); finish(); } }}>
      <header>
        <input bind:value={draft.title} oninput={typed} aria-label={t('title')} placeholder={t('title')} maxlength="200" autocomplete="off" />
        <IconButton label={t('done')} size={28} type="submit"><Check /></IconButton>
      </header>
      <textarea bind:value={draft.body} oninput={typed} aria-label={t('body')} placeholder={t('hint')} spellcheck="false" {@attach focus}></textarea>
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
