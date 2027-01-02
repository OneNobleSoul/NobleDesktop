<script lang="ts">
  // Typing a text right where it will stand on the picture, in the same size and font.
  import { translator } from '$lib/state/i18n.svelte';
  import { MAX_TEXT, type Editor } from './editor.svelte';
  import { LINE, outline, outlineColor, TEXT_FONT, TEXT_WEIGHT } from './paint';

  interface Props { editor: Editor; text: string; left: number; top: number; /** CSS pixels for a pixel of the picture. */ scale: number }
  let { editor, text, left, top, scale }: Props = $props();
  const t = translator({ label: ['Text auf dem Bild', 'Text on the picture'] });
  let field: HTMLTextAreaElement;
  $effect(() => field.focus({ preventScroll: true }));
  const edge = $derived(outline(editor.textSize));
  $effect(() => {
    const room = { width: field.offsetWidth / scale + edge / 2, height: field.offsetHeight / scale };
    if (editor.text && (editor.text.room?.width !== room.width || editor.text.room.height !== room.height)) editor.text = { ...editor.text, room };
  });

  function keys(e: KeyboardEvent): void {
    if (e.isComposing) return;
    if (e.key === 'Escape') editor.drop();
    else if (e.key === 'Enter' && e.ctrlKey) editor.settle();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
  const own = (e: Event) => e.stopPropagation();
</script>

<textarea
  bind:this={field} bind:value={() => text, (value) => editor.text && (editor.text = { ...editor.text, text: value })}
  aria-label={t('label')} maxlength={MAX_TEXT} rows="1" spellcheck="false" wrap="off" onkeydown={keys} onpointerdown={own} onmousedown={own} ondblclick={own}
  style:left="{left}px" style:top="{top}px" style:color={editor.color} style:font="{TEXT_WEIGHT} {editor.textSize * scale}px/{LINE} {TEXT_FONT}"
  style:-webkit-text-stroke="{edge * scale}px {outlineColor(editor.color)}"
></textarea>

<style>
  textarea {
    position: absolute; field-sizing: content; min-width: 2ch; margin: 0; padding: 0; border: 0; border-radius: 2px; background: transparent; resize: none; overflow: hidden;
    white-space: pre; paint-order: stroke fill; outline: 1px dashed var(--accent); outline-offset: 4px; cursor: text;
  }
</style>
