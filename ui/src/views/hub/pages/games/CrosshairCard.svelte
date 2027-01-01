<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash from '@lucide/svelte/icons/trash-2';
  import IconButton from '$lib/components/IconButton.svelte';
  import { parse } from '$lib/games/crosshair';
  import CrosshairScene from '$lib/games/CrosshairScene.svelte';
  import CrosshairView from '$lib/games/CrosshairView.svelte';
  import type { Scene } from '$lib/games/scenes';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Crosshair } from '$lib/types';
  import CrosshairCopy from './CrosshairCopy.svelte';

  interface Props { crosshair: Crosshair; scene: Scene; copied: boolean; oncopy: () => void; onedit: () => void; onremove: () => void }
  let { crosshair, scene, copied, oncopy, onedit, onremove }: Props = $props();
  const t = translator({ edit: ['„{name}“ bearbeiten', 'Edit “{name}”'], remove: ['„{name}“ löschen', 'Delete “{name}”'] });
  const profile = $derived(parse(crosshair.code));
</script>

<li>
  <div class="picture"><CrosshairScene {scene}><CrosshairView {profile} zoom={4} /></CrosshairScene></div>
  <strong title={crosshair.name}>{crosshair.name}</strong>
  <div class="tools">
    <CrosshairCopy size="sm" name={crosshair.name} {copied} {oncopy} />
    {#if profile}<IconButton size={28} label={t('edit', { name: crosshair.name })} onclick={onedit}><Pencil /></IconButton>{/if}
    <IconButton size={28} label={t('remove', { name: crosshair.name })} onclick={onremove}><Trash /></IconButton>
  </div>
</li>

<style>
  li { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; }
  .picture { position: relative; height: 128px; border-radius: var(--r-tile); overflow: hidden; }
  strong { font-size: 15px; font-weight: 650; line-height: 1.5; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tools { display: flex; align-items: center; gap: 2px; }
</style>
