<script lang="ts">
  // Page that changes the appearance: controls on the left, the desktop as it will look on the right.
  import Save from '@lucide/svelte/icons/save';
  import type { Snippet } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import { app } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { ModuleId } from '$lib/types';
  import MiniDesk from '../mini/MiniDesk.svelte';
  import SaveLook from '../pages/looks/SaveLook.svelte';
  import Page from './Page.svelte';

  interface Props { title: string; lead?: string; module?: ModuleId; marked?: string; top?: Snippet; preview?: Snippet; children: Snippet }
  let { title, lead, module, marked, top, preview, children }: Props = $props();

  const t = translator({
    own: ['Dein Desktop, noch nicht als Look gesichert', 'Your desktop, not saved as a look yet'],
    look: ['Dein Desktop', 'Your desktop'],
    save: ['Als Look sichern', 'Save as look'],
  });
  let saving = $state(false);
</script>

<Page {title} {lead} {module}>
  {@render top?.()}
  <div class="split">
    <div class="controls">{@render children()}</div>
    <aside>
      {#if preview}
        {@render preview()}
      {:else}
        <div class="screen"><MiniDesk appearance={app.settings.appearance} live detailed respectModules {marked} /></div>
        <footer>
          <span>{t(app.settings.activeLook ? 'look' : 'own')}</span>
          {#if !app.settings.activeLook}<Button size="sm" onclick={() => (saving = true)}><Save />{t('save')}</Button>{/if}
        </footer>
      {/if}
    </aside>
  </div>
</Page>
{#if saving}<SaveLook onclose={() => (saving = false)} />{/if}

<style>
  .split { display: grid; grid-template-columns: minmax(0, 1fr) clamp(280px, 40%, 680px); gap: 44px; align-items: start; }
  .controls { display: grid; grid-template-columns: minmax(0, 1fr); gap: 34px; }
  aside { position: sticky; top: 34px; display: grid; gap: 12px; }
  .screen { border-radius: var(--r-tile); overflow: hidden; box-shadow: 0 18px 44px rgb(0 0 0 / 0.28); }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 28px; color: var(--muted); font-size: 13px; }
  @container sheet (max-width: 800px) { .split { gap: 28px; grid-template-columns: minmax(0, 1fr) 280px; } }
</style>
