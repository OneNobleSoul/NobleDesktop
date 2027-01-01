<script lang="ts">
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import { app } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import type { PinnedApp } from '../../types';
  import { flag } from '../config';
  import { isPreview } from '../context';
  import AppIcon from '../parts/AppIcon.svelte';
  import Hint from '../parts/Hint.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    empty: ['Apps, die du ans Dock heftest, erscheinen auch hier.', 'Apps you pin to the dock show up here as well.'],
    pin: ['Apps anheften', 'Pin apps'],
    files: ['Dateien', 'Files'],
    music: ['Musik', 'Music'],
  });
  const samples = (): PinnedApp[] => [t('files'), 'Browser', 'Code', t('music'), 'Terminal', 'Chat'].map((name) => ({ id: name, name, target: '' }));
  const pins = $derived(isPreview() ? samples() : app.settings.dock.pinned);
</script>

{#if pins.length}
  <ul class={{ labels: flag(widget, 'labels') }}>
    {#each pins as pin (pin.id)}
      <li>
        <button type="button" title={pin.name} aria-label={pin.name} onclick={() => attempt(() => call('app_launch', { target: pin.target }))}>
          <span class="icon"><AppIcon target={pin.target} name={pin.name} /></span>
          {#if flag(widget, 'labels')}<span class="name">{pin.name}</span>{/if}
        </button>
      </li>
    {/each}
  </ul>
{:else}
  <div class="empty"><Hint icon={LayoutGrid} text={t('empty')} action={{ label: t('pin'), run: () => void attempt(() => call('open_hub', { page: 'dock' })) }} /></div>
{/if}

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  ul { position: absolute; inset: 0; margin: 0; padding: calc(var(--pad) * 0.6); list-style: none; display: grid; grid-template-columns: repeat(auto-fit, minmax(60px, 1fr)); align-content: space-evenly; gap: 4px; overflow-y: auto; }
  .labels { grid-template-columns: repeat(auto-fit, minmax(72px, 1fr)); }
  button { display: grid; justify-items: center; gap: 5px; width: 100%; padding: 5px 3px; border: 0; border-radius: 14px; background: none; }
  button:hover { background: var(--hover); }
  .icon { width: 42px; height: 42px; transition: transform 0.2s var(--ease); }
  button:hover .icon { transform: translateY(-2px); }
  button:active .icon { transform: scale(0.92); }
  .name { max-width: 100%; font-size: 12.5px; line-height: 1.25; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  @container (max-width: 130px) { .name { display: none; } }
</style>
