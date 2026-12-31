<script lang="ts">
  import BellRing from '@lucide/svelte/icons/bell-ring';
  import Toggle from '$lib/components/Toggle.svelte';
  import { enabled, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { PanelProps } from '../panel';
  import SwitchedOff from '../SwitchedOff.svelte';
  import Header from './Header.svelte';
  import Levels from './Levels.svelte';
  import Notifications from './Notifications.svelte';
  import { System } from './system.svelte';
  import Tiles from './Tiles.svelte';

  let { hide }: PanelProps = $props();
  const t = translator({
    notifications: ['Benachrichtigungen hier zeigen', 'Show notifications here'],
    stay: ['Sie bleiben auf deinem PC.', 'They stay on your PC.'],
  });
  const system = new System();
  $effect(() => (enabled('quick') ? system.watch() : undefined));
</script>

{#if !enabled('quick')}
  <div class="off"><SwitchedOff module="quick" {hide} /></div>
{:else}
  <div class={['quick-panel', { wide: enabled('notifications') }]} tabindex="-1" {@attach (panel) => panel.focus()}>
    <div class="controls">
      <Header {hide} />
      <div class="body">
        <Tiles {system} {hide} />
        <Levels {system} {hide} />
        {#if !enabled('notifications')}
          <div class="offer">
            <BellRing />
            <span><b>{t('notifications')}</b>{t('stay')}</span>
            <Toggle checked={false} label={t('notifications')} onchange={() => patch({ modules: { notifications: true } })} />
          </div>
        {/if}
      </div>
    </div>
    {#if enabled('notifications')}<div class="notes"><Notifications {hide} /></div>{/if}
  </div>
{/if}

<style>
  .off { width: 400px; max-width: 100%; }
  .quick-panel { flex: 1; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); width: 352px; max-width: 100%; min-height: 0; outline: none; }
  .wide { grid-template-columns: 346px minmax(0, 1fr); width: 668px; }
  /* High enough for the open power menu, also on a PC with few tiles and levels. */
  .controls { display: flex; flex-direction: column; min-width: 0; min-height: 290px; }
  .body { display: grid; gap: 14px; min-height: 0; overflow-y: auto; padding: 16px 16px 18px; }
  /* The controls alone decide how high the panel is. A long list scrolls beside them. */
  .notes { contain: size; min-width: 0; border-left: 1px solid var(--line); }
  .offer { display: flex; align-items: center; gap: 12px; margin-top: 2px; padding: 12px 2px 0; border-top: 1px solid var(--line); }
  .offer > :global(svg) { flex: none; width: 19px; height: 19px; margin-left: 6px; color: var(--muted); }
  .offer span { flex: 1; font-size: 13px; line-height: 1.35; color: var(--muted); }
  .offer b { display: block; font-size: 14px; font-weight: 600; color: var(--text); }
  @media (max-width: 690px) {
    .wide { display: block; width: 380px; overflow-y: auto; }
    .wide .notes { contain: none; border: 0; border-top: 1px solid var(--line); }
  }
</style>
