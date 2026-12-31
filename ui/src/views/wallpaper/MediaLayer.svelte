<script lang="ts">
  // Picture or video from disk.
  import ImageOff from '@lucide/svelte/icons/image-off';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Wallpaper } from '$lib/types';
  import { objectFit, type Point } from './layers';

  interface Props { wallpaper: Wallpaper; paused: boolean; pointer: Point; onready: () => void }
  let { wallpaper, paused, pointer, onready }: Props = $props();

  const t = translator({
    image: ['Das Bild lässt sich nicht öffnen', 'This image cannot be opened'],
    video: ['Das Video lässt sich nicht abspielen', 'This video cannot be played'],
    hint: ['Wähle im Hub einen anderen Hintergrund.', 'Pick another wallpaper in the hub.'],
  });

  const path = $derived(wallpaper.path);
  let url = $state('');
  let failed = $state(false);
  let video = $state<HTMLVideoElement>();
  let hidden = $state(document.hidden);
  let calm = $state(false);

  function fail(): void {
    failed = true;
    onready();
  }

  $effect(() => {
    let current = true;
    call('file_url', { path }).then(
      (next) => { if (current) url = next; },
      () => { if (current) fail(); },
    );
    return () => { current = false; };
  });

  $effect(() => {
    const query = matchMedia('(prefers-reduced-motion: reduce)');
    const read = () => { calm = query.matches; };
    read();
    query.addEventListener('change', read);
    return () => query.removeEventListener('change', read);
  });

  const playing = $derived(!paused && !hidden && !calm && wallpaper.speed > 0);
  $effect(() => {
    if (!video) return;
    video.playbackRate = Math.min(4, Math.max(0.1, wallpaper.speed));
    // play() is rejected when pause() follows quickly. The next change starts it again.
    if (playing) video.play().catch(() => {});
    else video.pause();
  });

  // Only pictures that fill the screen need a margin to move in.
  const fills = $derived(wallpaper.fit === 'cover' || wallpaper.fit === 'stretch');
  const shift = $derived(wallpaper.parallax && !calm ? `translate3d(${(0.5 - pointer.x) * 1.6}%, ${(0.5 - pointer.y) * 1.6}%, 0) scale(${fills ? 1.03 : 1})` : 'none');
</script>

<svelte:document onvisibilitychange={() => (hidden = document.hidden)} />

{#if failed}
  <div class="missing" role="status">
    <ImageOff size={40} strokeWidth={1.5} />
    <strong>{t(wallpaper.kind === 'video' ? 'video' : 'image')}</strong>
    <span class="path">{path}</span>
    <span>{t('hint')}</span>
  </div>
{:else if url && wallpaper.kind === 'video'}
  <video
    bind:this={video} src={url} muted loop playsinline preload="auto" disablepictureinpicture aria-hidden="true"
    style:object-fit={objectFit(wallpaper.fit)} style:transform={shift} onloadeddata={onready} onerror={fail}
  ></video>
{:else if url}
  <img src={url} alt="" decoding="async" draggable="false" style:object-fit={objectFit(wallpaper.fit)} style:transform={shift} onload={onready} onerror={fail} />
{/if}

<style>
  img, video {
    display: block;
    width: 100%;
    height: 100%;
    transition: transform 0.5s cubic-bezier(0.2, 0.6, 0.3, 1);
  }
  .missing {
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 6px;
    height: 100%;
    padding: 0 10%;
    text-align: center;
    color: var(--muted);
  }
  .missing strong { margin-top: 10px; font: 600 22px/1.3 var(--font-display); color: var(--text); }
  .path { max-width: 100%; overflow-wrap: anywhere; }
</style>
