<script lang="ts">
  // The hub sits on the wallpaper of the active look. A veil keeps the navigation readable.
  import { app } from '$lib/state/app.svelte';
  import WallpaperFill from './mini/WallpaperFill.svelte';

  const a = $derived(app.settings.appearance);
</script>

<div class="backdrop" aria-hidden="true">
  <WallpaperFill wallpaper={a.wallpaper} palette={a.palette} width={1280} height={720} live fps={12} quality={0.5} />
  <div class="veil"></div>
</div>

<style>
  .backdrop, .veil { position: absolute; inset: 0; }
  .veil { background: linear-gradient(90deg, rgb(var(--bg-rgb) / 0.8), rgb(var(--bg-rgb) / 0.62) 230px, rgb(var(--bg-rgb) / 0.35)); }
</style>
