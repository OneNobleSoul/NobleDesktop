<script lang="ts">
  import Bold from '@lucide/svelte/icons/bold';
  import Heading from '@lucide/svelte/icons/heading';
  import Italic from '@lucide/svelte/icons/italic';
  import List from '@lucide/svelte/icons/list';
  import ListChecks from '@lucide/svelte/icons/list-checks';
  import ImageIcon from '@lucide/svelte/icons/image';
  import Pin from '@lucide/svelte/icons/pin';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { tick, untrack, type Component } from 'svelte';
  import { slide } from 'svelte/transition';
  import IconButton from '$lib/components/IconButton.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Note } from '$lib/types';
  import { NoteDraft } from '$lib/widgets/kinds/Note.svelte';
  import { reducedMotion } from '../../state/visuals.svelte';
  import Cover from './Cover.svelte';
  import CoverPicker from './CoverPicker.svelte';
  import DayField from './DayField.svelte';
  import { prefix, wrap } from './list';
  import { planned } from './plan';
  import Preview from './Preview.svelte';
  import StagePicker from './StagePicker.svelte';

  interface Props {
    note: Note;
    /** Runs with every change made here. */
    onedit: () => void;
    /** Resolves to whether the note is deleted. */
    onremove: (note: Note) => Promise<boolean>;
  }
  let { note, onedit, onremove }: Props = $props();

  const t = translator({
    title: ['Titel', 'Title'], body: ['Text der Notiz', 'Text of the note'],
    placeholder: ['Schreib los. Markdown geht auch, zum Beispiel - für Listen und # für Überschriften.', 'Start writing. Markdown works too, for example - for lists and # for headings.'],
    view: ['Ansicht', 'View'], write: ['Bearbeiten', 'Edit'], read: ['Lesen', 'Read'],
    heading: ['Überschrift', 'Heading'], bold: ['Fett', 'Bold'], italic: ['Kursiv', 'Italic'], list: ['Liste', 'List'], checks: ['Checkliste', 'Checklist'],
    pin: ['Anheften', 'Pin'], unpin: ['Lösen', 'Unpin'], remove: ['Notiz löschen', 'Delete note'],
    look: ['Bild und Farbe', 'Picture and colour'],
    gone: ['Dieses Bild gibt es nicht mehr. Unter „Bild und Farbe“ kannst du ein neues wählen.', 'This picture no longer exists. You can choose a new one under “Picture and colour”.'],
    saved: ['Gesichert', 'Saved'], saving: ['Wird gesichert', 'Saving'], unsaved: ['Nicht gesichert', 'Not saved'],
  });

  // The parent creates a new editor for every note.
  const draft = untrack(() => NoteDraft.open(note));
  const current = $derived(draft.note);
  const change = (part: Partial<Note>) => {
    draft.change(part);
    onedit();
  };
  let view = $state<'write' | 'read'>('write');
  let area = $state<HTMLTextAreaElement>();
  let picking = $state(false);
  let pickButton = $state<HTMLButtonElement>();
  const slow = () => ({ duration: reducedMotion() ? 0 : 220 });

  $effect(() => draft.take(note));
  $effect(() => {
    // Another editor of the same note closes only after this one was created.
    draft.place = 'open';
    return () => void draft.close();
  });
  async function remove(): Promise<void> {
    await draft.pause();
    draft.resume(await onremove(draft.note));
  }

  type Mark = { id: 'heading' | 'bold' | 'italic' | 'list' | 'checks'; icon: Component; apply: () => ReturnType<typeof wrap> };
  const selection = () => ({ start: area?.selectionStart ?? 0, end: area?.selectionEnd ?? 0 });
  const marks: Mark[] = [
    { id: 'heading', icon: Heading, apply: () => prefix(current.body, selection(), '## ') },
    { id: 'bold', icon: Bold, apply: () => wrap(current.body, selection(), '**') },
    { id: 'italic', icon: Italic, apply: () => wrap(current.body, selection(), '*') },
    { id: 'list', icon: List, apply: () => prefix(current.body, selection(), '- ') },
    { id: 'checks', icon: ListChecks, apply: () => prefix(current.body, selection(), '- [ ] ') },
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
    <span class={{ problem: draft.problem }} aria-live="polite" title={draft.problem}>{t(draft.problem ? 'unsaved' : draft.dirty ? 'saving' : 'saved')}</span>
    <IconButton label={t(current.pinned ? 'unpin' : 'pin')} active={current.pinned} aria-pressed={current.pinned} onclick={() => change({ pinned: !current.pinned })}><Pin /></IconButton>
    <IconButton label={t('remove')} onclick={() => void remove()}><Trash2 /></IconButton>
  </div>
  <div class="sheet">
    <!-- Scenes are made for the format of a screen, so the banner shows a strip of a taller picture. -->
    {#if current.cover}<div class="banner" transition:slide={slow()}><Cover cover={current.cover} width={760} height={300} gone={t('gone')} /></div>{/if}
    <input value={current.title} aria-label={t('title')} placeholder={t('title')} maxlength={200} oninput={(e) => change({ title: e.currentTarget.value })} onblur={() => void draft.flush()} />
    <div class="meta">
      <DayField day={current.day} onchange={(day) => change(planned(current, { day }))} />
      <StagePicker stage={current.stage} onchange={(stage) => change(planned(current, { stage }))} />
      <button bind:this={pickButton} type="button" aria-expanded={picking} onclick={() => (picking = !picking)}>{#if current.color}<i style:background={current.color}></i>{:else}<ImageIcon />{/if}{t('look')}</button>
    </div>
    {#if picking}
      <div class="picker" transition:slide={slow()}><CoverPicker cover={current.cover} color={current.color} onchange={change} onclose={() => { picking = false; pickButton?.focus(); }} /></div>
    {/if}
    {#if view === 'write'}
      <textarea bind:this={area} value={current.body} aria-label={t('body')} placeholder={t('placeholder')} onkeydown={keys} oninput={(e) => change({ body: e.currentTarget.value })} onblur={() => void draft.flush()}></textarea>
    {:else}
      <Preview source={current.body} onchange={(body) => change({ body })} />
    {/if}
  </div>
</article>

<style>
  article { --side: 36px; display: grid; grid-template: auto minmax(0, 1fr) / minmax(0, 1fr); min-height: 0; }
  .bar { display: flex; align-items: center; gap: 14px; width: 100%; max-width: calc(760px + 2 * var(--side)); margin: 0 auto; padding: 16px calc(var(--side) - 8px) 12px var(--side); }
  .marks { display: flex; }
  .bar span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; color: var(--muted); font-size: 13px; text-align: right; white-space: nowrap; }
  .bar .problem { color: var(--bad); font-weight: 600; }
  .sheet { display: flex; flex-direction: column; min-height: 0; padding: 4px var(--side) 0; overflow-y: auto; }
  .sheet > :global(*) { flex: none; width: 100%; max-width: 760px; margin-inline: auto; }
  .banner { position: relative; height: clamp(110px, 20vh, 200px); margin-bottom: 20px; border-radius: var(--r-tile); overflow: hidden; }
  input, textarea { padding: 0; border: 0; background: transparent; }
  input:focus, textarea:focus { outline: none; }
  input { font: 700 30px/1.25 var(--font-display); letter-spacing: -0.01em; }
  input::placeholder, textarea::placeholder { color: rgb(var(--text-rgb) / 0.4); }
  .meta { --pad-x: 10px; display: flex; flex-wrap: wrap; gap: 2px 4px; padding: 8px 0 14px; font-size: 13px; }
  .meta > :global(*) { height: 28px; border-radius: 14px; }
  .meta > :global(:first-child) { margin-left: -10px; }
  .meta > :global(:hover) { background: var(--hover); }
  .meta button { display: inline-flex; align-items: center; gap: 7px; padding: 0 var(--pad-x); border: 0; background: transparent; color: var(--muted); font-weight: 600; }
  .meta button:hover, .meta button[aria-expanded='true'] { color: var(--text); }
  .meta button[aria-expanded='true'] { background: var(--hover); }
  .meta button :global(svg) { width: 14px; height: 14px; }
  i { width: 10px; height: 10px; border-radius: 5px; }
  .picker { padding-bottom: 18px; }
  .sheet > textarea { flex: 1 0 auto; min-height: 220px; padding-bottom: 32px; resize: none; field-sizing: content; font-size: 16px; line-height: 1.65; }
  @container sheet (max-width: 800px) {
    article { --side: 22px; }
    .bar { gap: 2px; }
    .marks { margin: 0 -4px; }
    .marks > :global(.icon) { width: 26px; }
    input { font-size: 25px; }
  }
</style>
