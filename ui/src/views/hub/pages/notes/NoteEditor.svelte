<script lang="ts">
  import Bold from '@lucide/svelte/icons/bold';
  import Heading from '@lucide/svelte/icons/heading';
  import Italic from '@lucide/svelte/icons/italic';
  import List from '@lucide/svelte/icons/list';
  import ListChecks from '@lucide/svelte/icons/list-checks';
  import Pin from '@lucide/svelte/icons/pin';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { tick, untrack, type Component } from 'svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { items } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Note } from '$lib/types';
  import { prefix, wrap } from './list';
  import Preview from './Preview.svelte';

  interface Props { note: Note; onremove: (note: Note) => void }
  let { note, onremove }: Props = $props();

  const t = translator({
    title: ['Titel', 'Title'], body: ['Text der Notiz', 'Text of the note'],
    placeholder: ['Schreib los. Markdown geht auch, zum Beispiel - für Listen und # für Überschriften.', 'Start writing. Markdown works too, for example - for lists and # for headings.'],
    view: ['Ansicht', 'View'], write: ['Schreiben', 'Write'], read: ['Lesen', 'Read'],
    heading: ['Überschrift', 'Heading'], bold: ['Fett', 'Bold'], italic: ['Kursiv', 'Italic'], list: ['Liste', 'List'], checks: ['Checkliste', 'Checklist'],
    pin: ['Anheften', 'Pin'], unpin: ['Lösen', 'Unpin'], remove: ['Notiz löschen', 'Delete note'],
    color: ['Farbe', 'Colour'], noColor: ['Keine Farbe', 'No colour'],
    saved: ['Gesichert', 'Saved'], saving: ['Wird gesichert', 'Saving'],
  });

  const store = items('notes');
  // The editor owns the text while it is open. The parent creates a new one for every note.
  let draft = $state(untrack(() => $state.snapshot(note)));
  let dirty = $state(false);
  let view = $state<'write' | 'read'>('write');
  let area = $state<HTMLTextAreaElement>();
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function save(): Promise<void> {
    clearTimeout(timer);
    if (!dirty) return;
    dirty = false;
    const ok = await attempt(() => store.save($state.snapshot(draft)));
    if (!ok) dirty = true;
  }
  function change(part: Partial<Note>): void {
    draft = { ...draft, ...part, updatedAt: Date.now() };
    dirty = true;
    clearTimeout(timer);
    timer = setTimeout(() => void save(), 500);
  }
  $effect(() => () => void save());

  const colors = ['', '#e8b44c', '#e2705a', '#c56bd6', '#5a8be2', '#3fae86'];
  type Mark = { id: 'heading' | 'bold' | 'italic' | 'list' | 'checks'; icon: Component; apply: () => ReturnType<typeof wrap> };
  const selection = () => ({ start: area?.selectionStart ?? 0, end: area?.selectionEnd ?? 0 });
  const marks: Mark[] = [
    { id: 'heading', icon: Heading, apply: () => prefix(draft.body, selection(), '## ') },
    { id: 'bold', icon: Bold, apply: () => wrap(draft.body, selection(), '**') },
    { id: 'italic', icon: Italic, apply: () => wrap(draft.body, selection(), '*') },
    { id: 'list', icon: List, apply: () => prefix(draft.body, selection(), '- ') },
    { id: 'checks', icon: ListChecks, apply: () => prefix(draft.body, selection(), '- [ ] ') },
  ];

  async function format(mark: Mark): Promise<void> {
    const result = mark.apply();
    change({ body: result.text });
    await tick();
    area?.focus();
    area?.setSelectionRange(result.selection.start, result.selection.end);
  }
  function keys(e: KeyboardEvent): void {
    if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
    const mark = marks.find((m) => (e.key === 'b' && m.id === 'bold') || (e.key === 'i' && m.id === 'italic'));
    if (!mark) return;
    e.preventDefault();
    void format(mark);
  }
</script>

<article>
  <div class="bar">
    <Segmented label={t('view')} value={view} options={[{ value: 'write', label: t('write') }, { value: 'read', label: t('read') }]} onchange={(v) => (view = v)} />
    {#if view === 'write'}
      <div class="marks">{#each marks as m (m.id)}<IconButton label={t(m.id)} onclick={() => void format(m)}><m.icon /></IconButton>{/each}</div>
    {/if}
    <div class="colors" role="radiogroup" aria-label={t('color')}>
      {#each colors as color (color)}
        <button type="button" role="radio" aria-checked={draft.color === color} aria-label={color || t('noColor')} style:--c={color || 'transparent'} onclick={() => change({ color })}></button>
      {/each}
    </div>
    <span aria-live="polite">{t(dirty ? 'saving' : 'saved')}</span>
    <IconButton label={t(draft.pinned ? 'unpin' : 'pin')} active={draft.pinned} aria-pressed={draft.pinned} onclick={() => change({ pinned: !draft.pinned })}><Pin /></IconButton>
    <IconButton label={t('remove')} onclick={() => { dirty = false; clearTimeout(timer); onremove($state.snapshot(draft)); }}><Trash2 /></IconButton>
  </div>
  <div class="sheet">
    <input value={draft.title} aria-label={t('title')} placeholder={t('title')} maxlength={200} oninput={(e) => change({ title: e.currentTarget.value })} />
    {#if view === 'write'}
      <textarea bind:this={area} value={draft.body} aria-label={t('body')} placeholder={t('placeholder')} onkeydown={keys} oninput={(e) => change({ body: e.currentTarget.value })}></textarea>
    {:else}
      <Preview source={draft.body} onchange={(body) => change({ body })} />
    {/if}
  </div>
</article>

<style>
  article { display: grid; grid-template-rows: auto minmax(0, 1fr); min-height: 0; }
  .bar { display: flex; align-items: center; gap: 6px 14px; padding: 28px 28px 14px 36px; }
  .marks { display: flex; }
  .colors { display: flex; gap: 2px; margin-left: auto; }
  .colors button { width: 24px; height: 24px; padding: 0; border: 5px solid transparent; border-radius: 12px; background: var(--c); background-clip: content-box; box-shadow: none; }
  .colors button { background: radial-gradient(circle, var(--c) 7px, transparent 7.5px); border: 0; }
  .colors button:first-child { background: radial-gradient(circle, transparent 5.5px, rgb(var(--text-rgb) / 0.4) 6px 7px, transparent 7.5px); }
  .colors button[aria-checked='true'] { box-shadow: inset 0 0 0 2px var(--text); }
  span { min-width: 8ch; color: var(--muted); font-size: 13px; text-align: right; white-space: nowrap; }
  .sheet { display: grid; grid-template-rows: auto minmax(0, 1fr); gap: 12px; min-height: 0; padding: 6px 36px 0; }
  input, textarea { width: 100%; padding: 0; border: 0; background: transparent; }
  input:focus, textarea:focus { outline: none; }
  input { font: 700 30px/1.25 var(--font-display); letter-spacing: -0.01em; }
  input::placeholder, textarea::placeholder { color: rgb(var(--text-rgb) / 0.4); }
  textarea { max-width: 76ch; padding-bottom: 32px; resize: none; font-size: 16px; line-height: 1.65; }
  @container sheet (max-width: 1000px) { .bar { flex-wrap: wrap; } .bar span { display: none; } }
</style>
