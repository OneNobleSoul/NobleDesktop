<script lang="ts">
  // Thumbnail of a copied picture. Loaded only when the row becomes visible.
  import { call } from '../../ipc';
  let { id }: { id: string } = $props();
  let url = $state('');

  const whenVisible = (el: HTMLElement) => {
    let current = true;
    const observer = new IntersectionObserver((entries) => {
      if (!entries.some((e) => e.isIntersecting)) return;
      observer.disconnect();
      call('clip_image', { id }).then((u) => current && (url = u), () => {});
    });
    observer.observe(el);
    return () => {
      current = false;
      observer.disconnect();
    };
  };
</script>

<span {@attach whenVisible}>{#if url}<img src={url} alt="" draggable="false" />{/if}</span>

<style>
  span { flex: none; width: 52px; height: 36px; border-radius: 7px; overflow: hidden; background: rgb(var(--text-rgb) / 0.1); }
  img { display: block; width: 100%; height: 100%; object-fit: cover; }
</style>
