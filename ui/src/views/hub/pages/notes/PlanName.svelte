<script lang="ts">
  // Title of a new plan, written right on its card.
  import { untrack } from 'svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Note } from '$lib/types';
  import { NoteDraft } from '$lib/widgets/kinds/Note.svelte';

  interface Props {
    note: Note;
    /** `typed` is true when a key ended it, not a click elsewhere. */
    onend: (typed: boolean) => void;
    /** The plan has no title and is not wanted after all. */
    ondiscard: () => void;
  }
  let { note, onend, ondiscard }: Props = $props();
  const t = translator({ title: ['Titel des Plans', 'Title of the plan'], what: ['Was steht an?', 'What is coming up?'] });

  const draft = untrack(() => NoteDraft.open(note));
  let input: HTMLInputElement;
  $effect(() => {
    input.focus();
    // Another editor of the same note closes only after this one was created.
    draft.place = 'open';
    return () => void draft.close();
  });

  /** The field stays open until the title is saved. */
  async function finish(typed: boolean): Promise<void> {
    await draft.flush();
    if (!draft.dirty) onend(typed);
  }
  function key(e: KeyboardEvent): void {
    if (e.key !== 'Enter' && e.key !== 'Escape') return;
    // The card has the focus next and must not take this key as a click.
    e.preventDefault();
    if (e.key === 'Escape' && !draft.note.title.trim()) {
      // A save would bring the deleted plan back.
      draft.discard();
      ondiscard();
    } else void finish(true);
  }
</script>

<input bind:this={input} value={draft.note.title} aria-label={t('title')} placeholder={t('what')} maxlength={200} autocomplete="off" onkeydown={key} oninput={(e) => draft.change({ title: e.currentTarget.value })} onblur={() => void finish(false)} />

<style>
  input { width: 100%; min-width: 0; margin: 4px 0 1px; padding: 3px 7px; border: 0; border-radius: 7px; background: var(--hover); box-shadow: inset 0 0 0 1.5px var(--accent); font-weight: 650; outline: none; }
  input::placeholder { color: var(--muted); font-weight: 500; }
</style>
