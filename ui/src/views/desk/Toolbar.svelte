<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import Redo2 from '@lucide/svelte/icons/redo-2';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Editor } from './editor.svelte';

  interface Props { editor: Editor; ondone: () => void }
  let { editor, ondone }: Props = $props();
  const t = translator({
    label: ['Widgets anordnen', 'Arrange widgets'],
    add: ['Widget hinzufügen', 'Add widget'],
    undo: ['Rückgängig (Strg+Z)', 'Undo (Ctrl+Z)'],
    redo: ['Wiederholen (Strg+Y)', 'Redo (Ctrl+Y)'],
    done: ['Fertig', 'Done'],
  });
</script>

<div class="bar" role="toolbar" aria-label={t('label')} tabindex="-1" onpointerdown={(e) => e.stopPropagation()}>
  <Button onclick={() => editor.toggleGallery()} aria-expanded={editor.panel === 'gallery'}><Plus />{t('add')}</Button>
  <IconButton label={t('undo')} size={36} disabled={!editor.canUndo} onclick={() => editor.undo()}><Undo2 /></IconButton>
  <IconButton label={t('redo')} size={36} disabled={!editor.canRedo} onclick={() => editor.redo()}><Redo2 /></IconButton>
  <Button variant="primary" onclick={ondone}>{t('done')}</Button>
</div>

<style>
  .bar { position: absolute; z-index: 41; left: 50%; bottom: 24px; translate: -50% 0; display: flex; align-items: center; gap: 6px; padding: 8px; border-radius: 18px; background: var(--surface); color: var(--text); box-shadow: 0 0 0 1px var(--line), 0 16px 48px rgb(0 0 0 / 0.4); }
</style>
