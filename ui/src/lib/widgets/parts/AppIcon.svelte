<script lang="ts">
  import { appIcon } from './icons';
  interface Props { target: string; name: string }
  let { target, name }: Props = $props();
  let url = $state('');
  $effect(() => {
    let current = true;
    void appIcon(target).then((u) => current && (url = u));
    return () => (current = false);
  });
  /** Apps without an icon get their first letter on a tile that always has the same tint. */
  const tint = $derived([...name].reduce((n, c) => (n * 31 + c.charCodeAt(0)) % 101, 7));
</script>

{#if url}
  <img src={url} alt="" draggable="false" />
{:else}
  <span aria-hidden="true" style:--tint="{tint}%"><b>{name.trim().charAt(0) || '?'}</b></span>
{/if}

<style>
  img, span { display: block; width: 100%; height: 100%; }
  img { object-fit: contain; }
  span { container-type: size; display: grid; place-items: center; border-radius: 26%; background: color-mix(in oklab, var(--accent) var(--tint), var(--accent2)); color: #0b0d12; }
  b { font: 700 56cqh/1 var(--font-display); }
</style>
