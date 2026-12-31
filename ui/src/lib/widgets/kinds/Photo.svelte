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
  const frame = $derived(text(widget, 'frame'));
  const instant = $derived(frame === 'polaroid');
  const caption = $derived(text(widget, 'caption'));
  /** The first picture lies on top. */
  const shown = $derived((instant ? ['path', 'path2'] : ['path']).map((key) => ({ key, path: text(widget, key) })).filter(({ path }) => path));
  /** Path to URL, or null when the file is gone. */
  let urls = $state.raw<Record<string, string | null>>({});
  const broken = $derived(shown.find(({ path }) => urls[path] === null));
  const set = (path: string, url: string | null) => (urls = { ...urls, [path]: url });

  // As text, so that a new caption loads nothing again.
  const wanted = $derived(JSON.stringify(shown.map(({ path }) => path)));
  $effect(() => {
    let current = true;
    urls = {};
    for (const path of new Set(JSON.parse(wanted) as string[])) {
      call('file_url', { path }).then(
        (url) => current && set(path, url),
        () => current && set(path, null),
      );
    }
    return () => (current = false);
  });

  async function choose(): Promise<void> {
    const picked = await attempt(() => call('pick_file', { kind: 'image' }));
    if (picked) onconfig({ [broken?.key ?? 'path']: picked });
  }
</script>

{#snippet scenery()}<div class="scenery" role="img" aria-label={t('alt')}><i></i><i></i><i></i></div>{/snippet}
{#snippet picture(path: string)}
  {#if urls[path]}<img src={urls[path]} alt={caption || t('alt')} draggable="false" onerror={() => set(path, null)} />{:else}<div></div>{/if}
{/snippet}

{#if shown.length ? broken : !preview}
  <div class={['empty', { card: instant }]}><Hint icon={broken ? ImageIcon : ImagePlus} text={t(broken ? 'gone' : 'empty')} action={{ label: t('choose'), run: choose }} /></div>
{:else if instant}
  <div class={['table', { pair: shown.length > 1 }]}>
    {#each shown.length ? shown : [{ key: 'path', path: '' }] as { key, path }, i (key)}
      <figure class={['instant', { under: i > 0 }]}>
        <div class="window">{#if path}{@render picture(path)}{:else}{@render scenery()}{/if}</div>
        <figcaption>{i ? '' : caption}</figcaption>
      </figure>
    {/each}
  </div>
{:else}
  <figure class={['photo', frame]}>
    {#if shown[0]}{@render picture(shown[0].path)}{:else}{@render scenery()}{/if}
    {#if caption}<figcaption>{caption}</figcaption>{/if}
  </figure>
{/if}

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .empty.card { --text: #35302a; --muted: #6b645a; inset: 6px; border-radius: 3px; background: linear-gradient(160deg, #fdfcf8, #f0ede4); box-shadow: 0 1px 2px rgb(0 0 0 / 0.25), 0 3px 6px rgb(0 0 0 / 0.2); text-shadow: none; }
  .photo { position: absolute; inset: 0; margin: 0; }
  img, .scenery { display: block; width: 100%; height: 100%; object-fit: cover; }
  figcaption { position: absolute; inset: auto 0 0; padding: 32px var(--pad) calc(var(--pad) * 0.7); background: linear-gradient(transparent, rgb(0 0 0 / 0.55)); color: #fff; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .print { display: grid; grid-template-rows: minmax(0, 1fr) auto; padding: clamp(8px, 4cqmin, 16px); background: #f7f4ee; }
  .print:not(:has(figcaption)) { padding-bottom: clamp(20px, 12cqmin, 52px); }
  .print img, .print .scenery { border-radius: 2px; }
  .print figcaption { position: static; padding: 8px 4px 2px; background: none; color: #35302a; text-align: center; font-family: 'Fraunces Variable', Georgia, serif; font-weight: 500; }

  /* Paper with a square picture and a wide lower edge. --w leaves room for the turned corners and the shadow. */
  .table { --w: min(88cqw, 74cqh); position: absolute; inset: 0; text-shadow: none; }
  .instant { position: absolute; left: 50%; top: 50%; z-index: 1; width: var(--w); margin: 0; padding: calc(var(--w) * 0.055) calc(var(--w) * 0.055) 0; border-radius: calc(var(--w) * 0.012); background: linear-gradient(160deg, #fdfcf8, #f0ede4); box-shadow: 0 1px 2px rgb(0 0 0 / 0.25), 0 calc(var(--w) * 0.03) calc(var(--w) * 0.08) rgb(0 0 0 / 0.3); translate: -50% -50%; rotate: -3deg; transition: rotate 0.35s cubic-bezier(0.3, 0, 0.1, 1), scale 0.35s cubic-bezier(0.3, 0, 0.1, 1); }
  .instant:hover { rotate: -1deg; }
  .window { aspect-ratio: 1; overflow: hidden; background: #26282c; box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12); }
  .instant figcaption { position: static; height: calc(var(--w) * 0.19); padding: 0 2%; background: none; color: #35302a; font: 500 max(11px, var(--w) * 0.075) / calc(var(--w) * 0.18) 'Fraunces Variable', Georgia, serif; font-style: italic; text-align: center; }
  .pair { --w: min(57cqw, 72cqh); }
  .pair .instant { left: 33%; top: 51%; rotate: -5deg; }
  .pair .under { left: 67%; top: 49%; z-index: 0; rotate: 4deg; }
  .pair .instant:hover { z-index: 2; scale: 1.03; }
  @container (max-aspect-ratio: 1/1) {
    .pair { --w: min(70cqw, 51cqh); }
    .pair .instant { left: 41%; top: 67%; }
    .pair .under { left: 59%; top: 32%; }
  }

  .scenery { position: relative; overflow: hidden; background: linear-gradient(color-mix(in srgb, var(--accent2) 55%, var(--bg)), color-mix(in srgb, var(--accent) 70%, var(--text))); }
  .scenery i { position: absolute; border-radius: 50%; background: color-mix(in srgb, var(--accent) 30%, var(--bg)); }
  .scenery i:nth-child(1) { width: 18%; aspect-ratio: 1; left: 64%; top: 18%; background: #fff6df; }
  .scenery i:nth-child(2) { width: 120%; height: 90%; left: -50%; top: 62%; opacity: 0.7; }
  .scenery i:nth-child(3) { width: 130%; height: 90%; left: 20%; top: 72%; }
</style>
