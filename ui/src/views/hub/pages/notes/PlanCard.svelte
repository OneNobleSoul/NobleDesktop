<script lang="ts">
  import type { Snippet } from 'svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Note, NoteStage } from '$lib/types';
  import Cover from './Cover.svelte';
  import { noteTitle } from './list';
  import StagePicker from './StagePicker.svelte';

  interface Props {
    note: Note;
    /** Picture next to the text, for the row without a day. */
    flat?: boolean;
    /** Leaves a gap while a copy follows the pointer. */
    lifted?: boolean;
    /** Takes the place of the title while it is written. */
    name?: Snippet;
    onopen: () => void;
    onstage: (stage: NoteStage) => void;
    onpress: (e: PointerEvent) => void;
    /** Ctrl with an arrow key. Returns whether the key did something. */
    onsteer: (key: string) => boolean;
  }
  let { note, flat = false, lifted = false, name, onopen, onstage, onpress, onsteer }: Props = $props();
  const t = translator({ untitled: ['Ohne Titel', 'Untitled'] });
  const title = $derived(noteTitle(note) || t('untitled'));
</script>

<article class={[note.stage, { flat, lifted, plain: !note.cover }]}>
  <button
    type="button" data-plan={note.id} {title} aria-label={title} aria-keyshortcuts="Control+ArrowLeft Control+ArrowRight Control+ArrowUp Control+ArrowDown"
    onclick={onopen} onpointerdown={onpress} onkeydown={(e) => (e.ctrlKey || e.metaKey) && onsteer(e.key) && e.preventDefault()}
  >
    {#if note.cover}<span class="picture"><Cover cover={note.cover} width={200} height={125} /></span>{/if}
    {#if !name}<strong>{#if note.color}<i style:background={note.color}></i>{/if}{title}</strong>{/if}
  </button>
  {@render name?.()}
  <div><StagePicker stage={note.stage} onchange={onstage} /></div>
</article>

<style>
  article { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1px; transition: opacity 0.15s; }
  .lifted { opacity: 0.3; }
  button { display: grid; grid-template-columns: minmax(0, 1fr); gap: 7px; padding: 0; border: 0; border-radius: var(--r-small); background: transparent; text-align: left; }
  .picture { position: relative; aspect-ratio: 16 / 10; border-radius: var(--r-small); overflow: hidden; transition: transform 0.2s var(--ease); }
  button:hover .picture { transform: translateY(-2px); }
  strong { display: -webkit-box; overflow: hidden; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; font-size: 13.5px; font-weight: 650; line-height: 1.3; overflow-wrap: anywhere; hyphens: auto; }
  .plain strong { padding: 10px 10px 9px; border-radius: var(--r-small); background: var(--hover); }
  i { display: inline-block; width: 8px; height: 8px; margin-right: 6px; border-radius: 4px; }
  div { height: 22px; font-size: 12px; }
  div > :global(*) { height: 100%; }
  .done .picture { opacity: 0.5; filter: saturate(0.4); }
  .done strong { color: var(--muted); }

  .flat { position: relative; width: 216px; }
  .flat button { grid-template-columns: 78px minmax(0, 1fr); gap: 11px; height: 50px; }
  .flat .picture { height: 50px; aspect-ratio: auto; }
  .flat strong { -webkit-line-clamp: 1; line-clamp: 1; padding-top: 5px; }
  .flat div { position: absolute; left: 89px; right: 0; bottom: 3px; }
  .flat.plain button { grid-template-columns: minmax(0, 1fr); border-radius: var(--r-small); background: var(--hover); }
  .flat.plain strong { padding: 5px 12px 0; background: none; }
  .flat.plain div { left: 12px; }
</style>
