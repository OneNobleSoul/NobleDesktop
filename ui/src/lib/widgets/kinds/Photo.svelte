<script lang="ts">
  import ImageIcon from '@lucide/svelte/icons/image';
  import ImagePlus from '@lucide/svelte/icons/image-plus';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import { translator } from '../../state/i18n.svelte';
  import { text } from '../config';
  import { isPreview } from '../context';
  import Hint from '../parts/Hint.svelte';
  import type { WidgetProps } from '../registry';

  let { widget, onconfig }: WidgetProps = $props();
  const t = translator({
    empty: ['Häng ein Bild auf.', 'Hang up a picture.'],
    choose: ['Bild wählen', 'Choose picture'],
    gone: ['Das Bild wurde verschoben oder gelöscht.', 'The picture was moved or deleted.'],
    alt: ['Foto', 'Photo'],
  });
  const preview = isPreview();
  const path = $derived(text(widget, 'path'));
  const caption = $derived(text(widget, 'caption'));
  let loaded = $state.raw<{ path: string; url: string }>();
  let broken = $state(false);

  $effect(() => {
    const wanted = path;
    broken = false;
    if (!wanted) return;
    let current = true;
    call('file_url', { path: wanted }).then(
      (url) => current && (loaded = { path: wanted, url }),
      () => current && (broken = true),
    );
    return () => (current = false);
  });

  async function choose(): Promise<void> {
    const picked = await attempt(() => call('pick_file', { kind: 'image' }));
    if (picked) onconfig({ path: picked });
  }
</script>

{#if !path && preview}
  <div class="photo"><div class="scenery" role="img" aria-label={t('alt')}><i></i><i></i><i></i></div></div>
{:else if !path || broken}
  <div class="empty"><Hint icon={broken ? ImageIcon : ImagePlus} text={t(broken ? 'gone' : 'empty')} action={{ label: t('choose'), run: choose }} /></div>
{:else}
  <figure class={['photo', text(widget, 'frame')]}>
    {#if loaded?.path === path}<img src={loaded.url} alt={caption || t('alt')} draggable="false" onerror={() => (broken = true)} />{:else}<div></div>{/if}
    {#if caption}<figcaption>{caption}</figcaption>{/if}
  </figure>
{/if}

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .photo { position: absolute; inset: 0; margin: 0; }
  img, .scenery { display: block; width: 100%; height: 100%; object-fit: cover; }
  figcaption { position: absolute; inset: auto 0 0; padding: 32px var(--pad) calc(var(--pad) * 0.7); background: linear-gradient(transparent, rgb(0 0 0 / 0.55)); color: #fff; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .print { display: grid; grid-template-rows: minmax(0, 1fr) auto; padding: clamp(8px, 4cqmin, 16px); background: #f7f4ee; }
  .print:not(:has(figcaption)) { padding-bottom: clamp(20px, 12cqmin, 52px); }
  .print img { border-radius: 2px; }
  .print figcaption { position: static; padding: 8px 4px 2px; background: none; color: #35302a; text-align: center; font-family: 'Fraunces Variable', Georgia, serif; font-weight: 500; }
  .scenery { position: relative; overflow: hidden; background: linear-gradient(color-mix(in srgb, var(--accent2) 55%, var(--bg)), color-mix(in srgb, var(--accent) 70%, var(--text))); }
  .scenery i { position: absolute; border-radius: 50%; background: color-mix(in srgb, var(--accent) 30%, var(--bg)); }
  .scenery i:nth-child(1) { width: 18%; aspect-ratio: 1; left: 64%; top: 18%; background: #fff6df; }
  .scenery i:nth-child(2) { width: 120%; height: 90%; left: -50%; top: 62%; opacity: 0.7; }
  .scenery i:nth-child(3) { width: 130%; height: 90%; left: 20%; top: 72%; }
</style>
