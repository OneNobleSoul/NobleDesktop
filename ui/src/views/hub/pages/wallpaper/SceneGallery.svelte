<script lang="ts">
  import { scenes } from '$lib/scenes';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import SceneStill from '../../mini/SceneStill.svelte';
  import Pill from '../../parts/Pill.svelte';
  import { tagName } from '../looks/tags';

  const t = translator({ all: ['Alle', 'All'], scenes: ['Szenen', 'Scenes'] });
  const a = $derived(app.settings.appearance);
  const tags = [...new Set(scenes.flatMap((s) => s.tags))];
  let tag = $state('');
  const shown = $derived(tag ? scenes.filter((s) => s.tags.includes(tag)) : scenes);
</script>

<div class="tags">
  <Pill pressed={!tag} onclick={() => (tag = '')}>{t('all')}</Pill>
  {#each tags as id (id)}<Pill pressed={tag === id} onclick={() => (tag = tag === id ? '' : id)}>{local(tagName(id))}</Pill>{/each}
</div>
<div class="grid" role="group" aria-label={t('scenes')}>
  {#each shown as scene (scene.id)}
    <button type="button" aria-pressed={a.wallpaper.scene === scene.id} onclick={() => patch({ appearance: { wallpaper: { kind: 'scene', scene: scene.id } } })}>
      <span class="still"><SceneStill scene={scene.id} palette={a.palette} seed={1} width={200} height={125} /></span>
      {local(scene.name)}
    </button>
  {/each}
</div>

<style>
  .tags { display: flex; flex-wrap: wrap; gap: 6px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); gap: 16px 14px; margin-top: 4px; }
  button { display: grid; gap: 7px; padding: 0; border: 0; border-radius: var(--r-tile); background: transparent; text-align: left; font-size: 13.5px; font-weight: 550; }
  .still { display: block; aspect-ratio: 16 / 10; border-radius: var(--r-tile); background: var(--hover); overflow: hidden; transition: transform 0.25s var(--ease); }
  button:hover .still { transform: translateY(-2px); }
  button[aria-pressed='true'] { font-weight: 700; }
  button[aria-pressed='true'] .still { box-shadow: 0 0 0 3px var(--surface), 0 0 0 6px var(--accent); transform: none; }
</style>
